# fluent-uri 0.4.1: URI versus IRI for width exemptions

**Date:** 2026-12-27

**Question:** Can `fluent-uri` parse an ASCII URL rather than an IRI,
and what would an IRI / URL / no-exemption setting mean?
This is research for [issue #76](https://github.com/sgryjp/commit-msg-lint/issues/76), not an adopted policy.
Official sources were retrieved with `ketch`;
the versioned crate documentation and local published crate source were checked,
and the examples below were probed locally.
The alternatives and open questions reflect the research date;
see [issue #79](https://github.com/sgryjp/commit-msg-lint/issues/79) for the later specification.

## Findings

- **Yes, with a terminology qualification.**
  `fluent_uri::Uri::parse` validates an ASCII RFC 3986 **URI**, while `Iri::parse` validates an RFC 3987 **IRI**.
  Both require a scheme and permit a fragment.
  Neither type alone selects HTTP(S), requires an authority or nonempty host, or guarantees a usable URL.
  Apply additional checks if those are the intended exemption semantics.
  [Crate docs](https://docs.rs/fluent-uri/0.4.1/fluent_uri/),
  [`Uri`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/struct.Uri.html),
  [`Iri`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/struct.Iri.html).
- **URI is not synonymous with URL or ASCII URL.**
  [RFC 3986 §1.1.3](https://www.rfc-editor.org/rfc/rfc3986#section-1.1.3) describes a URL as a URI
  that identifies a resource through its location and access mechanism; other URIs exist.
  An IRI can similarly express an internationalized resource location: “URL” does not inherently mean “no Unicode.”
  A setting labeled `url` would need to document that it means the chosen ASCII URI-based HTTP(S) subset,
  not all meanings of URL or the WHATWG URL parser.
  `ascii-uri` versus `iri`, or equally explicit help text, avoids implying that all URLs exclude Unicode;
  these are naming alternatives, not decisions.
- **Not WHATWG URL parsing.**
  `fluent-uri` describes itself as a generic RFC 3986/3987 library, not a browser URL parser.
  The [WHATWG URL Standard](https://url.spec.whatwg.org/#goals) unifies URL/URI/IRI terminology
  and defines its own parsing and serialization;
  a [validation error can be nonfatal](https://url.spec.whatwg.org/#validation-error).
  Consequently, parsing outcomes, normalization and error recovery need not coincide.
  Neither result is proof of DNS resolution, network reachability, resource existence, or safety.
- The [0.4.1 public API index](https://docs.rs/fluent-uri/0.4.1/fluent_uri/all.html),
  crate root and local source expose generic `Uri`, `Iri`, their reference types, components and builders;
  no dedicated HTTP(S) `Url` type or complete HTTP(S) validator was found in that version's public API.
  [`Scheme::default_port`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/component/struct.Scheme.html#method.default_port)
  knows some scheme defaults; that is not HTTP validation.
  This is a version-specific API inspection, not a claim about other crates or future versions.

## Exact API and constraints

[`Uri::parse`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/struct.Uri.html#method.parse)
and [`Iri::parse`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/struct.Iri.html#method.parse) parse an entire borrowed
string, returning `Result<Uri<&str>, ParseError>` and `Result<Iri<&str>, ParseError>`, respectively.
Their `scheme()` returns `&Scheme`; use `scheme().as_str().eq_ignore_ascii_case("http")` or `"https"`.
Scheme comparison is case-insensitive per [RFC 3986 §3.1](https://www.rfc-editor.org/rfc/rfc3986#section-3.1);
the crate preserves the original spelling
([`Scheme`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/component/struct.Scheme.html)).

Both provide `authority()`, returning an `Option` of the URI or IRI authority type,
and `authority.host()` returns the raw host `&str` including brackets for an IP literal.
Check `authority().is_some_and(|a| !a.host().is_empty())`, not merely whether the authority string is nonempty:
`user@:80` has a nonempty authority and an empty host.
Generic grammar permits an empty registered name; HTTP requires a nonempty host and `//` authority
([RFC 3986 §3.2](https://www.rfc-editor.org/rfc/rfc3986#section-3.2),
[RFC 9110 §4.2.1](https://www.rfc-editor.org/rfc/rfc9110#section-4.2.1),
[§4.2.2](https://www.rfc-editor.org/rfc/rfc9110#section-4.2.2)).
This check is **necessary but not sufficient** for complete HTTP-specific validity or downstream usability.
[`Authority::host_parsed`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/component/struct.Authority.html#method.host_parsed)
distinguishes registered names and IP forms; it is not a DNS, IDNA, or reachability check.

For example, the following are two possible minimal candidate predicates; they intentionally share the same HTTP(S),
authority and host checks.
They do not implement line extraction, width accounting, or all HTTP validation:

```rust
use fluent_uri::{Iri, Uri};

fn http_scheme(s: &str) -> bool {
    s.eq_ignore_ascii_case("http") || s.eq_ignore_ascii_case("https")
}

fn ascii_candidate(s: &str) -> bool {
    Uri::parse(s).is_ok_and(|u| {
        http_scheme(u.scheme().as_str())
            && u.authority().is_some_and(|a| !a.host().is_empty())
    })
}

fn iri_candidate(s: &str) -> bool {
    Iri::parse(s).is_ok_and(|i| {
        http_scheme(i.scheme().as_str())
            && i.authority().is_some_and(|a| !a.host().is_empty())
    })
}
```

`UriRef` and `IriRef` additionally accept relative references; they are not needed if a scheme is required.
[`fragment()`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/struct.Uri.html#method.fragment)
and `has_fragment()` distinguish absent and present fragments, including an empty `#`.
The example allows both.
RFC productions `URI` and `IRI` include an optional fragment;
the narrower `absolute-URI` and `absolute-IRI` productions do not
([RFC 3986 §§3, 4.3](https://www.rfc-editor.org/rfc/rfc3986#section-4.3),
[RFC 3987 §2.2](https://www.rfc-editor.org/rfc/rfc3987#section-2.2)).
Despite informal use of “absolute URL,” choosing a fragment-free production would change acceptance.
HTTP fragments are not sent as part of the target URI but can occur in references
([RFC 9110 §4.2.5](https://www.rfc-editor.org/rfc/rfc9110#section-4.2.5)).
Whether to allow fragments remains a product choice.

[`Authority::port`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/component/struct.Authority.html#method.port) can return
an empty port or one larger than `u16`;
[`port_to_u16`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/component/struct.Authority.html#method.port_to_u16) returns
`Ok(None)` for absent **or empty** and an error on overflow.
`userinfo()` and `has_userinfo()` expose userinfo;
generic acceptance is not a recommendation to accept credentials in a URL.
The RFC discourages userinfo in HTTP(S) references in certain contexts
([RFC 9110 §4.2.4](https://www.rfc-editor.org/rfc/rfc9110#section-4.2.4)).
Policies for empty/overflowing ports, userinfo and host names are separate from the sample predicate.

## Character and malformed-input behavior

The RFC URI grammar uses ASCII; IRI extends selected component productions with defined Unicode ranges,
not arbitrary Unicode.
In particular `iprivate` is allowed in the query but not a path; some characters considered whitespace or invisible,
such as U+00A0 and U+200E, are within allowed IRI ranges
([RFC 3987 §2.2](https://www.rfc-editor.org/rfc/rfc3987#section-2.2)).
If desired, rejecting Unicode whitespace or format characters requires an explicit additional policy.
Literal ASCII spaces, tabs and line breaks are not valid raw URI/IRI characters.
Percent encoding is `%` followed by two hexadecimal digits;
`%20` is not a literal space and `%ZZ` or a trailing `%` is invalid
([RFC 3986 §2.1](https://www.rfc-editor.org/rfc/rfc3986#section-2.1)).
Parsing encoded octets does not mean they are valid UTF-8 when decoded,
nor that an encoded host is suitable for DNS/IDNA.
Do not decode before parsing structural delimiters: reserved characters and their escapes can have different meanings
([RFC 3986 §2.2](https://www.rfc-editor.org/rfc/rfc3986#section-2.2)).

### Local probe results

Observed with the published `fluent-uri = "=0.4.1"` from the local Cargo registry, default features,
Rust 1.99.1 on macOS; `cargo run --offline` in a temporary `/tmp` project.
Each input is the **whole candidate string**, with no trimming, wrapper removal, token extraction, or width calculation.
The parse columns show raw parser results;
the final column applies the **illustrative** HTTP(S) + authority + nonempty-host checks above,
and allows fragments and ports.
This is a small sample, not a conformance suite.
Crate API and definitions are cited above; these results are measurements rather than promises about other versions.

| Candidate | `Uri::parse` | `Iri::parse` | Minimal check: ASCII / IRI |
|---|---|---|---|
| `https://example.org/a#f`, `HTTPS://example.org/a` | OK | OK | yes / yes |
| `https://例え.テスト/文`, `https://example.org/résumé` | error | OK | no / yes |
| `https://example.org/r%C3%A9sum%C3%A9` | OK | OK | yes / yes |
| `https://example.org/a%20b` | OK | OK | yes / yes |
| `https://example.org/a b` or a literal tab in the path | error | error | no / no |
| `https://example.org/%ZZ` or trailing `%` | error | error | no / no |
| `https://example.org/%FF` | OK | OK | yes / yes; decoded byte is not UTF-8 |
| Path containing U+00A0 or U+200E | error | OK | no / yes |
| Path containing U+E000 | error | error | no / no |
| Query containing U+E000 | error | OK | no / yes |
| `https://`, `http:///path`, `http://user@:80/a` | OK, empty host | OK, empty host | no / no |
| `http:foo`, `mailto:user@example.org` | OK, no authority | OK, no authority | no / no |
| `//example.org/path` | error | error | no / no; reference types differ |
| `https://[::1]/a` / `https://[::z]/a` | OK / error | OK / error | yes / yes for first, no / no for second |
| `https://example.org:99999/` | OK | OK | yes / yes; `port_to_u16()` errors |
| `https://example.org:/` | OK | OK | yes / yes; port is present but empty |
| `https://example.org:abc/` | error | error | no / no |
| `https://user@example.org/`, `https://exa_mple.org/` | OK | OK | yes / yes; not a usability guarantee |
| `https://example.org/a\b`, leading space, or trailing newline | error | error | no / no |
| `https://example.org/#` | OK, fragment present | OK, fragment present | yes / yes |

The IRI mode includes the ASCII examples that satisfy the same additional checks in this probe,
but this finite sample is not a proof of implementation conformance.
For reproducibility, create a temporary Cargo project with `fluent-uri = "=0.4.1"`;
for each exact string call `Uri::parse(s)` and `Iri::parse(s)`, inspect `scheme()`,
`authority().map(|a| (a.as_str(), a.host(), a.port_to_u16()))` and `has_fragment()`, and run `cargo run --offline`.
Use Rust `\u{00a0}`, `\u{200e}` and `\u{e000}` escapes for the invisible examples.
Rust `&str` is valid UTF-8; arbitrary malformed input bytes were not tested.

## Three choices: trade-offs and unresolved decisions

The following are **design implications and questions**, not selected defaults or claims about current behavior:

1. **IRI exception:** With the same HTTP(S) and host checks,
   permits selected literal internationalized names/paths as well as valid ASCII and percent-encoded inputs.
   It avoids reporting some unwrappable international links,
   but may also exempt syntactically permitted invisible or whitespace-like Unicode.
   Additional filtering changes the accepted RFC IRI set and needs explicit tests/documentation.
2. **ASCII URI-based HTTP(S) exception (possibly labeled URL):** Rejects raw non-ASCII in the candidate;
   accepts valid percent-encoded forms and ASCII IDNA forms as generic syntax, without guaranteeing IDNA validity.
   More restrictive and simpler to describe in byte terms,
   but users may see a width diagnostic for an otherwise valid Unicode IRI.
   Neither this option nor IRI mode should silently rewrite a commit message or normalize its host.
3. **No URL/IRI exception:** Apply the existing applicable width rules and thresholds without special treatment
   for these candidates; it does not disable width rules or unrelated diagnostics.
   This is most predictable but leaves long unbreakable links subject to warning/error thresholds.
   A setting should distinguish this from disabling the whole rule.

A three-way enum could avoid ambiguous combinations of booleans, but its placement
(global versus per rule), spelling, default, versioning, schema and help are open.
Existing [configuration](../references/configuration.md#finding-a-configuration-file) rejects unknown keys/values
instead of ignoring them: an older executable may reject a config containing a newly added option, and changing an
omitted setting's default may change diagnostics in CI.
Schema, parser, CLI/Web behavior and tests would need coordinated updates if a setting is added.
This repository currently has `fluent-uri` only transitively through the `jsonschema` dev dependency
(`cargo tree -i fluent-uri`);
a production use requires a direct dependency and target/feature/size/maintenance assessment,
not just a lockfile entry ([manifest](../../Cargo.toml)).
No size, speed or target portability measurements were made here.

Independently decide candidate boundaries: whole shaped line versus substring, allowed trailer-key/angle wrappers,
prose, punctuation, multiple candidates and whether a malformed suffix invalidates the whole candidate.
`parse` checks the supplied string; it does not infer author intent
or supply a documented longest-valid-prefix tokenizer.
Prefix matching that stops before `%ZZ` could hide malformed input; permissive punctuation might absorb prose.
Also decide which width rules and severities are affected, whether to exempt a whole line or only URL-caused overflow,
and how much non-URL prefix remains checked.
The project's [design principles](../design-principles.md) require display-column measurement
and separation of recommended and required limits; Unicode scalar counts or byte counts are not a replacement.
Exempting an entire line is simple but can hide independently excessive prose or keys.
Keep unrelated diagnostics independent.
These questions, fragment policy, allowed schemes and stricter host/port/Unicode policies remain for the user to decide;
no choice is inferred from this investigation.
