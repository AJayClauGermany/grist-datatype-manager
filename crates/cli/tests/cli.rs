//! Runs the real binary.

#[cfg(test)]
mod tests {
    use std::process::{Command, Output};

    fn app(args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_app"))
            .args(args)
            .output()
            .unwrap()
    }

    #[test]
    fn says_its_version() {
        let output = app(&["about"]);
        assert!(output.status.success());
        assert_eq!(
            output.stdout,
            concat!(env!("CARGO_PKG_VERSION"), "\n").as_bytes()
        );
    }

    #[test]
    fn reviews_a_document() {
        let output = app(&["review", "../grist/tests/fixtures/studio.grist"]);
        assert!(output.status.success());
        let review: app_core::Review = serde_json::from_slice(&output.stdout).unwrap();
        let assignee = review
            .choices
            .iter()
            .find(|choices| choices.column.to_string() == "Tasks.Assignee")
            .unwrap();
        assert_eq!(assignee.missing[0].text, "Margaret");
    }

    #[test]
    fn says_why_a_file_cannot_be_read() {
        let output = app(&["read", "Cargo.toml"]);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("not a Grist document"));
    }

    #[test]
    fn reports_errors_on_stderr() {
        let output = app(&["unknown"]);
        assert!(!output.status.success());
        assert_eq!(output.stdout, b"");
        assert!(String::from_utf8_lossy(&output.stderr).contains("unrecognized subcommand"));
    }
}
