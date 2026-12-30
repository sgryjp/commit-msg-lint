# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
CLI versioning follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html);
the unsupported Rust library API is excluded from that compatibility policy,
as described in the [README](README.md#library-api-status).

## [Unreleased]

## [0.4.0] - 2026-12-30

### Added

- Publish the CLI on crates.io for installation with Cargo.
- Publish prebuilt CLI binaries for Windows, Linux, and macOS with GitHub Releases.

### Changed

- **Breaking:** building the CLI and Web demo now requires Rust 1.93 or later.
  Upgrade the Rust toolchain if it is older.

### Fixed

- Keep the README's pre-commit example aligned with the latest release.

## [0.3.0] - 2026-12-28

### Added

- Exempt HTTP(S) URIs, alone or with a trailer-shaped prefix, from body and trailer width diagnostics by default.
  Configure `display-width.url-exemption` as `iri` to include Unicode IRIs or `none` to disable this exception.
  Header width and independent diagnostics remain unchanged.

### Changed

- **Breaking:** replace `footer-max-width` with `trailer-max-width`.
  Ordinary trailer overrides move to the new rule, which warns above 100 display columns by default;
  breaking-change footers now follow `body-max-width`.
  Recognized cherry-pick markers and their owned continuation lines are exempt from width checks.
  Renaming a severity-only override uses the new 100-column threshold.
  To retain the former 72-column threshold, set it explicitly with the desired severity.
- Exclude unindented HTTP(S) URL starts from ordinary trailer starts, preventing spurious trailer diagnostics.
  This can also change classification and diagnostics in mixed paragraphs.

## [0.2.0] - 2026-12-20

### Added

- Show configuration diagnostics in the Web demo, with navigation to the relevant setting when available.
- Add example messages to the Web demo for trying trailing-period and display-width diagnostics.

### Changed

- Place the Web demo's message editor and diagnostics together, with configuration collapsed until needed.
- Use Solarized Light for the commit message editor in the Web demo.

## [0.1.0] - 2026-12-18

### Added

- Add trailer key allow-list, required-key, and case rules, with configurable known keys.
- Add `trailer-empty-value` to check recognized trailers for empty values.
- Add independent breaking-change marker, footer token, and explanation rules.
- Add inline diagnostics and line numbers to the Web demo.

### Changed

- Recognize trailer blocks in the last content paragraph, including multiline values.
  Treat both breaking-change footer spellings consistently and support multiline explanations.
- Use header, body, footer, and breaking-change boundaries for separator and width diagnostics.
  Ordinary body prose is no longer treated as a trailer merely because it resembles one.
  This reduces false rejections, but footer shape is not enforced on arbitrary lines: for example,
  `レビュー:値` remains part of the body and receives no trailer diagnostic.
  Unlike the distinction between recommended limits and required ones, this is a recognition boundary,
  so changing a rule's warning or error severity cannot recover those diagnostics.
- Lint results for existing messages may change as a result of these recognition changes
  and the new `trailer-empty-value` and `breaking-change-empty-explanation` rules, both enabled as errors by default.

### Fixed

- Keep the CLI name in usage messages consistent across platforms.

## [0.0.3] - 2026-11-22

### Added

- Lint a Git commit or explicit commit range with `--commits`.
  Messages use Git's UTF-8 display conversion,
  and shallow repositories are rejected to avoid potentially incomplete history.

### Changed

- Adopted dual MIT and Apache-2.0 licensing for the CLI and Web packages.
- Expanded the Git hook and commit message compatibility guidance.

## [0.0.2] - 2026-11-18

### Added

- Configurable ignores for recognized Git- and hosting-service-generated merge, revert, and autosquash messages,
  with custom header patterns; matched messages skip all lint rules.
- GitHub Releases are created automatically when a version tag is pushed.
- Published a pre-commit hook for linting commit messages, including successful-commit warnings.

## [0.0.1] - 2026-11-17

### Added

- A CLI and Web demo for checking commit messages against configurable rules for Conventional Commits.
- Reading messages from standard input or a file, with configurable diagnostics and strict mode.
- JSONC configuration with built-in defaults, default-configuration export, and a published JSON Schema.
- CLI filtering of Git comment lines and scissors sections, with environment variables to control each behavior.
- Agent-oriented usage guidance through `--help-for-agents`.
- Display-width-aware checks, including configurable handling of East Asian ambiguous-width characters.

### Changed

- The CLI, library, and Web demo share the same linting and configuration behavior;
  the CLI applies Git message filtering before linting by default.

[Unreleased]: https://github.com/sgryjp/commit-msg-lint/compare/0.4.0...HEAD
[0.4.0]: https://github.com/sgryjp/commit-msg-lint/compare/0.3.0...0.4.0
[0.3.0]: https://github.com/sgryjp/commit-msg-lint/compare/0.2.0...0.3.0
[0.2.0]: https://github.com/sgryjp/commit-msg-lint/compare/0.1.0...0.2.0
[0.1.0]: https://github.com/sgryjp/commit-msg-lint/compare/0.0.3...0.1.0
[0.0.3]: https://github.com/sgryjp/commit-msg-lint/compare/0.0.2...0.0.3
[0.0.2]: https://github.com/sgryjp/commit-msg-lint/compare/0.0.1...0.0.2
[0.0.1]: https://github.com/sgryjp/commit-msg-lint/releases/tag/0.0.1
