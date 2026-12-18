use std::fs;
use std::io::Write;
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

struct Cli {
    dir: TempDir,
}

impl Cli {
    fn new(config: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("rules.jsonc"), config).unwrap();
        Self { dir }
    }

    fn run(&self, args: &[&str], input: &[u8]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_commit-msg-lint"));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        command
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.dir.path())
            .env("USERPROFILE", self.dir.path())
            .env("XDG_CONFIG_HOME", self.dir.path().join("no-xdg-config"))
            .env(
                "GIT_CONFIG_GLOBAL",
                self.dir.path().join("no-global-config"),
            )
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .current_dir(self.dir.path());
        let parent = self.dir.path().parent().unwrap();
        let separator = if cfg!(windows) { b';' } else { b':' };
        if !parent.as_os_str().as_encoded_bytes().contains(&separator) {
            command.env("GIT_CEILING_DIRECTORIES", parent);
        }
        #[cfg(windows)]
        for name in ["SystemRoot", "TEMP", "TMP"] {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        let mut child = command
            .arg("--config")
            .arg(self.dir.path().join("rules.jsonc"))
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(input);
        child.wait_with_output().unwrap()
    }
}

fn diagnostics(output: &Output) -> &str {
    std::str::from_utf8(&output.stderr).unwrap()
}

#[test]
fn filtered_crlf_input_preserves_original_footer_lines_for_stdin_and_edit() {
    let cli =
        Cli::new(r#"{"version":1,"rules":{"breaking-change-token-style":{"style":"space-only"}}}"#);
    // Scissors matching requires the exact raw line, so its terminator is LF rather than CRLF.
    let input = b"# template\r\nfeat: change\r\n\r\n# instructions\r\nBREAKING-CHANGE:\r\n# ------------------------ >8 ------------------------\nBREAKING CHANGE:\r\n";
    fs::write(cli.dir.path().join("message"), input).unwrap();
    for args in [&[][..], &["--edit", "message"][..]] {
        let output = cli.run(args, input);
        assert_eq!(output.status.code(), Some(1), "{}", diagnostics(&output));
        assert!(output.stdout.is_empty());
        let lines: Vec<_> = diagnostics(&output).lines().collect();
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(
            lines
                .iter()
                .any(|line| line.contains(":5: error[breaking-change-empty-explanation]")),
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .any(|line| line.contains(":5: warning[breaking-change-token-style]")),
            "{lines:?}"
        );
    }
    assert_eq!(fs::read(cli.dir.path().join("message")).unwrap(), input);
}

#[test]
fn filtered_crlf_header_reports_missing_footer_on_its_original_line() {
    let cli = Cli::new(
        r#"{"version":1,"rules":{"breaking-change-marker-style":{"policy":"require-footer"}}}"#,
    );
    let output = cli.run(&["--strict"], b"# template\r\nfeat!: change\r\n");
    assert_eq!(output.status.code(), Some(1), "{}", diagnostics(&output));
    assert_eq!(
        diagnostics(&output).lines().count(),
        1,
        "{}",
        diagnostics(&output)
    );
    assert!(diagnostics(&output).contains(":2: warning[breaking-change-marker-style]"));
}

#[test]
fn marker_and_token_warnings_fail_only_in_strict_mode_or_when_promoted() {
    for (rule, message, id) in [
        (
            r#""breaking-change-marker-style":{"policy":"require-both"}"#,
            "feat!: change\n",
            "breaking-change-marker-style",
        ),
        (
            r#""breaking-change-token-style":{"style":"space-only"}"#,
            "feat: change\n\nBREAKING-CHANGE: migrate\n",
            "breaking-change-token-style",
        ),
    ] {
        let config = format!(r#"{{"version":1,"rules":{{{rule}}}}}"#);
        let cli = Cli::new(&config);
        for (args, code) in [(&[][..], 0), (&["--strict"][..], 1)] {
            let output = cli.run(args, message.as_bytes());
            assert_eq!(output.status.code(), Some(code), "{}", diagnostics(&output));
            assert_eq!(
                diagnostics(&output).lines().count(),
                1,
                "{}",
                diagnostics(&output)
            );
            assert!(diagnostics(&output).contains(&format!("warning[{id}]")));
        }
        let promoted = config
            .replace("{\"policy\"", "{\"severity\":\"error\",\"policy\"")
            .replace("{\"style\"", "{\"severity\":\"error\",\"style\"");
        let output = Cli::new(&promoted).run(&[], message.as_bytes());
        assert_eq!(output.status.code(), Some(1), "{}", diagnostics(&output));
        assert!(diagnostics(&output).contains(&format!("error[{id}]")));
    }
}

#[test]
fn empty_explanation_is_an_error_by_default_and_can_be_downgraded() {
    let message = b"feat: change\r\n\r\nBREAKING CHANGE:\r\n";
    let output = Cli::new(r#"{"version":1}"#).run(&[], message);
    assert_eq!(output.status.code(), Some(1), "{}", diagnostics(&output));
    assert!(diagnostics(&output).contains(":3: error[breaking-change-empty-explanation]"));
    let cli = Cli::new(
        r#"{"version":1,"rules":{"breaking-change-empty-explanation":{"severity":"warning"}}}"#,
    );
    for (args, code) in [(&[][..], 0), (&["--strict"][..], 1)] {
        let output = cli.run(args, message);
        assert_eq!(output.status.code(), Some(code), "{}", diagnostics(&output));
        assert!(diagnostics(&output).contains(":3: warning[breaking-change-empty-explanation]"));
    }
}

#[test]
fn ignored_messages_bypass_breaking_change_rules_even_in_strict_mode() {
    let cli = Cli::new(
        r#"{"version":1,"rules":{"breaking-change-marker-style":{"policy":"require-both"},"breaking-change-token-style":{"style":"space-only"}}}"#,
    );
    let output = cli.run(
        &["--strict"],
        b"fixup! feat: change\r\n\r\nBREAKING-CHANGE:\r\n",
    );
    assert_eq!(output.status.code(), Some(0), "{}", diagnostics(&output));
    assert!(output.stdout.is_empty() && output.stderr.is_empty());
}

#[test]
fn reserved_trailer_keys_are_configuration_errors_even_when_rules_are_disabled() {
    for (setting, rule) in [
        ("additional-known-keys", "trailer-format"),
        ("allowed-keys", "trailer-key-enum"),
        ("required-keys", "trailer-key-required"),
    ] {
        for key in ["BREAKING-CHANGE", "breaking-change", "Breaking-Change"] {
            let config = format!(
                r#"{{"version":1,"trailer":{{"{setting}":["{key}"]}},"rules":{{"{rule}":{{"enabled":false}}}}}}"#
            );
            let output = Cli::new(&config).run(&[], b"feat: change\n");
            assert_eq!(
                output.status.code(),
                Some(2),
                "{setting}: {}",
                diagnostics(&output)
            );
            assert!(
                diagnostics(&output).contains(setting),
                "{}",
                diagnostics(&output)
            );
        }
    }
}
