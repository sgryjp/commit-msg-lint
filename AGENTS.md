## Validation

Use [CONTRIBUTING.md](CONTRIBUTING.md) to choose checks for the areas you change.
In your completion report, list the checks you ran and note any relevant checks you could not run and why.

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

## Task-specific guidance

- **Issues:** Use the [GitHub workflow](docs/agents/issue-tracker.md) to fetch specs or manage issues.
- **Triage:** Use the [label mapping](docs/agents/triage-labels.md) when choosing a triage label.
- **Domain docs:** Consult the [domain guide](docs/agents/domain.md) for terminology and relevant ADRs.
