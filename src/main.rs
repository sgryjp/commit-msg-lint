mod cli_policy;
mod history;
mod input;
mod recognition;

use clap::error::{ContextKind, ContextValue};
use clap::{CommandFactory, Parser};
use commit_msg_lint::{config, lint, schema};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "commit-msg-lint",
    bin_name = "commit-msg-lint",
    version,
    about = "Lint a message from standard input, a file, or selected Git commits."
)]
struct Arguments {
    #[arg(
        long,
        value_name = "PATH",
        help = "Read the message from a file instead of standard input."
    )]
    edit: Option<PathBuf>,
    #[arg(
        long,
        value_name = "REVISION-OR-RANGE",
        conflicts_with = "edit",
        help = "Lint messages stored in one commit or selected by an explicit Git range."
    )]
    commits: Option<String>,
    #[arg(
        long,
        value_name = "PATH",
        help = "Use the specified configuration file instead of discovering one."
    )]
    config: Option<PathBuf>,
    #[arg(
        long,
        help = "Treat Lint Rule warnings as failures without changing their severity."
    )]
    strict: bool,
    #[arg(long, hide = true)]
    debug_parse: bool,
    #[arg(long, hide = true, requires = "debug_parse", value_parser = parse_trailer_key)]
    debug_trailer_key: Vec<String>,
    #[arg(
        long,
        help = "Print agent-oriented usage guidance and exit. Cannot be combined with other options."
    )]
    help_for_agents: bool,
    #[arg(
        long,
        help = "Print the built-in default configuration as JSON and exit. Cannot be combined with other options."
    )]
    print_default_config: bool,
    #[arg(
        long,
        help = "Print the configuration JSON Schema and exit. Cannot be combined with other options."
    )]
    print_config_schema: bool,
}

fn parse_trailer_key(key: &str) -> Result<String, String> {
    if key.is_empty()
        || key.starts_with([' ', '\t'])
        || key.contains([
            ':', '\r', '\n', '\u{000b}', '\u{000c}', '\u{0085}', '\u{2028}', '\u{2029}',
        ])
    {
        return Err("trailer key must be nonempty, contain no colon or line break, and not start with space or tab".to_owned());
    }
    Ok(key.to_owned())
}

#[derive(serde::Serialize)]
struct DebugReport<'a> {
    source: &'a str,
    registered_keys: &'a [String],
    #[serde(flatten)]
    result: recognition::Result,
}

fn write_debug_report(
    source: &str,
    lines: &[input::Line<'_>],
    keys: &[String],
) -> Result<(), String> {
    let report = DebugReport {
        source,
        registered_keys: keys,
        result: recognition::recognize(lines, keys),
    };
    let mut json = serde_json::to_string(&report)
        .map_err(|error| format!("cannot serialize debug report: {error}"))?;
    json.push('\n');
    write_stdout(&json, "debug report")
}

fn discover_config() -> Result<Option<PathBuf>, String> {
    let output = cli_policy::git_command()
        .args(["rev-parse", "--show-toplevel"])
        .env("LC_ALL", "C")
        .output()
        .map_err(|e| format!("cannot discover Git repository: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("not a git repository") {
            return Ok(None);
        }
        return Err(format!("cannot discover Git repository: {}", stderr.trim()));
    }
    let root = String::from_utf8(output.stdout)
        .map_err(|e| format!("Git repository path is not UTF-8: {e}"))?;
    let path = Path::new(root.trim_end_matches(['\r', '\n'])).join("commit-msg-lint.jsonc");
    match std::fs::symlink_metadata(&path) {
        Ok(_) => Ok(Some(path)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot inspect {}: {e}", path.display())),
    }
}

fn load_config(config_path: Option<PathBuf>) -> Result<config::Config, String> {
    let config_path = match config_path {
        Some(path) => Some(path),
        None => discover_config()?,
    };
    match config_path {
        Some(path) => {
            let content = std::fs::read_to_string(&path)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            config::Config::parse(&content)
                .map_err(|e| format!("invalid configuration {}: {e}", path.display()))
        }
        None => Ok(config::Config::default()),
    }
}

fn write_stdout(content: &str, description: &str) -> Result<(), String> {
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(content.as_bytes())
        .and_then(|()| stdout.flush())
        .map_err(|error| format!("cannot write {description} to standard output: {error}"))
}

fn run() -> Result<u8, String> {
    let raw_args: Vec<_> = std::env::args_os().skip(1).collect();
    for option in [
        "--help-for-agents",
        "--print-default-config",
        "--print-config-schema",
    ] {
        if raw_args.len() != 1 && raw_args.iter().any(|argument| argument == option) {
            return Err(format!("{option} cannot be combined with other arguments"));
        }
    }

    let args = Arguments::try_parse().unwrap_or_else(|mut error| {
        if matches!(
            error.get(ContextKind::SuggestedArg),
            Some(ContextValue::String(suggestion))
                if suggestion == "--debug-parse" || suggestion == "--debug-trailer-key"
        ) {
            let uses_debug_options = raw_args.iter().take_while(|arg| *arg != "--").any(|arg| {
                arg.to_str().is_some_and(|arg| {
                    arg == "--debug-parse"
                        || arg == "--debug-trailer-key"
                        || arg.starts_with("--debug-parse=")
                        || arg.starts_with("--debug-trailer-key=")
                })
            });
            if !uses_debug_options {
                let command = Arguments::command();
                let public_args = command.get_arguments().filter(|arg| {
                    !matches!(arg.get_id().as_str(), "debug_parse" | "debug_trailer_key")
                });
                let public_command = clap::Command::new("commit-msg-lint")
                    .bin_name("commit-msg-lint")
                    .version(env!("CARGO_PKG_VERSION"))
                    .args(public_args.cloned());
                if let Err(public_error) = public_command.try_get_matches_from(std::env::args_os())
                {
                    public_error.exit();
                }
            }
            error.remove(ContextKind::SuggestedArg);
        }
        error.exit()
    });
    if args.print_config_schema {
        let schema = schema::config_schema_json()
            .map_err(|error| format!("cannot serialize configuration schema: {error}"))?;
        write_stdout(&schema, "configuration schema")?;
        return Ok(0);
    }
    if args.print_default_config {
        let defaults = config::Config::default_json()
            .map_err(|error| format!("cannot serialize default configuration: {error}"))?;
        write_stdout(&defaults, "default configuration")?;
        return Ok(0);
    }
    if args.help_for_agents {
        write_stdout(include_str!("../docs/agent-usage.md"), "agent usage")?;
        return Ok(0);
    }

    if let Some(revision) = args.commits.as_deref() {
        let config = load_config(args.config)?;
        return history::lint_commits(
            revision,
            &config,
            args.strict,
            args.debug_parse
                .then_some(args.debug_trailer_key.as_slice()),
        );
    }

    let policy = cli_policy::FilterPolicy::from_environment()?;
    let prefix = policy.comment_prefix()?;
    let config = load_config(args.config)?;
    let (source, input) = match args.edit {
        Some(path) => {
            let content = std::fs::read_to_string(&path)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            (path.to_string_lossy().into_owned(), content)
        }
        None => {
            let mut input = String::new();
            io::stdin()
                .read_to_string(&mut input)
                .map_err(|e| format!("cannot read standard input: {e}"))?;
            ("<stdin>".to_string(), input)
        }
    };
    let diagnostics = lint::lint_filtered(
        &input,
        &config,
        &prefix,
        policy.strip_comments,
        policy.cut_scissors,
    );
    let mut failed = false;
    for diagnostic in diagnostics {
        eprintln!(
            "{}:{}: {}[{}] {}",
            source, diagnostic.line, diagnostic.severity, diagnostic.rule, diagnostic.message
        );
        failed |= diagnostic.severity == config::Severity::Error || args.strict;
    }
    if args.debug_parse {
        let lines =
            input::filtered_lines(&input, &prefix, policy.strip_comments, policy.cut_scissors);
        write_debug_report(&source, &lines, &args.debug_trailer_key)?;
    }
    Ok(u8::from(failed))
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "commit-msg-lint: {error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn command_bin_name_is_fixed() {
        assert_eq!(Arguments::command().get_bin_name(), Some("commit-msg-lint"));
    }
}
