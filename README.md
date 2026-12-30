# commit-msg-lint

A Git commit message linter built with coding agents and multilingual teams in mind.
It checks [Conventional Commit](GLOSSARY.md) rules by default, measures line width in East Asian Width display columns,
and separates recommended limits (warnings) from hard limits (errors) so agents have room to preserve meaning.

[Try the browser demo](https://sgryjp.github.io/commit-msg-lint/) — nothing is sent to a server.

## Why commit-msg-lint?

Most commit message linters either fail hard on every style recommendation or count characters instead of visual width.
`commit-msg-lint` takes a different approach (see the [design principles](docs/design-principles.md)):

```sh
# 30 characters, 54 display columns (wide characters count as 2 columns)
printf '%s\n' 'feat: 認証トークン更新処理でのタイムアウトを再試行する' | commit-msg-lint
# <stdin>:1: warning[header-max-width] display width 54 exceeds 50
# exits 0 — pass --strict to make warnings fail

# Exceeding a hard limit (72 display columns) fails with exit code 1
printf '%s\n' \
  'feat: 認証トークン更新処理でのタイムアウトを再試行する' \
  '' \
  'トークン期限切れ直前の競合エラーを防ぐため、指数バックオフ付きで再試行する。' \
  | commit-msg-lint
# <stdin>:1: warning[header-max-width] display width 54 exceeds 50
# <stdin>:3: error[body-max-width] display width 76 exceeds 72
# exits 1
```

Key capabilities:

- **Warnings vs. errors:** recommended limits emit warnings while exiting `0`,
  giving coding agents discretion to keep clear wording instead of awkwardly truncating it.
  Hard limits emit errors and exit `1`; `--strict` promotes warnings to errors.
- **East Asian Width–aware display columns:** line widths are measured in display columns,
  so wide characters such as Japanese count as two columns rather than one.
- **Conventional Commits by default:** built-in lint rules validate the header, sections, and trailers,
  with configurable severities and width thresholds in JSONC.
- **Flexible input:** lint a message from standard input, a file (`--edit`),
  or commits selected by a Git revision or range.

## Quick start

### Install

Install a prebuilt binary with [cargo-binstall](https://github.com/cargo-bins/cargo-binstall)
or download an archive from [GitHub Releases](https://github.com/sgryjp/commit-msg-lint/releases):

```sh
cargo binstall commit-msg-lint
```

Or build and install from [crates.io](https://crates.io/crates/commit-msg-lint) (requires Rust 1.93+):

```sh
cargo install --locked commit-msg-lint
```

From a local checkout, run `cargo install --path .`.
Prebuilt binaries are published for Windows (`x86_64`), Linux GNU
(`x86_64`, `aarch64`, built on Ubuntu 24.04), and macOS (`x86_64`, `aarch64`).

### Run

```sh
# Standard input
printf '%s\n' 'feat: add parser' | commit-msg-lint

# Message file (ignores standard input)
commit-msg-lint --edit .git/COMMIT_EDITMSG

# Git revision or range
commit-msg-lint --commits origin/main..HEAD
```

## Setup

### Git hooks

Choose a hook setup for your environment
(see the [Git hook guide](docs/git-hooks.md) for strict mode, offline use, and troubleshooting):

#### pre-commit

Add the hook to `.pre-commit-config.yaml` (builds the CLI automatically on first run, so no separate install is needed):

```yaml
repos:
  - repo: https://github.com/sgryjp/commit-msg-lint
    rev: 0.4.0
    hooks:
      - id: commit-msg-lint
```

Install the `commit-msg` stage explicitly:

```sh
pre-commit install --hook-type commit-msg
```

#### Config-based hook

With Git 2.54 or later and the CLI on your `PATH`, register a local hook in a repository:

```sh
git config set --local hook.commit-msg-lint.command 'commit-msg-lint --edit'
git config set --local --append hook.commit-msg-lint.event commit-msg
```

See the [Git hook guide](docs/git-hooks.md#config-based-hooks) for inspection and removal.

#### Existing commit-msg hook

Pass Git's message file argument to the installed CLI:

```sh
commit-msg-lint --edit "$1"
```

### Coding agents

Coding agents can pipe a drafted message directly to `commit-msg-lint` before committing, fixing errors
(exit `1`) while using judgment on warnings (exit `0`):

```sh
printf '%s\n' 'feat: add parser' | commit-msg-lint
```

When linting a completed message verbatim
(for example, one that intentionally keeps lines starting with `#`), disable comment and scissors filtering:

```sh
printf '%s\n' 'feat: add parser' '' '# retained text' | \
  COMMIT_MSG_LINT_STRIP_COMMENTS=false \
  COMMIT_MSG_LINT_CUT_SCISSORS=false \
  commit-msg-lint
```

See the [agent usage guide](docs/agent-usage.md)
(or run `commit-msg-lint --help-for-agents`)
for full details on exit codes, filtering, and aligning with existing hooks.

## Configuration

Built-in defaults apply when no configuration file is present.
Place `commit-msg-lint.jsonc` at the Git repository root to override selected settings,
or pass `--config <path>` explicitly.

Generate an editable default configuration from the repository root:

```sh
commit-msg-lint --print-default-config > commit-msg-lint.jsonc
```

Redirection overwrites the destination file.
See the [configuration reference](docs/references/configuration.md) for discovery and schema compatibility,
and the [lint rules reference](docs/references/lint-rules.md#built-in-rules) for built-in defaults.

## Documentation

- [CLI reference](docs/references/cli.md): options, [history input](docs/references/cli.md#history-input),
  [message filtering](docs/references/cli.md#message-filtering),
  and [diagnostics and exit codes](docs/references/cli.md#diagnostics-and-exit-codes)
- [Configuration reference](docs/references/configuration.md): discovery, schema,
  and [ignored messages](docs/references/configuration.md#ignored-messages)
- [Lint rules](docs/references/lint-rules.md) and [message format](docs/references/message-format.md)
- [Agent usage guide](docs/agent-usage.md) and [Git hook guide](docs/git-hooks.md)
- [Design principles](docs/design-principles.md), [glossary](GLOSSARY.md), and [decision records](docs/adr/)

## Development

See [Contributing](CONTRIBUTING.md) for development and validation,
and the [Changelog](CHANGELOG.md) for release history.

This package primarily provides a CLI.
Its Rust library API is an implementation detail and is not yet covered by SemVer guarantees
(it may change or be removed without notice, including in patch releases; see `src/lib.rs`).

## License

Licensed under either the [MIT License](LICENSE-MIT) or the [Apache License, Version 2.0](LICENSE-APACHE),
at your option.
