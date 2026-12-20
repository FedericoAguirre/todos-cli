use clap::Parser;
use std::path::PathBuf;
use todos_cli::{
    Todos, create_ics_file, create_ics_file_embedded, create_todos_file, disk_due_times_path,
};

/// Command line arguments for todos-cli
#[derive(Parser)]
#[command(author = "Federico Aguirre", version = env!("CARGO_PKG_VERSION"), about = "This CLI creates a TODO file for a given month.", long_about = None)]
struct Args {
    /// Year for the TODOS file
    #[arg(short = 'y', long, required = true)]
    year: i32,

    /// Month for the TODOS file (1-12)
    #[arg(short = 'm', long, required = true, value_parser = clap::value_parser!(u32).range(1..=12))]
    month: u32,

    /// Output file path for the TODOS file
    #[arg(short = 'p', long)]
    path: Option<String>,

    /// Generate the ICS calendar file (off by default; pass this flag to request it)
    #[arg(long, action = clap::ArgAction::SetTrue, overrides_with = "generate_ics")]
    generate_ics: bool,
}

fn main() {
    let args = Args::parse();

    let path = args.path.unwrap_or_else(|| {
        if let Ok(env_path) = std::env::var("TODOS_DEFAULT_PATH") {
            env_path
        } else {
            String::from(".")
        }
    });

    let output_path: PathBuf = path.into();
    let todos = Todos::new(args.year, args.month, output_path.clone());
    if let Err(e) = create_todos_file(&todos) {
        eprintln!("Error creating TODOS file: {}", e);
        std::process::exit(1);
    }

    if args.generate_ics {
        // Prefer an on-disk templates/ folder (editable override); fall
        // back to the rules embedded into the binary at compile time.
        let result = match disk_due_times_path() {
            Some(rules_path) => create_ics_file(&todos, &rules_path),
            None => create_ics_file_embedded(&todos),
        };
        if let Err(e) = result {
            eprintln!("Error creating ICS calendar: {}", e);
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn parses_valid_args() {
        let args = vec!["test-bin", "-y", "2025", "-m", "10", "-p", "~"];
        let parsed = Args::parse_from(args);
        assert_eq!(parsed.year, 2025);
        assert_eq!(parsed.month, 10);
        assert_eq!(parsed.path.as_deref(), Some("~"));
    }

    #[test]
    fn parses_long_args() {
        let args = vec!["test-bin", "--year", "2024", "--month", "1", "--path", "~"];
        let parsed = Args::parse_from(args);
        assert_eq!(parsed.year, 2024);
        assert_eq!(parsed.month, 1);
        assert_eq!(parsed.path.as_deref(), Some("~"));
    }

    #[test]
    fn path_is_optional() {
        let args = vec!["test-bin", "-y", "2025", "-m", "5"];
        let parsed = Args::parse_from(args);
        assert_eq!(parsed.year, 2025);
        assert_eq!(parsed.month, 5);
        assert!(parsed.path.is_none());
    }

    // #[test]
    // #[should_panic(
    //     expected = "error: unexpected argument found"
    // )]
    // fn fails_on_invalid_month() {
    //     let args = vec!["test-bin", "-y", "2025", "-m", "13"];
    //     let _ = Args::parse_from(args);
    // }

    #[test]
    fn verify_args() {
        use clap::CommandFactory;
        Args::command().debug_assert();
    }

    #[test]
    fn generate_ics_defaults_to_false() {
        let args = vec!["test-bin", "-y", "2025", "-m", "5"];
        let parsed = Args::parse_from(args);
        assert!(!parsed.generate_ics, "calendar generation must be opt-in");
    }

    #[test]
    fn parses_generate_ics_flag() {
        let args = vec!["test-bin", "-y", "2025", "-m", "5", "--generate-ics"];
        let parsed = Args::parse_from(args);
        assert!(
            parsed.generate_ics,
            "flag should request calendar generation"
        );
    }

    #[test]
    fn repeated_generate_ics_flag_is_accepted() {
        let args = vec![
            "test-bin",
            "-y",
            "2025",
            "-m",
            "5",
            "--generate-ics",
            "--generate-ics",
        ];
        let parsed = Args::parse_from(args);
        assert!(parsed.generate_ics, "repeated flag still means generate");
    }
}
