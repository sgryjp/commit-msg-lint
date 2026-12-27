# Wikipedia `/wiki/` URL references in MDN translated-content commit messages

**Research date:** 2026-12-27

**Question:** How many commit messages in the local `mdn-translated-content` history contain an HTTPS URL whose host is
a subdomain of `wikipedia.org` and whose path begins with `/wiki/`?
How do the results compare between the fixed recent 1,000-commit sample
and the supplemental all-history population from the earlier raw-IRI research?

This is a bounded search of one local repository snapshot, not a random sample or a general frequency estimate.
No referenced webpage was fetched.

## Findings

- In the fixed recent sample, **0 of 1,000 non-merge commits** matched (**0%**).
- In the supplemental local-ref history, **3 of 42,799 non-merge commits** matched
  (**0.0070095%**, approximately 0.0070%).
  These are three distinct commit IDs and three distinct destination URLs.
  Each matching commit has one matching destination.
- Manual boundary review classifies the three destinations as **one raw-Unicode IRI**
  and **two ASCII percent-encoded URLs**.
  There were **no ordinary ASCII destinations without a percent escape**.
  The encoded paths represent Japanese text; no percent decoding was used by the search to discover matches.
- All three matching lines are after the header, exceed 72 display columns,
  and fail the current discussed URL-only/trailer-value width-exception shape because each line also contains prose
  or Markdown.
  Two lines exceed 100 columns; one does not.
  These are physical-line comparisons, not claims about trailer width diagnostics.
  No matching example demonstrates a URL-only line qualifying for the proposed exception.
- The fixed recent 1,000 commits are a subset of the 42,799-commit all-history population:
  the fixed ref still resolves to the same ID and is the local `HEAD`.
  The two denominators are therefore **not additive or independent**;
  all three matches are outside the fixed recent 1,000.

These are exact counts under the lexical rules below for the local snapshot.
They do not estimate frequency in other repositories, current author behavior,
or upstream history absent from this clone.

## Repository and reference snapshot

Source repository: [`mdn/translated-content`](https://github.com/mdn/translated-content),
searched locally at `../_sample-repos/mdn-translated-content`.
The search did not fetch or update refs.

| Scope | Git selection | Denominator | Ref snapshot |
| --- | --- | ---: | --- |
| Fixed recent sample | `git log --no-merges -n 1000 <fixed-ref>` | 1,000 commits | [`27ad40bf29d2a34f92fb128ef38293da0f97b562`](https://github.com/mdn/translated-content/commit/27ad40bf29d2a34f92fb128ef38293da0f97b562) |
| Supplemental all-history population | `git log --all --no-merges` | 42,799 commits | 20 local refs; fingerprint below |

The fixed ref is the exact MDN ref recorded in
[the earlier raw HTTP IRI search](2026-12-27-raw-http-iri-commit-history-search.md).
It still resolves to that full commit ID, still yields 1,000 commits with `--no-merges -n 1000`,
and is also the local `HEAD`.
The supplemental clone remains non-shallow.
Its current sorted `refname objectname` fingerprint is
`fe7b54ed03ae89e2bc8fabdbc11a639737c6fe1480de46062324faf818b52a94`, with 20 refs.
This matches the fingerprint and ref count recorded by the earlier research:
**the local refs have not changed** between those snapshots.
Recompute with:

```sh
git -C ../_sample-repos/mdn-translated-content \
  for-each-ref --format='%(refname) %(objectname)' |
  LC_ALL=C sort | shasum -a 256
```

`git log --all` traverses commits reachable from the refs present locally and reports each commit once even
if several refs reach it.
Merge commits are excluded from both scopes.
Distinct commit IDs are counted separately even if their message text is identical;
multiple matching URLs in one commit would contribute one matching commit,
while also being counted as separate URL occurrences.
The three results contain no multiple-URL case or repeated destination string.

## Search definition and limitations

### Host, scheme, path, and port

The target is a literal URL-shaped occurrence with:

1. scheme `https`, matched ASCII-case-insensitively;
2. a DNS-style host with **at least one label before** `wikipedia.org`,
   matching a label-boundary form such as `en.wikipedia.org` or `zh.wikipedia.org`;
   the host comparison is ASCII-case-insensitive;
3. a path whose literal, case-sensitive prefix is `/wiki/` (not merely `/wiki`); and
4. no user information in the authority.

An optional decimal port is allowed because the criterion is the parsed host, not the entire authority spelling.
Python's `urllib.parse` port check must accept it (0–65535); there were **zero** matching URLs with an explicit port.
A trailing dot on the host, a bare `wikipedia.org`, `www.wikipedia.org.evil.example`, non-HTTPS schemes,
and paths such as `/WIKI/` do not qualify.
Query strings and fragments after a qualifying `/wiki/` path do not disqualify it.
The search neither resolves hosts nor fetches URLs.

### Candidate extraction and boundaries

The lexical discovery expression was:

```python
r'(?<![A-Za-z0-9+.-])https://[^\s<>"\']+'
```

with `re.IGNORECASE | re.ASCII`.
It begins at the ASCII-case-insensitive `https://` substring when it is at line start
or preceded by a character other than an ASCII letter, digit, `+`, `.`, or `-`.
It ends at whitespace, `<`, `>`, a straight single quote, a straight double quote, or line end.
The whole captured token is passed to `urllib.parse.urlsplit` to inspect scheme, authority, host, port, and path.
`urlsplit` is used as a component splitter, **not as a full RFC URI/IRI validator**;
the results are lexical matches with the specified host/path properties, not validation of percent escapes,
resource existence, or link usability.

No Markdown parser is run.
An angle-bracket wrapper is not part of the extracted token, but the token inside `<...>` can match.
Markdown destinations such as `[label](URL)` are found as substrings;
the closing `)` is not a delimiter and is captured.
Other terminal punctuation such as `).,` is also retained.
Conversely, the extractor can absorb non-URL text immediately following a URL when there is no delimiter,
including Unicode prose.
Thus the URL occurrence and its host/path can be found while the captured token is not an exact intended URL boundary.
This happened in one result and is called out below.
Markdown, code formatting, punctuation, and author intent are not inferred.
A URL beginning immediately after an ASCII alphanumeric
or `+.-` is intentionally outside this extractor's left-boundary rule.

### Raw Unicode vs percent-encoded vs ordinary ASCII

The search does not treat percent decoding as a way to find a match.
After extraction, the three matching destination strings were manually reviewed and classified as:

- **Raw Unicode IRI:** the intended destination string itself contains literal code points above U+007F.
- **ASCII percent-encoded URL:** the intended destination contains only ASCII literals and has `%HH` escapes;
  here those escapes encode the Japanese path text.
- **Ordinary ASCII URL:** the intended destination is ASCII and has no `%HH` escape.

A token with adjacent Unicode prose can look like a raw IRI to an automated “any non-ASCII in the token” check,
even when the intended URL is ASCII.
Therefore raw-IRI classification here is based on manual review of the displayed commit line
and its Markdown/wrapper context, not the raw token's character set alone.
The search did not decode percent escapes;
manually inspecting the literal `%HH` sequences is sufficient to distinguish these examples.
Percent escapes can encode ASCII or reserved bytes too,
so the presence of `%HH` in general would not prove non-ASCII content.

## Counts

Commit-level percentages use the full non-merge denominator for that scope.
Category rows are mutually exclusive after manual destination-boundary review;
counts are commits and occurrences because every matching commit contains exactly one target URL.

| Scope / class | Matching commits | Denominator | Share |
| --- | ---: | ---: | ---: |
| Fixed recent sample — any matching destination | 0 | 1,000 | 0% |
| All local-ref history — any matching destination | 3 | 42,799 | 0.0070095% |
| All history — raw-Unicode IRI | 1 | 42,799 | 0.0023365% |
| All history — ASCII percent-encoded URL | 2 | 42,799 | 0.0046730% |
| All history — ordinary ASCII without `%HH` | 0 | 42,799 | 0% |

Candidate extraction found three URL occurrences total in all-history and none in the recent sample.
The output contains three distinct commit hashes, three distinct intended destinations,
zero commits with multiple matching destinations, and zero explicit ports.
Of the three all-history matches,
**0 are on a bare-URL or trailer-key-shaped candidate line; all 3 are on other lines**, all 3 are non-header, and all 3
exceed 72 columns (2 exceed 100).
The recent sample count of zero does not mean a zero population count:
the three all-history examples are older than that fixed recent slice.

## Examples and width-shape comparison

The candidate shape discussed at the time of this research was: a URL/IRI-only line, or a trailer-key-shaped token
(including a key wrapped as `[key]`)
followed by a colon, one or more ASCII spaces, and only the URL/IRI;
one matching outer `<...>` wrapper may enclose the URL/IRI.
This is a **syntax-only proposed shape**, not a finalized implementation contract.
See [issue #79](https://github.com/sgryjp/commit-msg-lint/issues/79) for the later public specification.
Markdown syntax is intentionally not parsed or specially exempted.
The first/header line is excluded.
Widths below use `unicode-width = 0.2.2` display columns, matching the project's width measurement.
“Above 72/100” is strict `>` comparison.
The 72-column body limit and 100-column ordinary-trailer limit are documented in
[lint rules](../references/lint-rules.md#width-thresholds); the latter is not applied to these body-context examples.

| Commit | Physical line | Intended destination classification | Candidate shape? | Non-header? | Display width | `>72` | `>100` |
| --- | ---: | --- | --- | --- | ---: | --- | --- |
| [e5372438](https://github.com/mdn/translated-content/commit/e537243839359ee44ecdee0a70f89ae315d4639d) | 3 | Raw Unicode IRI | No — explanatory prose precedes `<URL>` | Yes | 75 | Yes | No |
| [fed0f950](https://github.com/mdn/translated-content/commit/fed0f950c4489a7638b6c0d11d07b90e4ff192ef) | 7 | ASCII percent-encoded URL | No — URL is followed by prose | Yes | 122 | Yes | Yes |
| [954f8a07](https://github.com/mdn/translated-content/commit/954f8a072ca4c4ad9909188995954895e56c8216) | 3 | ASCII percent-encoded URL | No — Markdown link plus surrounding prose | Yes | 199 | Yes | Yes |

The first example's matching physical line is:

```text
正确的链接地址应为：<https://zh.wikipedia.org/wiki/蒙提·派森之布莱恩的一生>
```

Its intended URL is a genuine raw-Unicode IRI.
The line is 75 display columns, so it exceeds the default body threshold by 3,
but its explanatory prefix means it is not a candidate for the discussed URL-only exception.

The second example has this body line:

```text
https://ja.wikipedia.org/wiki/%E6%9C%80%E5%B0%8F%E6%A8%A9%E9%99%90%E3%81%AE%E5%8E%9F%E5%89%87 より、最小権限の原則とした。
```

The intended URL ends before the space and is ASCII with percent escapes.
The full physical line is 122 display columns; this is mixed prose, not a URL-only candidate.

The third example contains this Markdown line:

```text
`Transitive`は数学の[順序集合](https://ja.wikipedia.org/wiki/%E9%A0%86%E5%BA%8F%E9%9B%86%E5%90%88#%E5%AE%9A%E7%BE%A9)におけるtransitivityを意味していると考えられるため、推移律が正しい訳と思われます。
```

The intended destination is the ASCII percent-encoded text inside the Markdown destination.
The broad token extractor continues past the Markdown closing `)` because that character is not a delimiter,
then absorbs Japanese prose.
This is a concrete boundary ambiguity: the match contains raw Unicode, but the intended URL is percent-encoded ASCII.
The whole physical line is 199 display columns.
The proposed width exception intentionally ignores Markdown and does not cover this mixed-prose line.

All three lines are ordinary non-header body context in the complete messages, not trailer values.
The search did not run the project linter on these messages;
the table reports physical line widths and syntax shape only.
Therefore it does not claim what diagnostic an arbitrary custom configuration would produce.
Under the documented default body threshold, all three body lines exceed 72.
Their width comparisons above 100 are informational only, not a claim that the trailer threshold applies.

## Reproduction

Run from this checkout with Python 3, Git, and the local sample repository.
These commands inspect local objects and refs only; they make no network requests.

```sh
repo=../_sample-repos/mdn-translated-content
fixed=27ad40bf29d2a34f92fb128ef38293da0f97b562

git -C "$repo" rev-parse --is-shallow-repository
git -C "$repo" rev-parse "$fixed^{commit}"
git -C "$repo" log --no-merges -n 1000 --format='%H' "$fixed" | wc -l
git -C "$repo" log --all --no-merges --format='%H' | wc -l
```

The results were `false`, the unchanged fixed hash, `1000`, and `42799`, respectively.
The following is the complete scanner used for the counts.
Run it from the checkout with `python3` using the local repository at the path above:

```python
#!/usr/bin/env python3
import json
import re
import subprocess
from pathlib import Path
from urllib.parse import urlsplit

REPO = Path('../_sample-repos/mdn-translated-content')
FIXED = '27ad40bf29d2a34f92fb128ef38293da0f97b562'
URL_TOKEN = re.compile(r'(?<![A-Za-z0-9+.-])https://[^\s<>"\']+', re.IGNORECASE | re.ASCII)
SUBDOMAIN_HOST = re.compile(r'(?:[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?\.)+wikipedia\.org', re.IGNORECASE | re.ASCII)
PERCENT_ESCAPE = re.compile(r'%[0-9A-Fa-f]{2}')
KEY = re.compile(r'(?:[A-Za-z0-9]+(?:-[A-Za-z0-9]+)*|\[[A-Za-z0-9]+(?:-[A-Za-z0-9]+)*\])')


def git(*args):
    return subprocess.check_output(['git', '-C', str(REPO), *args])


def parse_log(args, scope):
    raw = git(*args).split(b'\0')
    assert raw[-1] == b'' and (len(raw) - 1) % 3 == 0
    commits = []
    for i in range(0, len(raw) - 1, 3):
        sha, date, message = raw[i:i+3]
        text = message.decode('utf-8', errors='replace').replace('\r\n', '\n').replace('\r', '\n')
        hits = []
        for line_no, line in enumerate(text.split('\n'), 1):
            for match in URL_TOKEN.finditer(line):
                token = match.group(0)
                try:
                    parts = urlsplit(token)
                    hostname = parts.hostname or ''
                    port = parts.port
                except ValueError:
                    continue
                # Require a DNS-label subdomain boundary and exact, case-sensitive /wiki/ path.
                if not SUBDOMAIN_HOST.fullmatch(hostname) or not parts.path.startswith('/wiki/'):
                    continue
                # Do not allow userinfo; optional explicit decimal port is permitted.
                authority = parts.netloc
                if '@' in authority:
                    continue
                hostport = authority.rsplit(':', 1)
                if len(hostport) == 2:
                    if not hostport[1].isdigit() or port is None:
                        continue
                elif len(hostport) != 1:
                    continue
                # If token contains a raw <> internally, it would have been split by the extractor.
                raw_unicode = any(ord(ch) > 0x7f for ch in token)
                has_escape = bool(PERCENT_ESCAPE.search(token))
                if raw_unicode:
                    category = 'raw_unicode'
                elif has_escape:
                    category = 'ascii_with_percent_escape'
                else:
                    category = 'plain_ascii'
                # Current discussion shape, syntax-only: URL-only line, or key: ASCII-space(s) URL-only.
                candidate = token
                wrapper = ''
                if candidate.startswith('<') and candidate.endswith('>'):
                    # This extractor excludes angle brackets; retained for clarity, normally unreachable.
                    candidate = candidate[1:-1]
                    wrapper = 'angle'
                line_shape = 'other'
                if line == token or line == f'<{token}>':
                    line_shape = 'bare_url'
                else:
                    m = re.fullmatch(r'(' + KEY.pattern + r'):([ ]+)(.*)', line)
                    if m and (m.group(3) == token or m.group(3) == f'<{token}>'):
                        line_shape = 'trailer_key_url'
                hits.append({
                    'line_no': line_no, 'token': token, 'line': line,
                    'category': category, 'has_percent_escape': has_escape,
                    'line_shape': line_shape, 'is_header': line_no == 1,
                    'authority': authority, 'hostname': hostname, 'port': port,
                    'scheme': parts.scheme, 'path': parts.path,
                })
        commits.append({'sha': sha.decode(), 'date': date.decode(), 'hits': hits})
    return commits


def summary(label, commits):
    denominator = len(commits)
    hit_commits = [c for c in commits if c['hits']]
    occurrences = [h for c in commits for h in c['hits']]
    catnames = ['raw_unicode', 'ascii_with_percent_escape', 'plain_ascii']
    cats = {}
    for cat in catnames:
        cat_commits = [c for c in commits if any(h['category'] == cat for h in c['hits'])]
        cat_hits = [h for h in occurrences if h['category'] == cat]
        cats[cat] = {'commits': len(cat_commits), 'occurrences': len(cat_hits)}
    return {
        'scope': label, 'denominator': denominator,
        'matching_commits': len(hit_commits),
        'matching_commit_percent': (100 * len(hit_commits) / denominator if denominator else 0),
        'occurrences': len(occurrences),
        'distinct_token_strings': len(set(h['token'] for h in occurrences)),
        'category_counts_commit_level_overlap_possible': cats,
        'commits_with_multiple_matching_urls': sum(len(c['hits']) > 1 for c in commits),
        'multiple_matching_url_occurrences_in_those_commits': sum(len(c['hits']) for c in commits if len(c['hits']) > 1),
        'hits_nonheader': sum(not h['is_header'] for h in occurrences),
        'hits_header': sum(h['is_header'] for h in occurrences),
        'shape_line_counts': {k: sum(h['line_shape'] == k for h in occurrences) for k in ['bare_url', 'trailer_key_url', 'other']},
        'shape_commits': {k: sum(any(h['line_shape'] == k for h in c['hits']) for c in commits) for k in ['bare_url', 'trailer_key_url', 'other']},
        'hits_by_host': {host: sum(h['hostname'].lower() == host for h in occurrences) for host in sorted(set(h['hostname'].lower() for h in occurrences))},
        'hits_with_explicit_port': sum(h['port'] is not None for h in occurrences),
    }

fixed_resolved = git('rev-parse', FIXED + '^{commit}').decode().strip()
assert fixed_resolved == FIXED
fixed = parse_log(['log', '--no-merges', '-n', '1000', '-z', '--format=%H%x00%cI%x00%B', FIXED], 'fixed_1000')
all_history = parse_log(['log', '--all', '--no-merges', '-z', '--format=%H%x00%cI%x00%B'], 'all_local_refs')
refs = git('for-each-ref', "--format=%(refname) %(objectname)").decode().splitlines()
ref_snapshot = subprocess.check_output("git -C ../_sample-repos/mdn-translated-content for-each-ref --format='%(refname) %(objectname)' | LC_ALL=C sort | shasum -a 256", shell=True).decode().strip()

out = {
    'repo': str(REPO), 'fixed_ref_expected_and_resolved': [FIXED, fixed_resolved],
    'all_history_head': git('rev-parse', 'HEAD').decode().strip(),
    'local_ref_count': len(refs), 'local_ref_fingerprint': ref_snapshot,
    'is_shallow': git('rev-parse', '--is-shallow-repository').decode().strip(),
    'fixed_sample': summary('git log --no-merges -n 1000 <fixed-ref>', fixed),
    'all_local_refs': summary('git log --all --no-merges', all_history),
    'fixed_matches': [c for c in fixed if c['hits']],
    'all_history_matches': [c for c in all_history if c['hits']],
}
print(json.dumps(out, ensure_ascii=False, indent=2))
```

The scanner applies the rules in “Search definition
and limitations,” checks each Git log selection with NUL-delimited `%H`, `%cI`, and `%B` fields,
and prints full matching commit/line data plus counts.
Its diagnostic token-character bins are not the final manual destination categories:
they label the `954f8a07` token raw Unicode because extraction absorbs the Japanese prose after the Markdown link.
Inspect the target commit lines with `git show -s --format=%B <sha>` to resolve the Markdown/prose boundary
and classify raw Unicode versus percent-encoded ASCII manually.

For the three displayed line widths,
a temporary Rust program used `unicode-width = "=0.2.2"` and `UnicodeWidthStr::width` (the same version as the project).
No repository files were changed by the search.
The measured widths were 75, 122, and 199 columns in table order.

## Limitations and interpretation

- `--all` means all commits reachable from refs currently present in this clone, not all upstream GitHub history,
  unreachable objects, refs never fetched, or commits added after the recorded snapshot.
  The repository was non-shallow, but that does not establish that every upstream ref/object is present.
- The 1,000-commit sample is fixed and non-random.
  The all-history result is a corpus count for this one repository snapshot, not an estimate of frequency in general.
  Do not combine or interpret the percentages as a random-sample estimate.
- Search boundaries are lexical, not Markdown-aware.
  Attached punctuation, closing Markdown delimiters, code formatting,
  or adjacent non-ASCII prose can be captured into a token; malformed or unusual syntax can also be split or missed.
  Manual boundary review resolves the three observed examples, not every possible author-intent ambiguity.
- Host/path inspection is not standards validation.
  No DNS lookup, HTTP request, link check, full URI/IRI conformance check, or percent decoding occurred.
- Width figures use `unicode-width` 0.2.2 display columns, not a guarantee about every terminal/font rendering.
  The >72 / >100 values compare full physical lines;
  they do not identify rule ownership except for the observed non-header body context.
