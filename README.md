# commit-msg-lint

A Git commit message linter with agents in mind. It reports recommended
limits as warnings and hard limits as errors, giving agents room to preserve
meaning. Warnings do not fail the check by default; `--strict` makes them fail.

Other features:

- **East Asian Width–aware line widths:** lines are measured in display columns,
  so wide characters such as Japanese count as two columns.
- **Conventional Commits by default:** built-in rules check the header, sections, and trailers;
  rule severities and width thresholds are configurable in JSONC.
- **Flexible input:** check a message from standard input, a file (`--edit`),
  or commits selected by a Git revision or range.
- **Agent guidance built in:** `commit-msg-lint --help-for-agents` prints usage instructions for agents.

[Try the browser demo](https://sgryjp.github.io/commit-msg-lint/);
it does not send your message or configuration to a server.

## Install the CLI

Building the CLI requires Rust 1.93 or later, matching the default Rust version in Ubuntu 26.04 LTS.
From a checkout with the Rust toolchain installed, build and install the CLI:

```sh
cargo install --path .
```

Once a version is published on crates.io, it can also be installed from the registry:

```sh
cargo install --locked commit-msg-lint
```

For releases that include prebuilt binaries,
download an archive from the [GitHub Releases](https://github.com/sgryjp/commit-msg-lint/releases) page, extract it,
and put the executable on your `PATH`.
Alternatively, once that version is on crates.io, use [cargo-binstall](https://github.com/cargo-bins/cargo-binstall):

```sh
cargo binstall commit-msg-lint
```

The release workflow builds binaries for `x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`,
`aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, and `aarch64-apple-darwin`.
Linux binaries are built on Ubuntu 24.04 and require a compatible glibc.
Check the release's assets for availability; older releases may not contain binaries.
Binstall may fall back to another source or build from source if a compatible binary is unavailable.

## Set up a Git hook

Choose a setup based on your environment:

- If you use pre-commit, [add the pre-commit hook](#pre-commit).
  It builds the CLI on first run, so you can skip the CLI installation above.
- To try the linter locally with Git 2.54 or later, [set up a config-based hook](#config-based-hook).
  This requires the installed CLI.
- If you already have a `commit-msg` hook, [add the linter to it](#existing-commit-msg-hook).
  This also requires the installed CLI.

### pre-commit

Add the hook to `.pre-commit-config.yaml`, using a release tag or commit containing `.pre-commit-hooks.yaml`:

```yaml
repos:
  - repo: https://github.com/sgryjp/commit-msg-lint
    rev: 0.4.0
    hooks:
      - id: commit-msg-lint
```

Install the `commit-msg` stage explicitly; plain `pre-commit install` installs a different stage:

```sh
pre-commit install --hook-type commit-msg
```

The first run builds the CLI and may need network access.
See the [Git hook guide](docs/git-hooks.md) for prerequisites, offline use, strict mode, and troubleshooting.

### Config-based hook

For a lightweight local trial with Git 2.54 or later, first install the CLI and ensure it is on Git's hook `PATH`.
Run once from the repository where you want to check messages:

```sh
git config set --local hook.commit-msg-lint.command 'commit-msg-lint --edit'
git config set --local --append hook.commit-msg-lint.event commit-msg
```

Git supplies the message filename to the configured command.
Local configuration is not shared with other clones.
Configured hooks run alongside an existing hook, so a hook that also runs this linter can cause duplicate checks.
See the [Git hook guide](docs/git-hooks.md#config-based-hooks) for inspection and removal.

### Existing commit-msg hook

In an existing hook, pass Git's message file argument to the installed CLI:

```sh
commit-msg-lint --edit "$1"
```

## Configure the linter

The built-in defaults apply when no configuration is found;
`commit-msg-lint.jsonc` at the Git repository root overrides selected settings.
Use `--config <path>` to select a file explicitly.
From the repository root, generate editable defaults or a schema matching the installed CLI with:

```sh
commit-msg-lint --print-default-config > commit-msg-lint.jsonc
commit-msg-lint --print-config-schema > commit-msg-lint.schema.json
```

Redirection overwrites the destination files.
See the [configuration reference](docs/references/configuration.md) for discovery and schema compatibility,
and the [rule defaults](docs/references/lint-rules.md#built-in-rules).
The [JSONC decision record](docs/adr/0003-jsonc-configuration.md) explains the format choice.

## Caveats and current limitations

- Lint rule warnings can print while the command succeeds; `--strict` makes them fail.
  See [exit codes](docs/references/cli.md#diagnostics-and-exit-codes).
- History input accepts one Git revision or explicit two-dot and three-dot ranges, and rejects shallow repositories.
  The [history input guide](docs/references/cli.md#history-input) explains Git selection semantics
  and CI history requirements.
- For standard input and `--edit`, CLI comment and scissors filtering is enabled by default
  and approximates Git cleanup, so the checked content can differ from what Git retains.
  See [filtering](docs/references/cli.md#message-filtering).
  History input checks Git's display-oriented messages without those filters;
  see the [history input limitations](docs/references/cli.md#history-input).
- By default, recognized generated-message headers bypass all rules, even with `--strict`; matching is based on text,
  not provenance.
  See [ignored messages](docs/references/configuration.md#ignored-messages).
- Custom rules and hook installation are not currently supported.

## Using from agents

Run `commit-msg-lint --help-for-agents` or read the [agent usage guide](docs/agent-usage.md).

## Reference

- [CLI](docs/references/cli.md): options, [history input](docs/references/cli.md#history-input),
  [filtering](docs/references/cli.md#message-filtering),
  and [diagnostics and exit codes](docs/references/cli.md#diagnostics-and-exit-codes)
- [Configuration](docs/references/configuration.md): discovery, schema,
  and [ignored messages](docs/references/configuration.md#ignored-messages)
- [Lint rules](docs/references/lint-rules.md): defaults, severity overrides, and width thresholds
- [Message format](docs/references/message-format.md): parsing and rule behavior
- [Agent usage](docs/agent-usage.md) and [Git hooks](docs/git-hooks.md)
- [Design principles](docs/design-principles.md), [glossary](GLOSSARY.md), and [decision records](docs/adr/)

## Library API status

This package primarily provides a CLI.
Its Rust library API is an implementation detail and is not yet supported as a stable public API.
It may change or be removed without notice, including in patch releases.
This policy applies to the Rust API, not to the CLI.

## Development

See [Contributing](CONTRIBUTING.md) for development and validation,
and the [Changelog](CHANGELOG.md) for release history.

## License

Licensed under either the [MIT License](LICENSE-MIT) or the [Apache License, Version 2.0](LICENSE-APACHE),
at your option.
