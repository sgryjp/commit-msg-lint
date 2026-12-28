## Cross-platform tests

- Keep CLI tests portable across supported platforms, including Windows.
  Avoid hard-coding platform-specific details such as `.exe` suffixes, path separators,
  and line endings unless they are the behavior under test.
- Clap's displayed binary name is fixed with `bin_name = "commit-msg-lint"`;
  preserve this setting and its regression test.

## Design principles

When designing or reviewing changes,
check them against the [design principles](docs/design-principles.md) and explain any trade-offs.

## Changelog review

When adding or reviewing `CHANGELOG.md` entries:

- In each change-type section, place breaking changes before non-breaking changes.
- Prefix each breaking entry with `**Breaking:**` and describe the affected behavior and any required migration action.

## Issues and pull requests

Write issues and pull requests in English, including drafts.

## Agent skills

### Issue tracker

Issues and specs live in this repo's GitHub Issues.
See `docs/agents/issue-tracker.md`.

### Triage labels

Use the default triage labels: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, and `wontfix`.
See `docs/agents/triage-labels.md`.

### Domain docs

Use the single-context layout: `GLOSSARY.md` at the repo root and ADRs in `docs/adr/`.
See `docs/agents/domain.md` for domain vocabulary and ADR guidance, including capitalization when writing documentation.
