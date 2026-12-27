# Custom URI schemes in commit-message line-length rules

**Research date:** 2026-12-27

**Question:** Can existing commit-message linters register custom schemes for URL-related width exemptions?
This is evidence for [issue #76](https://github.com/sgryjp/commit-msg-lint/issues/76), not an adopted policy.

## Summary

- **commitlint:** The examined built-in body and footer line-length rules have a fixed,
  case-sensitive HTTP(S)-shaped substring exemption, not a scheme-registration option.
  A plugin can replace or supplement those rules, but that is custom code or a separate plugin,
  not configuration of the built-in matcher.
- **gitlint:** Its built-in body length rule has no URL exemption.
  Its built-in `ignore-body-lines` regex can match arbitrary custom schemes without code,
  but removes matching lines from the body for *other rules too*.
  `ignore-by-body` can instead disable B1 for an entire matching commit.
  Neither is a scheme registry or a width-only per-line exception.
- **Lintje:** Its documentation describes HTTP(S),
  but its source regex also matches some other `scheme://`-shaped strings by default.
  This is broad heuristic matching, not registration or proof of correct URI recognition.
  Its documented configuration does not offer a project-wide scheme list.

These conclusions concern the identified built-ins and versions; they do **not** rule out third-party plugins,
custom rules, wrappers, or other linters with different capabilities.
A separate URL validation rule or a validator's allowed-scheme list is not evidence of a line-length exception.

## commitlint

The latest release observed is
[v21.3.0, 2026-11-28](https://github.com/conventional-changelog/commitlint/releases/tag/v21.3.0), commit
`c0bce295b8c1fbc4f692ec05fb760c8b157fb708`.
At that revision, the
[body](https://github.com/conventional-changelog/commitlint/blob/c0bce295b8c1fbc4f692ec05fb760c8b157fb708/%40commitlint/rules/src/body-max-line-length.ts)
and
[footer](https://github.com/conventional-changelog/commitlint/blob/c0bce295b8c1fbc4f692ec05fb760c8b157fb708/%40commitlint/rules/src/footer-max-line-length.ts)
rules both call the same
[line-length helper](https://github.com/conventional-changelog/commitlint/blob/c0bce295b8c1fbc4f692ec05fb760c8b157fb708/%40commitlint/ensure/src/max-line-length.ts).
The helper splits on LF or CRLF and passes a line when it is within the limit, matches `/\bhttps?:\/\/\S+/`,
or matches its separate email-trailer regex.
Every line must pass.
It exempts the **entire** matching line from this length rule, including surrounding prose;
it does not remove just the URL's length.
Other enabled rules still apply.

The URL expression is a case-sensitive substring heuristic, not URI validation: `https://x` matches,
`HTTPS://x` alone does not, and `https://` without a following non-whitespace character does not.
`git://example.org` and `nostr:...` alone do not match it.
A string like `git+https://example.org` can nevertheless match the embedded `https://` after `+`;
that is incidental substring matching, **not** registration or understanding of `git+https` as a scheme.
It also does not guarantee a valid host.
The independent email-trailer exception may make a line pass even if its URL-like text does not match.
Header maximum length is a
[separate rule](https://github.com/conventional-changelog/commitlint/blob/c0bce295b8c1fbc4f692ec05fb760c8b157fb708/%40commitlint/rules/src/header-max-length.ts);
do not assume the body/footer URL exception applies to it.
The helper's
[length check](https://github.com/conventional-changelog/commitlint/blob/c0bce295b8c1fbc4f692ec05fb760c8b157fb708/%40commitlint/ensure/src/max-length.ts)
uses JavaScript string `.length`, i.e. UTF-16 code units rather than display columns.

The [rule reference](https://commitlint.js.org/reference/rules.html#body-max-line-length) documents a numeric limit,
and the
[conventional preset](https://github.com/conventional-changelog/commitlint/blob/c0bce295b8c1fbc4f692ec05fb760c8b157fb708/%40commitlint/config-conventional/src/index.ts)
enables both rules as errors with limit 100.
The generic rule configuration sets severity, applicability and value;
[level 0 disables a rule](https://commitlint.js.org/reference/rules-configuration.html).
The inspected rule signatures and helper take the numeric maximum, not a scheme list.
Raising the limit or disabling a rule affects non-URL lines too.
Parser options control message parsing, not this fixed matcher.
Whether a physical line goes through the body or footer rule depends on the configured parser.

The URL exception for body lines is documented in the
[v20.0.0 release](https://github.com/conventional-changelog/commitlint/releases/tag/v20.0.0); versions before that
release should not be assumed to behave the same.
Email-trailer exceptions are called out in the v21.3.0 release.
We also checked the
[current upstream helper at `7436f898`](https://github.com/conventional-changelog/commitlint/blob/7436f898916178b8b6bed442b2e6093d22dd3cb5/%40commitlint/ensure/src/max-line-length.ts),
observed on the research date, and found the same two regexes.
The sibling `../_sample-repos/commitlint` is older (`0022ebf9b483ffeaf2aa9e7c2df289523d31e766`):
it has the same HTTP(S) regex but not the later email-trailer exception.
It was used only as a supplement, not as a proxy for the latest release.

**Custom behavior:** [Official plugin documentation](https://commitlint.js.org/reference/plugins.html#rules-in-plugins)
permits JavaScript rule functions, including local plugins.
A plugin rule with a built-in rule's ID replaces it; alternatively,
disable the built-in and enable a differently named custom width rule.
The replacement must implement the desired length and exception policy for each relevant parsed section;
adding a rule that merely *validates* URLs will not change the built-in width check.
This is code or reliance on a separately implemented plugin, not a built-in `schemes` setting.
No inventory of third-party plugins was attempted.

## gitlint

For [gitlint v0.19.1](https://github.com/jorisroovers/gitlint/releases/tag/v0.19.1), released 2023-03-10,
[B1 `body-max-line-length`](https://jorisroovers.com/gitlint/latest/rules/builtin_rules/#b1-body-max-line-length)
defaults to 80 characters and exposes `line-length`.
The
[v0.19.1 source](https://github.com/jorisroovers/gitlint/blob/acc9d9de6369b76d22cb4167029d2035e8730b98/gitlint-core/gitlint/rules.py)
implements B1 through `MaxLineLength`, comparing Python `len(line)` with the maximum, without inspecting URLs or
schemes.
The same relevant B1 and I3 behavior was checked in upstream `main` at
[`4d911976`](https://github.com/jorisroovers/gitlint/blob/4d9119760056492eabc201bfad5de2f9e660b85f/gitlint-core/gitlint/rules.py),
observed 2026-12-27.
T1 is a separate title-length rule; I3 targets body lines, not the title.
Python character counts are not display columns.

A **built-in regex workaround**, available
since [v0.14.0](https://jorisroovers.com/gitlint/latest/rules/builtin_rules/#i3-ignore-body-lines),
can express selected URL shapes without writing a rule:

```ini
[ignore-body-lines]
regex=^(?:https?://|git://|nostr:)\S+
```

This example matches a body line **starting** with one of those lowercase prefixes followed immediately by
non-whitespace.
It does not match `Refs: git://...`, other casing, or URLs later in prose;
the user can choose a different Python regex for those shapes.
It is a general line filter, not a validator or a scheme registry.
The
[source for I3](https://github.com/jorisroovers/gitlint/blob/acc9d9de6369b76d22cb4167029d2035e8730b98/gitlint-core/gitlint/rules.py)
rebuilds the body without matching lines before other rules run.
Thus matched lines are not checked for trailing whitespace or hard tabs,
and removing text may affect body-wide checks such as minimum length.
The [official warning](https://jorisroovers.com/gitlint/latest/ignoring_commits/) also notes
that reported line numbers can differ from the original message.

[I2 `ignore-by-body`](https://jorisroovers.com/gitlint/latest/rules/builtin_rules/#i2-ignore-by-body) can match a body
line and set `ignore=body-max-line-length`, but then B1 is ignored for the **whole commit**, including unrelated long
lines.
The official [issue #255](https://github.com/jorisroovers/gitlint/issues/255) illustrates both side effects;
an `ignore` option scoped to I3's matching lines is discussed there as a proposal, not evidence that it shipped.
Raising B1's limit or ignoring B1 globally is broader again.

For a genuinely width-only, per-line custom exception,
gitlint supports [user-defined Python rules](https://jorisroovers.com/gitlint/latest/rules/user_defined_rules/) loaded
through `extra-path`.
The example in issue #255 subclasses `BodyMaxLineLength`; B1 must also be disabled to avoid duplicate enforcement.
This preserves other rules on those lines, subject to the custom implementation,
but requires distributing code and configuration.
It is distinct from I3's built-in regex and from any independently authored plugin.

## Lintje

The [v0.12.0 release](https://github.com/lintje/lintje/releases/tag/v0.12.0),
commit `512fe6f298d100f9d991d30a480a99cf74ffc0fd`, is dated 2026-08-05.
Its [documentation](https://lintje.dev/docs/rules/commit-message/#messagelinelength) describes a 72-column message-body
limit with exemptions for lines containing HTTP(S) URLs and lines in code blocks; its
[width documentation](https://lintje.dev/docs/rules/#a-note-about-unicode-display-width) describes display-width
measurement.
The
[implementation and tests](https://github.com/lintje/lintje/blob/512fe6f298d100f9d991d30a480a99cf74ffc0fd/src/rules/message_line_length.rs)
show a broader fixed regex:

```text
[^:/?#\s]{2,}://[^/?#\s]{2,}([\w\./?#=%^]+)
```

It is searched within each over-limit body line; a match skips that line's length issue.
Tests include `ftp://`, `ssh://`, `z39.50s://`, `ms-settings://`, `dict://`, and `facetime://`,
despite the HTTP(S)-focused prose.
This regex is not a URI grammar or a configurable allowlist: it requires `://`, matches substrings,
and has minimum/content constraints.
For example, the tests reject `s://tomdebruijn.com` and `https://t`,
so even some syntactically plausible forms are not recognized.
It does not provide general support for `nostr:...`-style opaque URIs.
A code-block exemption is separate from URL matching.

The [configuration documentation](https://lintje.dev/docs/configuration/) says there is no project-wide file to enable,
disable, or configure rules, though specific rules can be disabled per commit.
No scheme-list option for this width rule is documented or present in the examined implementation.
This finding is limited to that implementation and documented configuration,
not an assertion about external wrappers or future releases.

## Interpretation for this project

These examples show three different mechanisms: a fixed URL-shaped substring exemption,
configurable removal of entire body lines, and a broad fixed scheme-shaped regex.
None establishes a general convention for registering URI schemes specifically in width rules.
A separate allowlist in a URL validator would mean controlling accepted identifiers,
not necessarily exempting them from a length rule; similarly,
a plugin's arbitrary capabilities cannot be attributed to a built-in rule.
The investigation did not exhaust all linters or plugins and did not run an end-to-end cross-version test suite;
the examples above follow the cited implementations and tests.

For #76, a whole-line exemption is simple but can conceal overlong prose;
gitlint's line removal additionally changes unrelated diagnostics.
A scheme list or regex adds control but also requires clear token boundaries and configuration semantics.
Any design here should retain the project's [display-column and warning/error principles](../design-principles.md),
which differ from commitlint's and gitlint's character-counting checks,
and should preserve unrelated diagnostics where intended.
These are trade-offs, not a recommendation that a scheme registry is required.
