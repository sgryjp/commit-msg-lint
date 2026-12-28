# URL width exemption: commit history evidence

**Research date:** 2026-12-25

**Question:** [issue #76](https://github.com/sgryjp/commit-msg-lint/issues/76), an evaluation request,
not an approved policy.

## Findings

In a fixed, non-random sample of 10,617 non-merge commits from 11 repositories, 2,018 commits contain at least one
HTTP(S)-matching line.
Those commits contain 3,391 such physical lines and 3,406 matches.
These are three different denominators.
Node alone contributes 1,883 lines, including its customary PR references;
repeated bot-generated content also affects the totals.
The results are observations of these snapshots, not a rate for all commits or a measurement of linter failures.

URLs occur in prose, Markdown links, trailer-shaped references, a header, and after a breaking-change marker.
Some long lines contain little besides a URL; others contain long prose even after URL-shaped spans are removed.
A whole-line exception would address the former but conceal the latter.
The evidence supports considering a narrowly defined URL-caused-overflow policy,
rather than establishing that any particular default is necessary.
Exact URL boundaries, affected rules, and configuration remain design choices.

## Scope and counting

Each snapshot below was the local `HEAD` on the research date.
Every clone reported `git rev-parse --is-shallow-repository` as `false`.
The sample is `git log --no-merges -n 1000` from that fixed commit, in Git's default order,
not random and not first-parent-only. textlint-ja has only 617 reachable non-merge commits.
The date range is the minimum and maximum **committer local calendar date** (`%cI`),
not an author date or a uniform time window.
The linked hashes fix the starting commits; the full hashes are also in the reproduction script.

| Repository and fixed snapshot | Committer dates | Commits | URL-bearing commits | URL-bearing lines | Matches |
| --- | --- | ---: | ---: | ---: | ---: |
| [Angular](https://github.com/angular/angular/commit/63fa515ec74cb3690c2c48587d627c0c3120d0f0) | 2026-09-21–2026-11-25 | 1,000 | 14 | 15 | 15 |
| [commitlint](https://github.com/conventional-changelog/commitlint/commit/0022ebf9b483ffeaf2aa9e7c2df289523d31e766) | 2024-03-22–2026-11-26 | 1,000 | 40 | 122 | 122 |
| [CPython](https://github.com/python/cpython/commit/5dbe2ac850b7b180685ed6008d5b9d459fd4934f) | 2026-10-09–2026-11-27 | 1,000 | 23 | 37 | 40 |
| [Git](https://github.com/git/git/commit/acba8bf9753134d9bde89f94369f775838a8c5fe) | 2026-07-16–2026-11-25 | 1,000 | 54 | 90 | 90 |
| [Linux](https://github.com/torvalds/linux/commit/9437ee8b6cf607e883b36e44bd755968daaebd48) | 2026-11-12–2026-11-26 | 1,000 | 773 | 974 | 974 |
| [MDN translated content](https://github.com/mdn/translated-content/commit/27ad40bf29d2a34f92fb128ef38293da0f97b562) | 2026-10-13–2026-11-26 | 1,000 | 9 | 39 | 43 |
| [Node.js](https://github.com/nodejs/node/commit/2cf1e92e293ae796f8a304767690fbacbb8f2d54) | 2026-10-09–2026-12-07 | 1,000 | 1,000 | 1,883 | 1,890 |
| [Rust](https://github.com/rust-lang/rust/commit/063219d04d8b3428506da3d8585c0221c07ca15b) | 2026-11-09–2026-11-26 | 1,000 | 17 | 26 | 26 |
| [textlint-ja](https://github.com/textlint-ja/textlint-rule-preset-ja-technical-writing/commit/3a9833da89624f90e37f39ac1bf0fea9d0072ecc) | 2016-07-10–2026-11-23 | 617 | 53 | 165 | 166 |
| [VS Code](https://github.com/microsoft/vscode/commit/594f051466eaa2b3cae09897aae5d07a8f4b7450) | 2026-11-24–2026-12-07 | 1,000 | 25 | 26 | 26 |
| [Vue](https://github.com/vuejs/core/commit/5cef53d1a8de26cde91e4d2ee0ac26104875679e) | 2024-09-16–2026-12-06 | 1,000 | 10 | 14 | 14 |
| **Total** | | **10,617** | **2,018** | **3,391** | **3,406** |

A match is the case-insensitive Python regex `https?://[^\s<>"']+`; it is a **candidate**, not URL validation.
It permits placeholders and absorbs terminal punctuation such as `).`.
A physical line is split on LF after CRLF normalization.
A commit counts once if any line matches; a line counts once regardless of matches.
Among the lines, 10 have multiple matches and 6 have at least one match immediately enclosed by `<` and `>`.
These categories can overlap.
The separate, broader scheme scan in the script found 3,403 `https`, 3 `http`, 3 `file`, 3 `files`, 1 `git`,
and 1 `vscode-remote` candidate occurrence.
These counts are regex matches, not validated links;
notably the `https://...` placeholder and `files://` prose are counted.
The `http` example in a shell command is not necessarily a literal usable URL.

The 3,391 HTTP(S)-bearing lines split by **syntax only** into 1 first-line header,
0 lines starting with an exact uppercase `BREAKING CHANGE:` / `BREAKING-CHANGE:` marker,
2,573 non-header `Token: `-shaped lines, and 817 other lines.
The token regex in the script also accepts ASCII alphanumeric and hyphen keys, optional space before the colon,
and tab or end-of-line after it.
It is deliberately not a parser: a token-shaped line is not necessarily a recognized trailer,
and an explanation line after a breaking-change marker is in `other`.
It can include `Error:` prose.
See [message-format recognition rules](../references/message-format.md#footer-and-trailer-detection).

### Width observations

Of the 3,391 lines, 3,377 consist entirely of printable ASCII after CRLF normalization,
so their character counts equal display columns.
The remaining 14, containing non-ASCII or controls, are excluded from this width comparison.
Among the 3,377 printable-ASCII lines:

| Comparison, using the candidate regex | >72 columns | >100 columns |
| --- | ---: | ---: |
| Whole line | 1,296 | 268 |
| Still over limit after deleting all matched spans | 75 | 13 |
| Whole-line over limit and token-shaped | 808 | 86 |
| Whole-line over limit and other non-header syntax | 488 | 182 |

The latter two rows are syntactic subsets of the first, **not** body and trailer diagnostic counts.
The removal experiment retains surrounding whitespace and punctuation outside matches
and removes punctuation captured by the regex;
it does not prove the remaining text is wrappable or define an implementation.
For example, the Angular line below still has 229 columns after this particular deletion.
It demonstrates why a whole-line exception can hide substantial prose.

The linter actually uses `unicode-width` 0.2.2 / Unicode 17 string display width,
with configurable East Asian ambiguous width, not Python character counts.
Width is physical-line based, limits are strictly exceeded, and rendered terminal widths can vary.
The 72 and 100 comparisons above apply to all sampled lines for comparison,
not the appropriate threshold for each actual section.
Current defaults are body error above 72 columns, ordinary recognized trailer warning above 100,
and header warning above 50 / error above 72.
Breaking-change explanations use body width; recognized cherry-pick lines have a separate exception.
Custom thresholds and `--strict` change outcomes.
[Width and rules reference](../references/lint-rules.md#width-thresholds);
[message format](../references/message-format.md#display-width-and-diagnostics).

## Concrete examples

Examples below are exact physical lines unless explicitly shortened, with ASCII display widths.
Except for the identified Linux example, all commits are in the fixed sample.
Links are to the owning repositories' commits, not just the URLs in their messages.

- **Prose plus URL:**
  [CPython `60eca2df`](https://github.com/python/cpython/commit/60eca2df18fcd47d71ab136e460efabbc2f4a044), cited by #76:

  ```text
  Multiple compiler and architecture codegen sample: https://godbolt.org/z/8bM83vx3a
  ```

  This is 82 columns; its remaining text is 51 columns after candidate removal.
  In this message the line is body text, so it exceeds the default 72-column body limit.
- **Bare trailer value:**
  [Node.js `4acb828a`](https://github.com/nodejs/node/commit/4acb828ab754769be13ee3be5722006e32c6197f), also cited
  by #76:

  ```text
  Refs: https://github.com/nodejs/node/blob/HEAD/doc/contributing/erm-guidelines.md#debuggability-of-disposer-methods
  ```

  This is 115 columns, with 6 remaining after candidate removal.
  Its `Refs` appears in the final trailer block and is recognized by the default linter heuristic;
  it exceeds the default 100-column trailer warning limit.
  The URL's `#` is part of its fragment.
- **Angle-bracket trailer value:**
  [Linux `8d63c83d`](https://github.com/torvalds/linux/commit/8d63c83d8eb922f6c316320f50c82fa88d099bea), the issue's
  example, is **outside** the 1,000-commit Linux sample:

  ```text
  Closes: <https://lore.kernel.org/linux-usb/5b337389-73b9-4ee4-a83e-7e82bf5af87a@kzalloc.com/>
  ```

  The line is 93 columns, so this particular example does not exceed the default trailer limit.
  Literal brackets need boundary treatment; `Closes` is part of the final all-trailer-shaped block here.
  Within the sample,
  [Rust `8fe7a6fc`](https://github.com/rust-lang/rust/commit/8fe7a6fcb46ff3c3250d19c7fc18a4f13dba3520) also has an
  angle-bracket URL embedded in prose.
- **Multiple URLs and Markdown punctuation:**
  [CPython `88fd5fec`](https://github.com/python/cpython/commit/88fd5fec1c7a315c4c4d120de687e4252199c7c3) has this
  181-column line, with two Markdown links:

  ```text
  Bumps the actions group with 2 updates: [astral-sh/setup-uv](https://github.com/astral-sh/setup-uv) and [github/codeql-action/upload-sarif](https://github.com/github/codeql-action).
  ```

  The counting regex absorbs the closing `)` and final `.`.
  Removing both matches therefore is not equivalent to parsing the two link destinations.
  [Angular `cfad3f58`](https://github.com/angular/angular/commit/cfad3f58543861a25a2f1d5bbe34f8bd13cb9cff) has a
  276-column prose line ending in `(https://github.com/angular/angular/pull/70860).`; the regex leaves 229 columns.
  A full-line exemption would suppress that long prose as well.
- **Schemes:** [CPython `663e99df`](https://github.com/python/cpython/commit/663e99df653843820ea05050a908fbbb0fe76c04)
  says `For a URL such as http://example.com, the request selector is empty.` The sample also contains a `git://`
  reference inside a Linux `Fixes:` value
  ([`7a9e767b`](https://github.com/torvalds/linux/commit/7a9e767b1db628dd667bb96003c264e068ea669b)) and discussion of
  `files://` ([Git `ac8b84a5`](https://github.com/git/git/commit/ac8b84a55bd48be2e07b166b0ef518b1375720b9)).
  Accepting every scheme-like string would include configuration syntax and examples, not only external links.
- **Header:** [VS Code `7a97a79f`](https://github.com/microsoft/vscode/commit/7a97a79f313273ce10bf83a75da280bdc0bb2828)
  has `CCR for https://github.com/microsoft/vscode/pull/351603 (#351760)` as its 65-column first line.
  This is the sample's only HTTP(S)-bearing header.
  It exceeds the linter's default header warning threshold, though the header is not a Conventional Commit.
- **After a breaking-change marker:**
  [textlint-ja `60877020`](https://github.com/textlint-ja/textlint-rule-preset-ja-technical-writing/commit/608770201f9ab25a8f6baaf1bdfe1736a7eadd7c)
  puts a standalone 79-column URL after a blank line following `BREAKING CHANGE:`.
  It looks like part of the explanation,
  but running the current linter on this message reports `trailer-format` on the URL line:
  the final all-trailer-shaped paragraph is claimed as an ordinary trailer with key `https`, ending the explanation.
  Thus the line uses trailer width, not body width.
  There were no candidate URLs on the breaking marker line itself in this sample;
  the syntax-only counts do not detect explanation ownership.

## Design implications and trade-offs

- **No exception** keeps the simplest, consistent width policy,
  but the CPython and Node examples show
  that preserving a usable reference can conflict with existing default diagnostics.
  Disabling a whole width rule or changing its thresholds is already configurable but affects lines unrelated to URLs.
- **Whole-line exemption** is simple and has precedent: commitlint's
  [pinned implementation](https://github.com/conventional-changelog/commitlint/blob/c0bce295b8c1fbc4f692ec05fb760c8b157fb708/%40commitlint/ensure/src/max-line-length.ts)
  exempts URL-containing lines from its line-length check.
  It also permits the Angular 276-column line and many other long mixed lines. commitlint's measure
  and URL matcher are not this note's regex or necessarily this linter's display-width semantics.
- **URL-caused overflow only** can preserve checking of remaining prose and cover multiple URLs,
  but requires a specified parser/boundary rule, treatment of delimiters and punctuation,
  and a choice between measuring remaining text or another overflow criterion.
  Those choices can yield different results.
  The deletion counts are a sensitivity check, not a proposed definitive algorithm.
  Measure all remaining text in display columns, including non-ASCII,
  rather than silently switching to byte or scalar counts.
- **Narrow forms or sections** reduce accidental exemptions,
  but URL-only or recognized-trailer-only policies miss the CPython prose example
  and may miss trailer-shaped lines classified as body.
  A body policy should explicitly consider breaking-change explanations;
  a header policy has different severity and evidence is limited to one sample header.
  Schemes beyond HTTP(S), bracket and Markdown handling, placeholders,
  and multiple matches need explicit decisions and tests, not assumptions from a regex.
- **Default, configuration, and severity** remain open.
  A default exemption lowers both errors and warnings;
  custom thresholds would need the same clearly documented semantics, while `--strict` makes surviving warnings fail.
  The [design principles](../design-principles.md) distinguish recommended from required limits
  and require display-column measurement.
  One alternative is to retain diagnostics but change a recommended width's severity;
  this differs from a URL exemption and may affect all lines.
  Preserve independent `line-trailing-whitespace`, `control-character`,
  and trailer-format diagnostics regardless of a width exception.
  Do not automatically reflow a reference.

## Reproduction

Run the following from this repository's root with Python 3.9+ and Git;
it reads the sibling clones without changing them.
It uses the full fixed object IDs, so moving `HEAD` does not alter the sample as long as the objects
and ancestry remain available.
Git display-formats messages as UTF-8 where possible; decoding errors are replaced.
JSON keys omitted for zero counters should be read as zero.
The output contains per-repository counts and dates, then totals.
Examples can be inspected with `git -C ../_sample-repos/<repo> show -s --format=%B <full-commit-id>`.

```sh
python3 - <<'PY'
import collections, json, re, subprocess
from pathlib import Path
repos = {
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
url = re.compile(r'https?://[^\s<>"\']+', re.I)
scheme = re.compile(r'\b[a-z][a-z0-9+.-]*://[^\s<>"\']+', re.I)
token = re.compile(r'^[A-Za-z0-9]+(?:-[A-Za-z0-9]+)*[ \t]*:(?:[ \t]|$)')
breaking = re.compile(r'^BREAKING(?: |-)CHANGE[ \t]*:')
total = collections.Counter()
for name, head in repos.items():
    d = Path('../_sample-repos') / name
    def git(*args):
        return subprocess.check_output(['git','-C',str(d),*args])
    shallow = git('rev-parse','--is-shallow-repository').decode().strip()
    raw = git('log','--no-merges','-n','1000','-z',
              '--format=%H%x00%cI%x00%B',head).split(b'\0')
    assert raw[-1] == b'' and (len(raw)-1) % 3 == 0
    local = collections.Counter()
    dates = []
    for i in range(0, len(raw)-1, 3):
        sha, date, data = raw[i:i+3]
        dates.append(date.decode('ascii')[:10])
        local['commits'] += 1
        lines = data.decode('utf-8',errors='replace').replace('\r\n','\n').split('\n')
        hit = False
        for n, line in enumerate(lines):
            matches = list(url.finditer(line))
            for m in scheme.finditer(line):
                total['scheme:'+m.group().split(':',1)[0].lower()] += 1
            if not matches:
                continue
            hit = True
            local['lines'] += 1
            local['occurrences'] += len(matches)
            if n == 0: kind = 'header'
            elif breaking.match(line): kind = 'breaking'
            elif token.match(line): kind = 'token'
            else: kind = 'other'
            local[kind] += 1
            if len(matches) > 1: local['multiple'] += 1
            if any(m.start()>0 and line[m.start()-1]=='<' and
                   m.end()<len(line) and line[m.end()]=='>' for m in matches):
                local['angle'] += 1
            if all(32 <= ord(c) <= 126 for c in line):
                local['ascii'] += 1
                rest = url.sub('',line)
                for limit in [72,100]:
                    if len(line)>limit:
                        local['ascii_over'+str(limit)] += 1
                        local[kind+'_over'+str(limit)] += 1
                        if len(rest)>limit:
                            local['ascii_remaining_over'+str(limit)] += 1
            else:
                local['nonascii'] += 1
        if hit: local['url_commits'] += 1
    total.update(local)
    print(json.dumps(dict(repo=name,head=head,shallow=shallow,
                          date_min=min(dates),date_max=max(dates),**local)))
print('TOTAL',json.dumps(total))
PY
```

## Limitations

The sample excludes merges, overrepresents projects with dense recent commits relative to elapsed time,
and mixes projects with different conventions and bot activity.
It is not a representative sample of users, histories, policy adoption, or linter outcomes.
No deduplication of repeated message text was performed.
HEAD ancestry, Git's ordering and display recoding, local Git configuration or missing objects can affect reproduction;
snapshots are not a guarantee that future clones retain identical history.
Existing history need not have passed the current linter,
and this scan did not run the linter over every message or check target link availability.

The URL and syntax patterns are intentionally incomplete: they miss bare domains,
email and non-HTTP schemes in the main counts, do not validate hosts, and can count examples, invalid URLs,
placeholders, or trailing punctuation.
Multiline links, linter footer ownership, ignored messages, and independent diagnostics are not modeled.
The ASCII-only width subset is exact for printable ASCII but cannot establish the distribution of Unicode display widths
or actual terminal rendering.
The issue's Linux example is additional evidence, not part of the sample totals.
Earlier research on width and trailers used a different candidate-selection method:
[trailer width sampling](../research/2026-12-22-trailer-width-sampling.md).
