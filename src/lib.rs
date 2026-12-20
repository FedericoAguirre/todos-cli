pub mod calendar;
pub mod parser;

use chrono::Datelike;
use chrono::NaiveDate;
use std::fs;
use std::path::{Path, PathBuf};
use tera::{Context, Tera};

use crate::calendar::generate_ics;
use crate::parser::{CsvParser, MdParser};

/// Templates embedded into the binary at compile time, so the deployed
/// binary works on its own without a `templates/` folder next to it.
/// A `templates/` folder on disk (current directory first, then next to
/// the executable) still takes precedence, so templates stay editable
/// without recompiling when the folder is shipped alongside the binary.
const EMBEDDED_TEMPLATES: &[(&str, &str)] = &[
    ("header.md", include_str!("../templates/header.md")),
    ("1.md", include_str!("../templates/1.md")),
    ("2.md", include_str!("../templates/2.md")),
    ("3.md", include_str!("../templates/3.md")),
    ("4.md", include_str!("../templates/4.md")),
    ("5.md", include_str!("../templates/5.md")),
    ("6.md", include_str!("../templates/6.md")),
    ("7.md", include_str!("../templates/7.md")),
];

/// Scheduling rules embedded into the binary; see `EMBEDDED_TEMPLATES`.
pub const EMBEDDED_DUE_TIMES_CSV: &str = include_str!("../templates/todos_due_times.csv");

/// Expand a leading `~/` (or a bare `~`) against `home`. Other values are
/// returned verbatim; relative paths stay relative to the working directory.
pub fn expand_home(value: &str, home: Option<&Path>) -> PathBuf {
    if value == "~" {
        if let Some(home) = home {
            return home.to_path_buf();
        }
    }
    if let Some(rest) = value.strip_prefix("~/") {
        if let Some(home) = home {
            return home.join(rest);
        }
    }
    PathBuf::from(value)
}

/// Paths resolved from the CLI argument and environment (feature 002).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPaths {
    /// Directory the Markdown (and ICS) files are written to.
    pub output_dir: PathBuf,
    /// `$TODOS_CLI_PATH/templates` override candidate (feature 002
    /// decision A), derived from the variable or the `$HOME/.todos_cli`
    /// default, independent of `--path` and of the legacy fallback.
    pub templates_override_dir: Option<PathBuf>,
    /// True when the deprecated `TODOS_DEFAULT_PATH` supplied the output.
    pub used_legacy_env: bool,
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.filter(|v| !v.trim().is_empty())
}

/// Resolve output and template-override paths.
///
/// Output precedence: `--path` > `TODOS_CLI_PATH` > `TODOS_DEFAULT_PATH`
/// (deprecated fallback) > `$HOME/.todos_cli`.
pub fn resolve_paths(
    cli_path: Option<&str>,
    todos_cli_path: Option<&str>,
    legacy_path: Option<&str>,
    home: Option<&Path>,
) -> Result<ResolvedPaths, String> {
    let templates_override_dir = match non_empty(todos_cli_path) {
        Some(value) => Some(expand_home(value, home).join("templates")),
        None => home.map(|h| h.join(".todos_cli").join("templates")),
    };

    let (output_dir, used_legacy_env) = if let Some(value) = non_empty(cli_path) {
        (expand_home(value, home), false)
    } else if let Some(value) = non_empty(todos_cli_path) {
        (expand_home(value, home), false)
    } else if let Some(value) = non_empty(legacy_path) {
        (expand_home(value, home), true)
    } else if let Some(home) = home {
        (home.join(".todos_cli"), false)
    } else {
        return Err(
            "cannot determine the output directory: set TODOS_CLI_PATH, pass --path, or set HOME"
                .to_string(),
        );
    };

    Ok(ResolvedPaths {
        output_dir,
        templates_override_dir,
        used_legacy_env,
    })
}

fn disk_templates_dir(extra: Option<&Path>) -> Option<PathBuf> {
    // First present folder wins; a present-but-incomplete folder is an
    // error downstream, never a reason to fall through to the next source.
    let cwd = PathBuf::from("templates");
    if cwd.is_dir() {
        return Some(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join("templates");
            if candidate.is_dir() {
                return Some(candidate);
            }
        }
    }
    if let Some(candidate) = extra {
        if candidate.is_dir() {
            return Some(candidate.to_path_buf());
        }
    }
    None
}

/// Path to the on-disk scheduling rules, if a `templates/` folder is
/// present in the current directory or next to the executable.
///
/// A present-but-incomplete `templates/` folder is an error, not a reason
/// to silently fall back to the embedded rules: the caller asked for the
/// on-disk override, so a missing `todos_due_times.csv` must fail loudly
/// instead of generating a calendar from possibly stale embedded data.
/// The embedded rules are only used when there is no `templates/` folder
/// at all, i.e. the binary was deployed on its own.
pub fn disk_due_times_path() -> Option<PathBuf> {
    disk_due_times_path_with(None)
}

/// Like `disk_due_times_path`, with the `$TODOS_CLI_PATH/templates`
/// override candidate checked after the cwd/executable-adjacent folders.
pub fn disk_due_times_path_with(extra: Option<&Path>) -> Option<PathBuf> {
    disk_templates_dir(extra).map(|dir| dir.join("todos_due_times.csv"))
}

fn load_tera(extra: Option<&Path>) -> Result<Tera, Box<dyn std::error::Error>> {
    let mut tera = Tera::default();
    match disk_templates_dir(extra) {
        Some(dir) => {
            tera.add_template_files(
                EMBEDDED_TEMPLATES
                    .iter()
                    .map(|(name, _)| (dir.join(name), Some(*name))),
            )?;
        }
        None => {
            tera.add_raw_templates(EMBEDDED_TEMPLATES.iter().copied())?;
        }
    }
    Ok(tera)
}

pub struct Todos {
    pub year: i32,
    pub month: u32,
    pub path: PathBuf,
    /// `$TODOS_CLI_PATH/templates` override candidate, if any.
    pub templates_override_dir: Option<PathBuf>,
}

impl Todos {
    pub fn new(year: i32, month: u32, path: PathBuf) -> Self {
        Self {
            year,
            month,
            path,
            templates_override_dir: None,
        }
    }

    pub fn with_templates_override_dir(mut self, dir: Option<PathBuf>) -> Self {
        self.templates_override_dir = dir;
        self
    }
    pub fn get_days(&self) -> Vec<chrono::NaiveDate> {
        let days_in_month = match self.month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => {
                if NaiveDate::from_ymd_opt(self.year, 2, 1)
                    .unwrap()
                    .leap_year()
                {
                    29
                } else {
                    28
                }
            }
            _ => 0,
        };
        (1..=days_in_month)
            .filter_map(|day| NaiveDate::from_ymd_opt(self.year, self.month, day))
            .collect()
    }
}

pub fn create_todos_file(todos: &Todos) -> Result<(), Box<dyn std::error::Error>> {
    let filename = format!("TODOS - {:04}{:02}.md", todos.year, todos.month);

    let output_path = todos.path.clone().join(&filename);

    let tera = load_tera(todos.templates_override_dir.as_deref())?;

    let mut context = Context::new();
    let yyyymm = format!("{:04}{:02}", todos.year, todos.month);

    context.insert("YYYYMM", &yyyymm);

    let mut content = tera.render("header.md", &context)?;

    for date in todos.get_days() {
        let mut day_ctx = Context::new();
        let yyyymmdd = date.format("%Y%m%d").to_string();
        day_ctx.insert("YYYYMMDD", &yyyymmdd);
        let weekday = date.weekday().number_from_monday();
        let template_name = format!("{}.md", weekday);
        let day_content = tera.render(&template_name, &day_ctx)?;
        content.push_str(&day_content);
        content.push('\n');
    }

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&output_path, content)?;

    println!("Archivo TODOS creado: {}", output_path.display());
    Ok(())
}

/// Write the monthly ICS calendar for an already-generated TODOS markdown file.
///
/// Scheduling rules are read from `rules_path`; any failure is returned to the
/// caller so the CLI can report it and exit non-zero without leaving a partial file.
pub fn create_ics_file(todos: &Todos, rules_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let csv = fs::read_to_string(rules_path)?;
    create_ics_file_from_csv(todos, &csv)
}

/// Like `create_ics_file`, but using the scheduling rules embedded into
/// the binary from `templates/todos_due_times.csv` at compile time.
pub fn create_ics_file_embedded(todos: &Todos) -> Result<(), Box<dyn std::error::Error>> {
    create_ics_file_from_csv(todos, EMBEDDED_DUE_TIMES_CSV)
}

fn create_ics_file_from_csv(todos: &Todos, csv: &str) -> Result<(), Box<dyn std::error::Error>> {
    let md_filename = format!("TODOS - {:04}{:02}.md", todos.year, todos.month);
    let md_content = fs::read_to_string(todos.path.join(md_filename))?;
    let items = MdParser::parse(&md_content);

    let rules = CsvParser::parse(csv);
    if rules.is_empty() {
        return Err("no valid scheduling rules found in calendar data".into());
    }

    let name = format!("TODOS - {:04}{:02}", todos.year, todos.month);
    let ics_content = generate_ics(&name, &items, &rules);
    let ics_filename = format!("TODOS - {:04}{:02}.ics", todos.year, todos.month);
    let ics_path = todos.path.join(ics_filename);
    fs::write(&ics_path, ics_content)?;
    println!("Archivo ICS creado: {}", ics_path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn resolve_paths_precedence_and_default() {
        let home = Path::new("/home/tester");
        let r = resolve_paths(Some("/cli"), Some("/env"), Some("/legacy"), Some(home)).unwrap();
        assert_eq!(r.output_dir, PathBuf::from("/cli"));
        assert!(!r.used_legacy_env);
        assert_eq!(
            r.templates_override_dir,
            Some(PathBuf::from("/env/templates"))
        );

        let r = resolve_paths(None, Some("~/todos"), Some("/legacy"), Some(home)).unwrap();
        assert_eq!(r.output_dir, PathBuf::from("/home/tester/todos"));

        let r = resolve_paths(None, None, Some("/legacy"), Some(home)).unwrap();
        assert_eq!(r.output_dir, PathBuf::from("/legacy"));
        assert!(r.used_legacy_env);
        assert_eq!(
            r.templates_override_dir,
            Some(PathBuf::from("/home/tester/.todos_cli/templates"))
        );

        let r = resolve_paths(None, None, None, Some(home)).unwrap();
        assert_eq!(r.output_dir, PathBuf::from("/home/tester/.todos_cli"));

        let r = resolve_paths(None, Some("relative/out"), None, Some(home)).unwrap();
        assert_eq!(r.output_dir, PathBuf::from("relative/out"));

        assert!(resolve_paths(None, None, None, None).is_err());
    }

    #[test]
    fn embedded_templates_are_complete() {
        // The deployed binary must carry templates/ inside it: header,
        // one template per weekday, and the ICS scheduling rules.
        assert_eq!(EMBEDDED_TEMPLATES.len(), 8);
        for (name, content) in EMBEDDED_TEMPLATES {
            assert!(!content.trim().is_empty(), "embedded {name} is empty");
        }
        assert!(!CsvParser::parse(EMBEDDED_DUE_TIMES_CSV).is_empty());
        let mut tera = Tera::default();
        tera.add_raw_templates(EMBEDDED_TEMPLATES.iter().copied())
            .unwrap();
        let mut context = Context::new();
        context.insert("YYYYMM", "202612");
        assert!(tera.render("header.md", &context).is_ok());
    }

    #[test]
    fn test_get_days_31_days_month() {
        let todos = Todos::new(2024, 1, PathBuf::from(".")); // January
        let days = todos.get_days();
        assert_eq!(days.len(), 31);
        assert_eq!(
            days.first(),
            Some(&NaiveDate::from_ymd_opt(2024, 1, 1).unwrap())
        );
        assert_eq!(
            days.last(),
            Some(&NaiveDate::from_ymd_opt(2024, 1, 31).unwrap())
        );
    }

    #[test]
    fn test_get_days_30_days_month() {
        let todos = Todos::new(2024, 4, PathBuf::from(".")); // April
        let days = todos.get_days();
        assert_eq!(days.len(), 30);
        assert_eq!(
            days.first(),
            Some(&NaiveDate::from_ymd_opt(2024, 4, 1).unwrap())
        );
        assert_eq!(
            days.last(),
            Some(&NaiveDate::from_ymd_opt(2024, 4, 30).unwrap())
        );
    }

    #[test]
    fn test_get_days_february_leap_year() {
        let todos = Todos::new(2024, 2, PathBuf::from(".")); // Leap year
        let days = todos.get_days();
        assert_eq!(days.len(), 29);
        assert_eq!(
            days.first(),
            Some(&NaiveDate::from_ymd_opt(2024, 2, 1).unwrap())
        );
        assert_eq!(
            days.last(),
            Some(&NaiveDate::from_ymd_opt(2024, 2, 29).unwrap())
        );
    }

    #[test]
    fn test_get_days_february_non_leap_year() {
        let todos = Todos::new(2023, 2, PathBuf::from(".")); // Non leap year
        let days = todos.get_days();
        assert_eq!(days.len(), 28);
        assert_eq!(
            days.first(),
            Some(&NaiveDate::from_ymd_opt(2023, 2, 1).unwrap())
        );
        assert_eq!(
            days.last(),
            Some(&NaiveDate::from_ymd_opt(2023, 2, 28).unwrap())
        );
    }

    #[test]
    fn test_get_days_february_century_non_leap() {
        let todos = Todos::new(1900, 2, PathBuf::from(".")); // 1900 is not a leap year
        let days = todos.get_days();
        assert_eq!(days.len(), 28);
        assert_eq!(
            days.last(),
            Some(&NaiveDate::from_ymd_opt(1900, 2, 28).unwrap())
        );
    }

    #[test]
    fn test_get_days_february_century_leap() {
        let todos = Todos::new(2000, 2, PathBuf::from(".")); // 2000 is a leap year
        let days = todos.get_days();
        assert_eq!(days.len(), 29);
        assert_eq!(
            days.last(),
            Some(&NaiveDate::from_ymd_opt(2000, 2, 29).unwrap())
        );
    }

    #[test]
    fn test_get_days_invalid_month() {
        let todos = Todos::new(2024, 13, PathBuf::from(".")); // Invalid month
        let days = todos.get_days();
        assert!(days.is_empty());
    }

    #[test]
    fn test_create_todos_file() {
        let todos = Todos::new(2024, 2, PathBuf::from("."));
        let result = create_todos_file(&todos);
        assert!(result.is_ok());

        let expected_file = Path::new(".").join("TODOS - 202402.md");
        assert!(expected_file.exists());

        let first_line = fs::read_to_string(&expected_file)
            .unwrap()
            .lines()
            .next()
            .unwrap()
            .to_string();
        assert_eq!(first_line, "# TODOS 202402");

        let days = vec![
            "## 20240201 - Jueves",
            "## 20240202 - Viernes",
            "## 20240203 - Sábado",
            "## 20240204 - Domingo",
            "## 20240205 - Lunes",
            "## 20240206 - Martes",
            "## 20240207 - Miércoles",
            "## 20240208 - Jueves",
            "## 20240209 - Viernes",
            "## 20240210 - Sábado",
            "## 20240211 - Domingo",
            "## 20240212 - Lunes",
            "## 20240213 - Martes",
            "## 20240214 - Miércoles",
            "## 20240215 - Jueves",
            "## 20240216 - Viernes",
            "## 20240217 - Sábado",
            "## 20240218 - Domingo",
            "## 20240219 - Lunes",
            "## 20240220 - Martes",
            "## 20240221 - Miércoles",
            "## 20240222 - Jueves",
            "## 20240223 - Viernes",
            "## 20240224 - Sábado",
            "## 20240225 - Domingo",
            "## 20240226 - Lunes",
            "## 20240227 - Martes",
            "## 20240228 - Miércoles",
            "## 20240229 - Jueves",
        ];

        let file_days: Vec<String> = fs::read_to_string(&expected_file)
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("## "))
            .map(|s| s.to_string())
            .collect();

        assert_eq!(file_days, days);

        // Clean up
        fs::remove_file(expected_file).unwrap();
    }
}

#[cfg(test)]
mod ics_tests {
    use super::*;
    use std::fs;

    fn temp_dir(name: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "todos-ics-{}-{}-{}",
            name,
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn create_ics_file_writes_calendar() {
        let dir = temp_dir("write");
        let todos = Todos::new(2026, 11, dir.clone());
        fs::write(
            dir.join("TODOS - 202611.md"),
            "## 20261101 - Lunes\n\n- [ ] 1. Ejercicio\n",
        )
        .unwrap();
        let rules = dir.join("rules.csv");
        fs::write(&rules, "weekday,priority,hour,minutes\nLunes,1,9:00,30\n").unwrap();

        let result = create_ics_file(&todos, &rules);
        assert!(
            result.is_ok(),
            "ICS writer should succeed: {:?}",
            result.err()
        );
        assert!(
            dir.join("TODOS - 202611.ics").exists(),
            "ICS file should be written"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn create_ics_file_fails_when_rules_are_missing() {
        let dir = temp_dir("missing-rules");
        let todos = Todos::new(2026, 11, dir.clone());
        fs::write(
            dir.join("TODOS - 202611.md"),
            "## 20261101 - Lunes\n\n- [ ] 1. Ejercicio\n",
        )
        .unwrap();
        let rules = dir.join("rules.csv");

        let result = create_ics_file(&todos, &rules);
        assert!(result.is_err(), "missing scheduling data must be an error");
        assert!(
            !dir.join("TODOS - 202611.ics").exists(),
            "no partial calendar should be left behind"
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
