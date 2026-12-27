# Raw Unicode HTTP(S) IRI examples in commit messages

**Research date:** 2026-12-27

**Question:** Do real commit messages in `../_sample-repos/` contain raw non-ASCII characters inside HTTP(S) IRIs,
rather than only ASCII URIs with percent-encoded octets?
If so, do examples fit the current URL-width-exemption candidate shape, occur outside the header,
and exceed the applicable display-width threshold?

This is evidence for the URI-versus-IRI choice that was still open at the time of research
for issue [#76](https://github.com/sgryjp/commit-msg-lint/issues/76),
not a policy recommendation or an implementation decision.
See [issue #79](https://github.com/sgryjp/commit-msg-lint/issues/79) for the later specification.

## Findings

- I found **no earlier corpus search that both targeted raw non-ASCII HTTP(S) IRI candidates and validated whole
  candidate strings with `fluent-uri` 0.4.1**.
  The 2026-12-25 URL-width note searched HTTP(S)-shaped ASCII-delimited spans
  and explicitly excluded 14 non-ASCII/control-containing lines from its width comparison; it did not validate IRIs.
  The 2026-12-27 `fluent-uri` notes probed parser behavior with hand-picked strings, not commit-history examples.
  The breaking-change history search also used a candidate regex, not an IRI-specific corpus validation.
  See [URL-width sample](2026-12-25-url-width-exemption-research.md),
  [URI-versus-IRI probe](2026-12-27-fluent-uri-uri-vs-iri.md),
  and [breaking-change search](2026-12-27-breaking-change-url-only-footer-search.md).
- In the **fixed 10,617-commit sample** from the URL-width research,
  all 11 recorded full commit IDs still resolve to exactly those IDs,
  and the per-repository `--no-merges -n 1000` counts still total 10,617.
  The raw-non-ASCII candidate scan found one span.
  Its surrounding text shows that it is an ASCII URL followed immediately by Japanese prose, not an intended IRI.
  No confirmed raw IRI was found in this fixed sample.
- A separate, deliberately language-oriented supplement searched all locally reachable non-merge history in
  `mdn-translated-content` and `textlint-ja` (42,799 + 751 commits).
  It found **one manually confirmed raw Unicode HTTP(S) IRI**: a Chinese Wikipedia URL in a Chinese commit message.
  It is embedded in explanatory prose, not a bare URL/IRI line or a trailer-key/value line,
  so it does not fit the current candidate shape.
  The physical line is 75 display columns:
  it is outside the header and exceeds the default 72-column body limit by 3 columns.
  The IRI itself is 53 columns; the line's prose is why this is not a URL-only candidate.
- Across the two passes, the broad extractor yielded seven unique raw-non-ASCII candidate spans.
  `Iri::parse` 0.4.1 plus a case-insensitive HTTP(S) scheme and nonempty-host check accepted all seven spans.
  Manual context review confirmed one actual IRI and six ASCII URLs whose spans had absorbed following Japanese
  or Korean text/punctuation.
  This is a concrete boundary problem:
  syntactically valid IRI paths/fragments can include Unicode prose-like characters,
  so a successful parse does not establish where an author intended the URL to end.
- Percent-encoded ASCII URI candidates were intentionally **not** counted as raw-IRI evidence.
  They are ASCII and common to both URI and IRI modes; no decoding was done to turn them into raw Unicode.

These counts are observations from the specified snapshots and search rules.
They are not random samples and cannot support claims about general prevalence, user behavior, or URL/IRI frequency.

## Scope and references

### Fixed sample: 10,617 non-merge commits

The first pass reproduced the pinned snapshot used by
[the 2026-12-25 URL-width research](2026-12-25-url-width-exemption-research.md).
For each recorded commit ID, I verified that `git rev-parse <id>^{commit}` returned that exact full ID,
then searched `git log --no-merges -n 1000` from that ID.
All clones were non-shallow.
The search used Git's default log order, not first-parent order or a random sample.
`textlint-ja` had 617 reachable non-merge commits at its pinned ref.

| Repository | Exact fixed ref | Commits searched |
| --- | --- | ---: |
| [Angular](https://github.com/angular/angular) | [`63fa515ec74cb3690c2c48587d627c0c3120d0f0`](https://github.com/angular/angular/commit/63fa515ec74cb3690c2c48587d627c0c3120d0f0) | 1,000 |
| [commitlint](https://github.com/conventional-changelog/commitlint) | [`0022ebf9b483ffeaf2aa9e7c2df289523d31e766`](https://github.com/conventional-changelog/commit/0022ebf9b483ffeaf2aa9e7c2df289523d31e766) | 1,000 |
| [CPython](https://github.com/python/cpython) | [`5dbe2ac850b7b180685ed6008d5b9d459fd4934f`](https://github.com/python/cpython/commit/5dbe2ac850b7b180685ed6008d5b9d459fd4934f) | 1,000 |
| [Git](https://github.com/git/git) | [`acba8bf9753134d9bde89f94369f775838a8c5fe`](https://github.com/git/git/commit/acba8bf9753134d9bde89f94369f775838a8c5fe) | 1,000 |
| [Linux](https://github.com/torvalds/linux) | [`9437ee8b6cf607e883b36e44bd755968daaebd48`](https://github.com/torvalds/linux/commit/9437ee8b6cf607e883b36e44bd755968daaebd48) | 1,000 |
| [MDN translated content](https://github.com/mdn/translated-content) | [`27ad40bf29d2a34f92fb128ef38293da0f97b562`](https://github.com/mdn/translated-content/commit/27ad40bf29d2a34f92fb128ef38293da0f97b562) | 1,000 |
| [Node.js](https://github.com/nodejs/node) | [`2cf1e92e293ae796f8a304767690fbacbb8f2d54`](https://github.com/nodejs/node/commit/2cf1e92e293ae796f8a304767690fbacbb8f2d54) | 1,000 |
| [Rust](https://github.com/rust-lang/rust) | [`063219d04d8b3428506da3d8585c0221c07ca15b`](https://github.com/rust-lang/rust/commit/063219d04d8b3428506da3d8585c0221c07ca15b) | 1,000 |
| [textlint-ja](https://github.com/textlint-ja/textlint-rule-preset-ja-technical-writing) | [`3a9833da89624f90e37f39ac1bf0fea9d0072ecc`](https://github.com/textlint-ja/textlint-rule-preset-ja-technical-writing/commit/3a9833da89624f90e37f39ac1bf0fea9d0072ecc) | 617 |
| [VS Code](https://github.com/microsoft/vscode) | [`594f051466eaa2b3cae09897aae5d07a8f4b7450`](https://github.com/microsoft/vscode/commit/594f051466eaa2b3cae09897aae5d07a8f4b7450) | 1,000 |
| [Vue](https://github.com/vuejs/core) | [`5cef53d1a8de26cde91e4d2ee0ac26104875679e`](https://github.com/vuejs/core/commit/5cef53d1a8de26cde91e4d2ee0ac26104875679e) | 1,000 |
| **Total** | | **10,617** |

### Supplemental history: two localization-heavy repositories

The supplemental scope was chosen in advance to increase exposure to non-English commit prose,
rather than to estimate an overall rate.
It searched all non-merge commits reachable from all refs present locally at research time, without fetching.
`git log --all` visits each commit once per repository even when multiple refs reach it.
These counts are separate from the pinned sample;
no cross-repository commit-hash or repeated-message-text deduplication was performed.

| Repository | Local refs | Reachable non-merge commits | SHA-256 of sorted `refname objectname` lines |
| --- | ---: | ---: | --- |
| [MDN translated content](https://github.com/mdn/translated-content) | 20 | 42,799 | `fe7b54ed03ae89e2bc8fabdbc11a639737c6fe1480de46062324faf818b52a94` |
| [textlint-ja](https://github.com/textlint-ja/textlint-rule-preset-ja-technical-writing) | 54 | 751 | `3ca5db83ebbc6d6d42f0873f5ceb451ed844dc1208a5c6475b9bdd2f2126b06e` |

Both supplemental clones were non-shallow.
The fingerprints cover the current `git for-each-ref --format='%(refname) %(objectname)'` output sorted with the C
locale, joined with LF and a final LF.
Recompute them with
`git -C ../_sample-repos/<repo> for-each-ref --format='%(refname) %(objectname)' | LC_ALL=C sort | shasum -a 256`.
They let a rerun detect a changed local-ref snapshot;
they do not preserve the objects or include unreachable/unfetched commits.

## Search and validation rules

The lexical discovery pass used the case-insensitive Python expression:

```python
r'https?://[^\s<>"\']+'
```

A match was retained only if it contained at least one literal character with code point greater than U+007F.
This is a **candidate extractor**, not an IRI tokenizer: it stops at whitespace, angle brackets, straight quotes,
or line end, but can capture closing punctuation and adjacent prose.
It does not detect non-HTTP(S) schemes or infer boundaries through Markdown.

Each extracted string was passed whole to `fluent_uri::Iri::parse` from the published `fluent-uri = "=0.4.1"` crate.
A parser-valid HTTP(S) candidate additionally had to have a scheme equal to `http` or `https` ignoring ASCII case,
an authority, and a nonempty `authority.host()`.
These checks validate the supplied whole string's IRI syntax and the requested scheme/host minimum;
they do not establish that the entire matched span was intended as one link, that a host resolves,
or that the URL is usable.
API references: [`Iri::parse`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/struct.Iri.html#method.parse),
[`Iri`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/struct.Iri.html),
and [`Authority::host`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/component/struct.Authority.html#method.host).
RFC 3987's component-dependent Unicode rules are in [§2.2](https://www.rfc-editor.org/rfc/rfc3987#section-2.2).

Candidate boundaries and message context were then checked manually.
For the policy comparison, “candidate shape” means the proposal discussed at the time of this research:
a bare URL/IRI line, or a trailer-token-shaped key
(including a key wrapped in square brackets),
colon, ASCII space(s), then only the URL/IRI; one matching outer `<...>` wrapper may surround the URL/IRI.
It does not depend on actual trailer-block recognition.
A mixed-prose line and the first/header line are not candidates for that proposed width exception.
This is a comparison against that historical proposal, not a claim that the complete policy was finalized.
See [issue #79](https://github.com/sgryjp/commit-msg-lint/issues/79) for the later public specification.

For display width, the exact physical line was measured with `unicode-width = "=0.2.2"` via `UnicodeWidthStr::width`,
matching the version documented by this project's width research.
Current rules use display columns: [body lines error above 72](../references/lint-rules.md#body-max-width)
and [ordinary recognized trailers warn above 100](../references/lint-rules.md#trailer-max-width).
Those thresholds are strictly exceeded, not met, and section ownership determines which applies.
The example below is a body line, not a trailer.

## Verified examples and boundary cases

All seven unique candidate spans are in physical lines after the header.
Each whole match passed the IRI and HTTP(S)/host checks, but only one is a true raw IRI on manual boundary review.
Every line is mixed prose or Markdown rather than the proposed bare-IRI/trailer-value shape;
measured line widths are for the full physical line, not just the extracted URL span.

| Commit | Line | Boundary review | Current width-exception shape? | Full line width | Body `>72`? |
| --- | ---: | --- | --- | ---: | --- |
| [MDN `e5372438`](https://github.com/mdn/translated-content/commit/e537243839359ee44ecdee0a70f89ae315d4639d) | 3 | Genuine raw IRI, preceded by Chinese prose | No — mixed prose | 75 | Yes, by 3 |
| [textlint-ja `707bcdf7`](https://github.com/textlint-ja/textlint-rule-preset-ja-technical-writing/commit/707bcdf71215ac87f96d32fb3fcc681954d88f98) | 28 | ASCII Markdown URLs; second match absorbs Japanese text | No — Markdown and prose | 252 | Yes |
| [MDN `29914777`](https://github.com/mdn/translated-content/commit/29914777006d8272cddf8501dba8ac52862d027d) | 5 | ASCII URL followed by Japanese quotation/prose | No — mixed prose | 161 | Yes |
| [MDN `17b7d394`](https://github.com/mdn/translated-content/commit/17b7d39485696b40e2f6f2e671fe36f9e8de7d4c) | 10 | ASCII Markdown URL followed by Korean text | No — Markdown and prose | 138 | Yes |
| [MDN `083ffebc`](https://github.com/mdn/translated-content/commit/083ffebc5201be0dd5138d834a6126517c62fca1) | 11 | ASCII Markdown URL followed by Korean text | No — Markdown and prose | 166 | Yes |
| [MDN `c53e6fcf`](https://github.com/mdn/translated-content/commit/c53e6fcfc6d592e2a0f488791df8b91d3e73fc70) | 3 | ASCII URL followed by Japanese quote/prose | No — mixed prose | 152 | Yes |
| [MDN `954f8a07`](https://github.com/mdn/translated-content/commit/954f8a072ca4c4ad9909188995954895e56c8216) | 3 | Percent-encoded ASCII URL followed by Japanese text | No — mixed prose | 199 | Yes |

The last row is not raw-IRI evidence:
its regex span contains Unicode only because Japanese prose follows the ASCII percent-encoded URL without a delimiter.
All widths use `unicode-width` 0.2.2.
Because these are body lines, the relevant built-in limit is 72 columns; the 100-column trailer limit does not apply.

### One true raw IRI, but mixed prose

[MDN translated-content commit `e537243839359ee44ecdee0a70f89ae315d4639d`](https://github.com/mdn/translated-content/commit/e537243839359ee44ecdee0a70f89ae315d4639d)
has this complete message:

```text
修正指向维基百科的链接

正确的链接地址应为：<https://zh.wikipedia.org/wiki/蒙提·派森之布莱恩的一生>
```

The IRI is exactly the text inside the single angle-bracket pair:

```text
https://zh.wikipedia.org/wiki/蒙提·派森之布莱恩的一生
```

`Iri::parse` accepts it; the scheme is `https`, the parsed host is nonempty (`zh.wikipedia.org`),
and `Uri::parse` rejects this raw-Unicode spelling.
Its IRI candidate is 53 display columns.
The complete line is 75 columns with `unicode-width` 0.2.2.
It is physical line 3, after the header and blank separator, and exceeds the default body threshold of 72 by 3 columns.
It is not a URL-only line or trailer-key/value line: `正确的链接地址应为：` is explanatory prose before the wrapper.
Under the current candidate-shape proposal, it therefore would **not** receive the width exception,
even though it is a genuine IRI and the body line is over threshold.

This is the strongest concrete evidence found for the URI/IRI difference in the selected scope.
It does not show how frequently such messages occur.

### Parser-valid strings that are not intended URL boundaries

The fixed sample's sole raw-non-ASCII match is in
[textlint-ja commit `707bcdf71215ac87f96d32fb3fcc681954d88f98`](https://github.com/textlint-ja/textlint-rule-preset-ja-technical-writing/commit/707bcdf71215ac87f96d32fb3fcc681954d88f98),
line 28:

```text
- ["[サ変名詞]を行う"](https://github.com/textlint-ja/textlint-rule-ja-no-redundant-expression#dict5) と ["[サ変名詞]を実行"](https://github.com/textlint-ja/textlint-rule-ja-no-redundant-expression#dict6)を冗長な表現として認識する辞書が追加されました。
```

There are two ASCII Markdown destinations.
After the second destination's `#dict6`,
the regex match continues through `)を冗長な表現として認識する辞書が追加されました。` because there is no whitespace
or excluded delimiter.
`Iri::parse` accepts that whole span: after `#`,
the IRI fragment grammar permits characters that make this prose-like suffix parse.
This 252-column mixed-prose body line is not evidence of a raw IRI and is not an exception-shaped line.

The all-history MDN supplement exposed the same class of ambiguity in Japanese and Korean commit text.
For example:

- [MDN commit `c53e6fcfc6d592e2a0f488791df8b91d3e73fc70`](https://github.com/mdn/translated-content/commit/c53e6fcfc6d592e2a0f488791df8b91d3e73fc70)
  includes `「https://developer.mozilla.org/ja/docs/Web/CSS/initial」には「要素に...`; the Japanese closing quote and
  following text are swallowed into the candidate span.
- [MDN commit `17b7d39485696b40e2f6f2e671fe36f9e8de7d4c`](https://github.com/mdn/translated-content/commit/17b7d39485696b40e2f6f2e671fe36f9e8de7d4c)
  has a Markdown URL followed immediately by Korean `를` after `)`.
- [MDN commit `083ffebc5201be0dd5138d834a6126517c62fca1`](https://github.com/mdn/translated-content/commit/083ffebc5201be0dd5138d834a6126517c62fca1)
  has a Markdown URL followed by Korean `에` after `)`.

In the MDN supplemental results, there were six candidate spans:
the genuine Chinese Wikipedia IRI above and five ASCII URLs extended by adjacent Unicode text or punctuation.
The textlint-ja span is the sixth false-boundary case in the combined unique set;
it is also present in the fixed sample.
Every whole candidate span passed the parser and scheme/host check,
but only the bracket-delimited Wikipedia URL was manually confirmed as a genuine raw IRI.
A parser does not decide whether a closing parenthesis or quote is prose punctuation,
or whether Unicode following a fragment belongs to a URL or a sentence.
This matches the boundary uncertainty documented in the
[IRI width-exemption research](2026-12-27-http-iri-width-exemptions.md#partial-parsing-and-error-offsets).

### Percent encoding is not raw IRI evidence

A candidate such as `https://ja.wikipedia.org/wiki/%E9%A0%86%E5%BA%8F%E9%9B%86%E5%90%88` contains only ASCII,
even though its percent escapes encode non-ASCII bytes.
It was not selected by the raw-Unicode filter.
`Uri::parse` and `Iri::parse` both accept many such ASCII URI spellings; they are common syntax,
not the difference being measured here.
The existing [fluent-uri probe](2026-12-27-fluent-uri-uri-vs-iri.md#local-probe-results) records representative
raw-Unicode versus percent-encoded behavior.
No URL was percent-decoded during this search.

## Reproduction

Run from the project checkout with Python 3 and Git.
This reproduces the lexical candidate enumeration; it prints exact repository, commit, physical line number,
raw match and line for any candidate containing literal non-ASCII.
The fixed ref map is the exact snapshot above.
The optional `all_history` map repeats the supplemental search over current local refs;
record the ref fingerprints first if snapshot reproducibility matters.

```sh
python3 - <<'PY'
import json, re, subprocess
from pathlib import Path

root = Path('../_sample-repos')
fixed = {
    'angular': '63fa515ec74cb3690c2c48587d627c0c3120d0f0',
    'commitlint': '0022ebf9b483ffeaf2aa9e7c2df289523d31e766',
    'cpython': '5dbe2ac850b7b180685ed6008d5b9d459fd4934f',
    'git': 'acba8bf9753134d9bde89f94369f775838a8c5fe',
    'linux': '9437ee8b6cf607e883b36e44bd755968daaebd48',
    'mdn-translated-content': '27ad40bf29d2a34f92fb128ef38293da0f97b562',
    'node': '2cf1e92e293ae796f8a304767690fbacbb8f2d54',
    'rust': '063219d04d8b3428506da3d8585c0221c07ca15b',
    'textlint-ja': '3a9833da89624f90e37f39ac1bf0fea9d0072ecc',
    'vscode': '594f051466eaa2b3cae09897aae5d07a8f4b7450',
    'vue': '5cef53d1a8de26cde91e4d2ee0ac26104875679e',
}
pattern = re.compile(r'''https?://[^\s<>"']+''', re.I)

def search(name, revision, all_history=False):
    repo = root / name
    if all_history:
        args = ['log', '--all', '--no-merges', '-z', '--format=%H%x00%cI%x00%B']
    else:
        args = ['log', '--no-merges', '-n', '1000', '-z',
                '--format=%H%x00%cI%x00%B', revision]
    raw = subprocess.check_output(['git', '-C', str(repo), *args]).split(b'\0')
    assert raw[-1] == b'' and (len(raw) - 1) % 3 == 0
    print(json.dumps({'repo': name, 'commits': (len(raw) - 1) // 3,
                      'revision': revision}, ensure_ascii=False))
    for i in range(0, len(raw) - 1, 3):
        sha, date, message = raw[i:i+3]
        lines = message.decode('utf-8', errors='replace').replace('\r\n', '\n').split('\n')
        for line_no, line in enumerate(lines, 1):
            for match in pattern.finditer(line):
                candidate = match.group()
                if any(ord(ch) > 0x7f for ch in candidate):
                    print(json.dumps({'repo': name, 'sha': sha.decode(),
                                      'date': date.decode(), 'line_no': line_no,
                                      'candidate': candidate, 'line': line},
                                     ensure_ascii=False))

for name, ref in fixed.items():
    resolved = subprocess.check_output(['git', '-C', str(root/name), 'rev-parse', ref+'^{commit}']).decode().strip()
    assert resolved == ref
    search(name, ref)

# Separate supplemental pass; these scan counts are all locally reachable
# non-merge commits, not the fixed recent sample above.
for name in ('mdn-translated-content', 'textlint-ja'):
    search(name, '--all', all_history=True)
PY
```

For parser verification, create a temporary Cargo project with `fluent-uri = "=0.4.1"`
and test each extracted candidate **as a whole**.
Require `Iri::parse(candidate).is_ok()`, `scheme().as_str().eq_ignore_ascii_case("http") || ...("https")`,
and `authority().is_some_and(|a| !a.host().is_empty())`.
For width reproduction, use `unicode-width = "=0.2.2"` and `UnicodeWidthStr::width` on the complete physical line.
The local probes and scripts used for this note were kept under `/tmp`; no sample repository was modified.

## Limitations

- The fixed sample is a pinned, non-random 2026-12-25 snapshot of up to 1,000 commits per repository,
  not a representative sample.
  The supplement is another purposeful selection:
  all currently locally reachable non-merge history from only two localization-heavy repositories.
  It does not search full history in the other nine repositories, unreachable objects, refs absent from these clones,
  or unfetched upstream history.
- Git history is not a sample of current users or newly authored messages.
  Bot activity, project conventions, repeated text and repository selection affect what appears.
  No result here supports general prevalence or frequency claims.
- The regex is deliberately bounded and incomplete.
  It can absorb adjacent punctuation or Unicode prose, as demonstrated,
  and it can miss candidates separated by characters it treats as delimiters or written with non-HTTP schemes.
  Manual review reduced but cannot eliminate author-intent ambiguity.
- `Iri::parse` validates the supplied whole string; it does not infer a longest intended prefix.
  A valid parse plus nonempty HTTP(S) host is not network, DNS, IDNA,
  resource-existence or application-usability validation.
  No link was fetched.
- The scan reports candidate occurrences/lines and concrete examples, not unique message text after deduplication.
  A line can contain multiple URLs; the regex checks matches individually,
  and a line with two URLs is not automatically a single candidate.
  The textlint-ja example demonstrates this: the first Markdown destination is ASCII,
  while the second match absorbs Japanese text.
  No Markdown grammar was parsed.
- Width figures are `unicode-width` 0.2.2 display columns, not terminal/font rendering guarantees.
  The 72-column result is relevant because the confirmed line is ordinary body text;
  other sections use different thresholds and ownership rules.
  The search did not run the project linter over all messages.
