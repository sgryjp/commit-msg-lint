# URL-only breaking-change footer evidence

**Research date:** 2026-12-27

**Question:** Do real commit messages have a `BREAKING CHANGE:`
or `BREAKING-CHANGE:` explanation consisting only of an HTTP(S) URL?
This investigates evidence for issue [#76](https://github.com/sgryjp/commit-msg-lint/issues/76);
it does not settle the lint policy.

## Finding

No URL-only breaking-change explanation was found in the full history reachable from the local refs in the 11 sample
repositories.
This is a bounded negative result, not evidence that such a message has never existed elsewhere.

The search found 556 exact-uppercase, space-spelled `BREAKING CHANGE:` marker lines and 11 case variants.
It found no `BREAKING-CHANGE:` line, in either case.
Twenty-four exact-uppercase marker passages contained an HTTP(S)-matching string;
all also contained explanation text beyond the URL.
None had a marker value consisting only of a bare or angle-bracket URL.
When the marker line was empty, no passage began with a URL as its first nonblank explanation line.

There are nevertheless long URL-bearing breaking-change lines.
Across those 24 passages, 28 physical lines contained an HTTP(S) candidate; 17 lines exceeded 72 ASCII display columns.
These are examples of URL plus explanation, not URL-only explanations.
One especially relevant near-match has a standalone 79-column URL on a later line,
but the marker line already contains explanation text;
the current linter also classifies that URL line
as a malformed ordinary trailer rather than a breaking-change explanation.

## Scope

The scan covered every Git repository directly under `../_sample-repos/` at research time.
The directory contained 11 repositories.
For each, the search used all commits reachable from **any locally present ref**, including merge commits;
it did not impose a date cutoff or a recent-commit limit.
All 11 clones reported `git rev-parse --is-shallow-repository` as `false`.
No fetch was performed.

`git log --all` visits each commit object once per repository even when several refs reach it.
The table's total of 2,592,919 is the sum of those per-repository counts;
no cross-repository hash deduplication was applied.
The broad grep count is also per repository and counts each matching commit once.
It is a prefilter, not a count of footer messages.

| Repository | Local refs | Unique commits reachable from refs | Commits matching `BREAKING` (case-insensitive) | Exact uppercase marker lines |
| --- | ---: | ---: | ---: | ---: |
| [Angular](https://github.com/angular/angular) | 1,471 | 64,937 | 1,215 | 498 |
| [commitlint](https://github.com/conventional-changelog/commitlint) | 282 | 4,128 | 58 | 22 |
| [CPython](https://github.com/python/cpython) | 697 | 175,488 | 151 | 0 |
| [Git](https://github.com/git/git) | 1,033 | 86,832 | 355 | 0 |
| [Linux](https://github.com/torvalds/linux) | 962 | 1,531,081 | 3,528 | 0 |
| [MDN translated content](https://github.com/mdn/translated-content) | 20 | 42,935 | 21 | 0 |
| [Node.js](https://github.com/nodejs/node) | 1,044 | 113,440 | 451 | 0 |
| [Rust](https://github.com/rust-lang/rust) | 181 | 358,332 | 2,239 | 3 |
| [textlint-ja](https://github.com/textlint-ja/textlint-rule-preset-ja-technical-writing) | 54 | 788 | 3 | 1 |
| [VS Code](https://github.com/microsoft/vscode) | 6,932 | 204,586 | 204 | 0 |
| [Vue](https://github.com/vuejs/core) | 397 | 10,372 | 40 | 32 |
| **Total (sum across repositories)** | **13,073** | **2,592,919** | **8,265** | **556** |

For checking the exact ref set used,
the following SHA-256 fingerprints are of each repository's sorted `refname objectname` lines from
`git for-each-ref --format='%(refname) %(objectname)'`, joined with LF and a final LF:

```text
angular                  7d171d99e3a3771dae67b39a4f62de95292ff83b534f65bf6e9a1254f0b1ec58
commitlint               ecd772ffcf1d65885cf887bf489eebd81d52ac668331bd609b30ed058219c520
cpython                  d617b5ea130bb4ee4845c46b88e2ac7d2c28df988f8a478c3f8663d9a20d0697
git                      55c8c90d3a21b9f9a4957a551baa5740747f910e03023da88d5b202987afa35d
linux                    a17d8e6d7fd90643cce6196bdee6fa82336f9541ac7e66911bbd1bd410549ba5
mdn-translated-content   fe7b54ed03ae89e2bc8fabdbc11a639737c6fe1480de46062324faf818b52a94
node                     64752a0530ee6385a2f20580dff8ace156084ba34232cb9680f094581bf7a4a7
rust                     426bd237906581c22adfd367121fead79b37b7ac4933ccda24c77e2182eafd5d
textlint-ja              3ca5db83ebbc6d6d42f0873f5ceb451ed844dc1208a5c6475b9bdd2f2126b06e
vscode                   2589e7f1cc2cf930bdd0551ec3b0555b5f0249e9784b00a716e3d1aa8b35c39f
vue                      42504e6e241fe7014dacc92e16447dd99aa2de4afe9f6b9a095db14f11724394
```

This fixes the local-ref snapshot by fingerprint, not the full contents of all 13,073 refs.
A later fetch or ref update can change the result.
The search does not include unreachable objects, refs that were not present locally, or unfetched upstream history.

## Search rules and interpretation

The broad candidate pass was equivalent to:

```sh
git -C ../_sample-repos/<repo> log --all \
  --regexp-ignore-case --grep=BREAKING \
  -z --format='%H%x00%cI%x00%B'
```

It returned 8,265 commits across the sample.
Candidate messages were decoded as UTF-8, CRLF was normalized to LF, and physical lines were examined.
Marker lines were counted using the line-anchored pattern `^BREAKING(?: |-)CHANGE[ \t]*:`.
An exact-case pass and a case-insensitive pass were both made.
The project reference says breaking markers are unindented,
exact uppercase `BREAKING CHANGE` or `BREAKING-CHANGE` tokens followed by a colon;
see [message-format reference](../references/message-format.md#breaking-change-footers).
The 556 exact-uppercase matches all used the space spelling.
The other 11 space-spelled matches were case variants; no hyphen-spelled variant appeared.
A matching line is a syntactic occurrence,
not proof by itself that the message's footer heuristic accepts it as a breaking-change footer.

An HTTP(S) candidate used the case-insensitive pattern `https?://[^\s<>"']+`.
This is intentionally a search pattern, not URL validation:
it can include terminal punctuation and cannot establish that a link works.
A line or explanation was considered URL-only only when its nonblank text, after trimming surrounding whitespace,
matched exactly either that bare form or `<https?://...>`.
Prose, Markdown link syntax, punctuation outside the candidate,
and additional nonblank explanation text therefore do not count as URL-only.

To find nearby URLs, the marker's text after the colon
and following lines were grouped through the next unindented general footer token
(`Token: ` or `Token #`), another breaking marker, or end of message.
Blank lines did not end the group.
This is a line-oriented survey aid informed by the project heuristic,
not a second implementation of the linter's complete footer parser.
The direct test for a marker value consisting solely of a URL,
and for an empty marker followed by a URL as the first explanation line, does not depend on that grouping heuristic;
both counts were zero.
Every one of the 24 URL-bearing passages also had other nonblank explanation text.

For reproducibility of counts and candidate messages, enumerate all local refs and their reachable commits,
then run the broad `git log` command above for each repository.
For each NUL-delimited `%H`, `%cI`, `%B` record, apply the marker and URL patterns above.
For every marker, test the marker-line payload and the first nonblank subsequent line separately,
then inspect all subsequent nonblank lines up to the next general footer boundary.
`git show -s --format=%B <full-hash>` retrieves the owning message for verification.
Do not use `--no-merges` or `-n 1000` for this full-history result.

## Observed forms and verified examples

| Form | Result in this search |
| --- | --- |
| Bare URL is the entire value on a `BREAKING CHANGE:` line | 0 |
| `<URL>` is the entire value on a marker line | 0 |
| Empty marker line, then a URL as the first nonblank explanation line | 0 |
| `BREAKING-CHANGE:` spelling, including case variants | 0 |
| URL in a marker passage with other explanation text | 24 passages; 28 URL-bearing physical lines, 17 over 72 ASCII columns |
| Standalone URL line after a marker line that already has explanatory text | 1 passage; see textlint-ja below |

**Standalone continuation line, but not a URL-only explanation.** In
[textlint-ja commit `608770201f9ab25a8f6baaf1bdfe1736a7eadd7c`](https://github.com/textlint-ja/textlint-rule-preset-ja-technical-writing/commit/608770201f9ab25a8f6baaf1bdfe1736a7eadd7c),
the message is:

```text
BREAKING CHANGE: update to extlint-rule-no-dropping-the-ra to v2

https://github.com/textlint-ja/textlint-rule-no-dropping-the-ra/releases/v2.0.0
```

The marker line already gives an explanation.
The following URL line is 79 columns, but it is not the whole explanation.
Running the current CLI on this message reports `trailer-format` on the URL line and no `body-max-width` there:
the final paragraph is claimed as a malformed ordinary trailer
(`https` with an invalid separator), and 79 is below the default ordinary-trailer width limit of 100.
This illustrates why a URL on a subsequent line must not automatically be treated
as an explanation consisting solely of a URL.

**Bare URL between explanation text and more explanation / a later footer.**
[Angular commit `2a70f4e4c7f20cfeac7af236648f0d17b25e983d`](https://github.com/angular/angular/commit/2a70f4e4c7f20cfeac7af236648f0d17b25e983d)
contains this excerpt:

```text
BREAKING CHANGE:

Transitive typings are no longer included in the distribution.
You may need to install typings in your project using
http://github.com/typings/typings

Users now must rely on getting typings from:
...
Closes #6267
```

The bare URL line is 33 columns, but it is neither the first nor the only explanation text.
More explanation follows it, and `Closes #6267` is a later footer-shaped token.
This is an older-history example, not just a recent commit.

**URL followed by a separate footer token.**
[Angular commit `c8f056beb696d176530ee4e86f64964c3b834c9a`](https://github.com/angular/angular/commit/c8f056beb696d176530ee4e86f64964c3b834c9a)
has a breaking-change explanation line
`Issue mentioned here: https://github.com/angular/angular/issues/13460#issuecomment-636005966` (92 columns), followed by
`Documentation: https://angular.io/guide/testing-components-basics#createcomponent` (81 columns).
The URL-bearing explanation and the subsequent `Documentation:` token are separate from a URL-only explanation.

**Long URL-bearing breaking-change lines are mixed content.**
[Angular commit `fe9b79b615bb72989498c2dc9e84a89e618ebeb4`](https://github.com/angular/angular/commit/fe9b79b615bb72989498c2dc9e84a89e618ebeb4)
has this 86-column explanation line:

```text
For the full list of supported versions, visit: https://angular.dev/reference/versions
```

The current CLI reports `body-max-width` for it.
[Vue commit `79b8a0905bf363bf82edd2096fef10c3db6d9c3c`](https://github.com/vuejs/core/commit/79b8a0905bf363bf82edd2096fef10c3db6d9c3c)
puts a URL at the end of this 309-column marker line:

```text
BREAKING CHANGE: Reactivity Transform was marked deprecated in 3.3 and is now removed in 3.4. This change does not require a major due to the feature being experimental. Users who wish to continue using the feature can do so via the external plugin at https://vue-macros.dev/features/reactivity-transform.html
```

The CLI reports `body-max-width` for that line as well.
Both are real width-exceeding breaking-change examples, but neither is URL-only.
No angle-bracket URL occurred in the 24 URL-bearing marker passages.

## Limitations

- This covers all locally reachable history in the listed clones, not all public Git history or all repositories.
  Refs can change after the recorded scan; no fetch was done, and dangling/unreachable commit objects were not searched.
- Repositories differ in message conventions, and the sample includes bot, merge, and project-specific histories.
  It is not a representative sample of all commit messages.
  The broad `BREAKING` grep also returns ordinary prose mentions;
  marker syntax alone does not establish that a project or the linter treats a line as a footer.
- The HTTP(S) regex does not recognize bare domains or non-HTTP schemes, validate hosts, or establish link availability.
  It can count placeholders and punctuation as part of a URL candidate.
  It sees URLs inside Markdown links but does not parse Markdown delimiters.
  No angle-bracket URL occurred in the marker passages.
- Widths quoted for the examples are exact ASCII display columns.
  The count of 28 URL-bearing lines is a physical-line count; 17 exceed 72 columns,
  but those lines include explanatory text and are not counts of URL-only lint failures.
  The linter's general width calculation is Unicode display width,
  with section ownership and configuration affecting the actual diagnostic.
- This scan did not run the linter on all 2.59 million messages, test target links,
  or determine how every downstream release tool parses them.

The prior [URL-width research](2026-12-25-url-width-exemption-research.md) used a fixed recent non-merge sample of at
most 1,000 commits per repository.
This investigation expands the search to all history reachable from all local refs in the sample clones;
it still cannot support a universal negative claim.
