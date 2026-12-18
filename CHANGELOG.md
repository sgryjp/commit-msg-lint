# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Add the `trailer-empty-value` rule, reporting recognized trailers that have no value.
- Add trailer key allow-list, required-key, and case rules, with configured policy keys anchoring mixed trailer blocks.
- Add independent breaking-change marker, footer token, and explanation rules.

### Changed

- Recognize both breaking-change footer spellings and multiline explanations alike, using footer width limits.
  The reserved `BREAKING-CHANGE` key is no longer accepted in trailer key settings.
- Run rumdl on changed Markdown files and format changed Web JavaScript files with Biome.
- Recognize trailer blocks in the last content paragraph, with configurable known keys.
  A `(cherry picked from commit ` line anchors recognition without being treated as a trailer.
  Header, body, footer, and breaking-change boundaries now determine separator and width diagnostics;
  ordinary body prose is no longer treated as a trailer merely because it resembles one.
  This reduces false rejections, but footer shape is not enforced on arbitrary lines: for example,
  `レビュー:値` remains part of the body and receives no trailer diagnostic.
  Unlike the distinction between recommended limits and required ones, this is a recognition boundary,
  so changing a rule's warning or error severity cannot recover those diagnostics.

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

[Unreleased]: https://github.com/sgryjp/commit-msg-lint/compare/0.0.3...HEAD
[0.0.3]: https://github.com/sgryjp/commit-msg-lint/compare/0.0.2...0.0.3
[0.0.2]: https://github.com/sgryjp/commit-msg-lint/compare/0.0.1...0.0.2
[0.0.1]: https://github.com/sgryjp/commit-msg-lint/releases/tag/0.0.1
