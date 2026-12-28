# HTTP(S) IRI syntax and URL-width exemptions

**Research date:** 2026-12-27

**Question:** How hard is proper IRI support, is there an authoritative regex,
and what Rust libraries could support the URL-width exception in #76?
This note uses IETF, crate-author, and crates.io sources fetched with `ketch`;
it does not implement or benchmark a parser.
The proposals and uncertainties below reflect the research date;
see [issue #79](https://github.com/sgryjp/commit-msg-lint/issues/79) for the later specification.

## Summary

- Recognizing a useful *URL-shaped token* is straightforward.
  Correctly validating the generic IRI grammar, distinguishing its components,
  and applying HTTP(S)-specific constraints is substantially harder,
  but established Rust libraries implement much of the generic part.
  Neither a heuristic nor generic IRI validation alone proves that a URL is usable, resolvable,
  or an acceptable HTTP(S) identifier.
- The RFCs specify **ABNF**, not a canonical IRI-validation regex.
  [RFC 3986 Appendix B](https://www.rfc-editor.org/rfc/rfc3986#appendix-B) does publish a regex,
  but explicitly for *decomposing an already well-formed URI reference*.
  It is not a validator.
  The [RFC 3987 IRI grammar](https://www.rfc-editor.org/rfc/rfc3987#section-2.2) specifies Unicode ranges
  and component-dependent rules, and builds on RFC 3986.
- For the current task, separate the agreed **whole-line shape** from URL recognition: bare HTTP(S),
  or a trailer-key-shaped / square-bracket key, colon, ASCII spaces, and URL,
  optionally wrapped in one outer pair of `< >`.
  No Markdown or relative-reference parsing.
  A key-shaped line need not be a *recognized trailer*.
  Precise key grammar and spacing boundaries still need specification.
  In particular, if `[1]` is an allowed square-bracket key,
  `[1]: https://example.com/...` matches the generic line shape regardless of
  whether an author intended a Markdown reference definition; ignoring Markdown cannot distinguish identical text.
- A conservative lexical policy is a reasonable default to discuss
  if the goal is just suppressing a distracting width diagnostic, provided its limitations and edge cases are explicit.
  If the desired contract is standards-based IRI acceptance,
  prefer an established IRI parser plus HTTP(S) and line-shape checks.
  These are alternatives for user choice, not an accepted implementation decision.

## What the standards actually specify

### Formats, hosts, and fragments

[RFC 3986 §§2–4](https://www.rfc-editor.org/rfc/rfc3986#section-3) define ASCII URI syntax and URI references.
[RFC 3987 §2](https://www.rfc-editor.org/rfc/rfc3987#section-2) extends it to Unicode IRIs and IRI references.
A reference can be an IRI/URI or a relative reference such as `/path`, `//example.org/path`, or `#section`;
these are outside the chosen HTTP(S) line shape.
An IRI has a scheme; `mailto:user@example.org` is not HTTP(S),
and even `http:foo` does not satisfy the desired `http://` authority shape.

Terminology matters: the ABNF production `IRI` permits a fragment,
but the narrower production `absolute-IRI` excludes one; the analogous distinction exists for `URI` and `absolute-URI`.
Thus an HTTP(S) identifier with `#fragment` should not accidentally be rejected merely
because an API type named “absolute” follows the narrower RFC production.
[RFC 9110 §4.2.5](https://www.rfc-editor.org/rfc/rfc9110#section-4.2.5) explains
that the fragment is not part of the HTTP scheme definition itself but can occur in references to an HTTP resource.

The generic grammar permits an empty registered-name host and even an empty authority;
the [iri-string documentation](https://docs.rs/iri-string/0.7.16/iri_string/#foo-foo-foo-foo-foo--are-valid-iris)
illustrates this with `foo://`.
For HTTP and HTTPS, [RFC 9110 §§4.2.1–4.2.2](https://www.rfc-editor.org/rfc/rfc9110#section-4.2.1) require a nonempty
host.
Checking only that something follows `://` is insufficient: `https:///path`, `https://:443/path`,
and `https://user@/path` have an empty host.
Authority may also contain userinfo, a port, a registered name, IPv4, or a bracketed IP literal such as `[2001:db8::1]`;
split at the correct component boundaries, not the first colon.
Scheme and host are case-insensitive ([RFC 9110 §4.2.3](https://www.rfc-editor.org/rfc/rfc9110#section-4.2.3)).
HTTP's restrictions on generating userinfo in actual HTTP messages are context-specific
([§4.2.4](https://www.rfc-editor.org/rfc/rfc9110#section-4.2.4)); they do not by themselves settle a commit-message lint
policy.

### Unicode, escapes, and context

[RFC 3987 §2.2](https://www.rfc-editor.org/rfc/rfc3987#section-2.2) allows `ucschar` in `iunreserved`,
but the private-use `iprivate` range only in queries.
These are exact ranges, not “all non-ASCII”: for example U+00A0 is inside `ucschar`,
while U+E000 is accepted as `iprivate` in a query but not as an unescaped path character.
Thus an application policy rejecting Unicode whitespace may deliberately reject a syntactically valid IRI;
ASCII-only matching deliberately rejects `https://example.org/résumé`.
Conversely, accepting every non-ASCII scalar is not IRI validation.
`ucschar` also includes characters such as U+200E LEFT-TO-RIGHT MARK,
so excluding ASCII controls alone is not a complete policy for invisible/format characters.
Rust strings are UTF-8, but that does not make their content valid IRI syntax.
If excluding whitespace, controls, or format characters,
specify the exact predicate and Unicode/version implications rather than claiming equivalence with the RFC.
Independent existing whitespace/control diagnostics should continue to run.

A percent escape is `%` followed by **two hex digits**
([RFC 3986 §2.1](https://www.rfc-editor.org/rfc/rfc3986#section-2.1));
`%20` has different tokenization from a literal space, while `%ZZ` and a dangling `%` are invalid generic syntax.
Percent-encoded bytes are not themselves a guarantee of a reachable or meaningful resource.
Do not decode reserved escapes before parsing: `%2F`
and `/` need not mean the same thing ([§2.2](https://www.rfc-editor.org/rfc/rfc3986#section-2.2)).
IRI-to-URI conversion, internationalized host handling, normalization and equivalence have further rules
([RFC 3987 §3](https://www.rfc-editor.org/rfc/rfc3987#section-3)); this lint need not perform those operations.

Punctuation is inherently contextual.
For example, `https://example.org/a(b),` is syntactically plausible as a complete URI: `(`, `)`,
and `,` are permitted sub-delimiters in paths.
The final comma could instead be prose punctuation.
[RFC 3986 Appendix C](https://www.rfc-editor.org/rfc/rfc3986#appendix-C) explicitly discusses the ambiguity
and uses angle brackets as delimiters, not URI characters.
For this line-oriented feature, stripping one *matched outer* `<...>`
before checking the entire candidate is a clear local rule;
an unmatched bracket or interior raw angle bracket need not be accepted.
Do not blindly strip closing parentheses or punctuation,
or claim the standard identifies the author's intended boundary.
Appendix C also discusses whitespace inserted across lines, but that is a different extraction context;
the lint need not join lines or remove internal whitespace.

### Regex and updates

The actual [Appendix B expression](https://www.rfc-editor.org/rfc/rfc3986#appendix-B),
`^(([^:/?#]+):)?(//([^/?#]*))?([^?#]*)(\?([^#]*))?(#(.*))?`, splits a **well-formed URI reference** into scheme,
authority, path, query, and fragment.
It is intentionally permissive and does not validate escapes, HTTP hosts, IRI code-point ranges, or line wrappers.
In particular, treating a match as validation would be incorrect.
The RFCs' ABNF is the authoritative syntax;
a generated or handwritten regex might implement an explicitly chosen grammar,
but the above is not an official one-step IRI validator, nor did this research identify such a standard regex.

The [IETF Datatracker entry for RFC 3987](https://datatracker.ietf.org/doc/rfc3987/) lists it as a Proposed Standard;
its [verified errata](https://www.rfc-editor.org/errata/rfc3987) include an example correction
and an editorial correction.
[RFC 3986's Datatracker entry](https://datatracker.ietf.org/doc/rfc3986/) lists updates by RFCs 7320
and 8820 on URI design/ownership; those are not a drop-in IRI regex.
[RFC 9844 §3](https://www.rfc-editor.org/rfc/rfc9844#section-3) obsoletes RFC 6874
and explicitly reverts its change to RFC 3986's URI syntax for IPv6 zone identifiers;
do not uncritically implement obsolete `%25` zone-ID URI rules as current generic grammar.
The exact treatment of local zone IDs in this lint remains a separate choice.

## Rust implementations

The following are documented releases observed on 2026-12-27,
not a popularity ranking or an independent compliance audit.
Dates are release dates from the linked crates.io API; they show published activity,
not current maintainer availability or a maintenance guarantee.
All parsing APIs still require the local whole-line policy and HTTP(S) scheme/nonempty-host checks.
Crate versions, feature selection, Rust compatibility,
and transitive dependency costs should be rechecked when implementing.

| Crate and sources | Documented format and relevant API | Release / license / maintenance signal |
| --- | --- | --- |
| [iri-string](https://docs.rs/iri-string/0.7.16/iri_string/) ([types](https://docs.rs/iri-string/0.7.16/iri_string/types/), [crates.io](https://crates.io/api/v1/crates/iri-string), [manifest](https://docs.rs/crate/iri-string/0.7.16/source/Cargo.toml)) | RFC 3986 URI and RFC 3987 IRI string types and validators. `IriStr::new` validates an IRI with scheme, allowing a fragment; `IriReferenceStr` also accepts relative references; `IriAbsoluteStr` is the narrower fragment-free production. URI counterparts exist. Borrowed string types and authority/component access are available; the crate explicitly does not add protocol knowledge. | 0.7.16, 2026-12-10; `MIT OR Apache-2.0`; declared Rust 1.60. |
| [fluent-uri](https://docs.rs/fluent-uri/0.4.1/fluent_uri/) ([Iri](https://docs.rs/fluent-uri/0.4.1/fluent_uri/struct.Iri.html), [IriRef](https://docs.rs/fluent-uri/0.4.1/fluent_uri/struct.IriRef.html), [crates.io](https://crates.io/api/v1/crates/fluent-uri), [manifest](https://docs.rs/crate/fluent-uri/0.4.1/source/Cargo.toml)) | Describes itself as RFC 3986/3987 compliant. `Iri::parse` accepts scheme-bearing IRIs including fragments; `IriRef::parse` also accepts relative references. `Uri` and `UriRef` are the ASCII counterparts. Borrowed parsing and `authority()`/host access are available. Generic parsing is not HTTP-specific validation. | 0.4.1, 2025-11-04; MIT; declared Rust 1.68. Already in the lockfile through dev dependencies, not a normal dependency. |
| [iref](https://docs.rs/iref/5.0.0/iref/) ([Iri](https://docs.rs/iref/5.0.0/iref/iri/struct.Iri.html), [crates.io](https://crates.io/api/v1/crates/iref), [manifest](https://docs.rs/crate/iref/5.0.0/source/Cargo.toml)) | Documents RFC 3986/3987 URI/IRI and reference types: `Iri::new` validates a borrowed scheme-bearing IRI, and `IriRef` also permits relative references; `Uri`/`UriRef` and owned buffers are available. Component access and resolution are supported. No protocol-specific equivalence knowledge is claimed. | 5.0.0, 2026-10-20; manifest says `MIT/Apache-2.0` (verify the packaged license terms before adoption); declared Rust 1.89. |
| [url](https://docs.rs/url/2.5.9/url/) ([crates.io](https://crates.io/api/v1/crates/url), [manifest](https://docs.rs/crate/url/2.5.9/source/Cargo.toml)) | Implements the [WHATWG URL Standard](https://url.spec.whatwg.org/), not a drop-in RFC 3987 IRI validator. `Url::parse` parses an absolute URL; relative inputs require a base through the options/join APIs. Its URL processing and serialization are intended for web interoperability and can handle Unicode, but normalization/error recovery means successful parsing is not proof that the original string conforms to RFC IRI syntax. Its [syntax-violation API](https://docs.rs/url/2.5.9/url/enum.SyntaxViolation.html) documents nonfatal violations. | 2.5.9, 2026-11-20; `MIT OR Apache-2.0`; declared Rust 1.63. Consider when browser-style interpretation is actually desired, not merely because the input says HTTP. |

The `iri-string` generated index describes `RiReferenceStr` inconsistently in one summary,
but its [detailed documentation](https://docs.rs/iri-string/0.7.16/iri_string/types/struct.RiReferenceStr.html)
explicitly states it is the union of IRI and relative reference; use that definition, not the misleading summary.
No crate was tested here against a complete conformance corpus, scheme-specific host policy, all errata,
or the lint's target platforms and feature combinations.

### Partial parsing and error offsets

Inspection of `fluent-uri` 0.4.1's public `Iri::parse` API found whole-input parsing,
not a documented streaming or prefix-parsing API.
Its [`ParseError::index`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/struct.ParseError.html#method.index) exposes an
error offset, and [`ParseErrorKind`](https://docs.rs/fluent-uri/0.4.1/fluent_uri/enum.ParseErrorKind.html) describes the
reason.
A small local probe using 0.4.1 confirmed that parsing `https://example.com/a　b]` reports `UnexpectedChar` at the `]`,
and parsing the prefix before that byte succeeds; the same holds with `[2001:db8::1]` as the host.
This can be a useful hint for extracting a candidate,
followed by parsing the prefix again and checking the HTTP(S) host.

The offset is **not a guaranteed longest valid prefix**.
In the same probe, an invalid IPv6 address produced an offset whose preceding prefix was not a valid IRI.
Conversely, an invalid percent escape `%ZZ` produced a prefix that did parse,
but silently treating it as an endpoint could conceal the malformed suffix.
Offsets are byte indices; handling must respect UTF-8 boundaries.
Valid punctuation such as `)` may be consumed as part of a path,
so no parsing API can infer the author's intended endpoint in every case.
The extraction policy, error kinds it considers, malformed-input behavior, and performance remain design choices;
the probe is not a conformance or performance test.

### Dependency evidence in this checkout

`Cargo.toml`, `Cargo.lock`, `cargo tree -i fluent-uri`, `cargo tree --edges normal -i fluent-uri`,
and `cargo tree --workspace --target all -i fluent-uri` were inspected.
The lockfile contains `fluent-uri 0.4.1` via `jsonschema`
(dev dependency) → `referencing` → `fluent-uri`; the normal-edge query for this package prints no path.
The other three named crates do not appear in this lockfile.
Being in the lockfile or test build does **not** make `fluent-uri` a usable direct production dependency,
nor does it imply zero runtime build, binary-size, feature-unification, maintenance, supply-chain,
or target-compatibility cost.
Adding it directly would require a manifest change and a fresh evaluation;
no dependency changes were made for this note.

## Pragmatic decision frame for #76

The following is a proposal for discussion, not an assertion that the user has chosen strictness, exact key grammar,
or width semantics:

1. Recognize the complete agreed line shape first, without consulting Markdown or trailer-block recognition.
   Decide whether indentation, zero versus one or more ASCII spaces after the colon, case-insensitive schemes,
   and trailing spaces are allowed; do not silently treat tabs or other Unicode whitespace as ASCII spaces.
   A generic square-bracket key may overlap Markdown reference-definition text, as noted above.
2. For a **limited lexical heuristic**, use the whole candidate,
   require `http://` or `https://` case-insensitively
   and a plausible nonempty host component rather than merely a nonempty authority.
   Reject internal whitespace, controls and unmatched or internal angle brackets under an explicitly defined policy;
   consider checking well-formed `%HH`.
   Preserve IPv6 brackets.
   Decide whether non-ASCII is excluded altogether or accepted under a documented limited policy.
   A simple nonempty-host heuristic can still admit malformed authorities, ports, or IP literals:
   document that it is URL-shaped, not validated HTTP or RFC-compliant IRI.
   An ASCII-only choice is simplest but leaves genuine Unicode IRI lines diagnosed;
   accepting Unicode without the RFC ranges avoids some false negatives but accepts non-IRIs.
3. For **standards-based syntax**, consider `iri-string`, `fluent-uri`, or `iref`:
   parse the entire unwrapped candidate with the IRI
   (not general reference or fragment-free absolute-IRI)
   type, then independently check HTTP(S), required authority and nonempty parsed host.
   Specify any stricter invisible/whitespace policy separately.
   Generic syntax acceptance does not establish host resolution, IDNA validity in every downstream context,
   browser interpretation, or resource existence.
   Validate the chosen release and features on supported targets before treating it as an implementation dependency.
4. Independently decide how much non-URL prefix width can be exempted.
   A key can itself be arbitrarily long: exempting the entire shaped line hides that overflow.
   One previously discussed option is to measure the non-URL portion using the existing display-width algorithm
   and constrain it against the lowest applicable threshold; it was not approved.
   Preserve independent diagnostics and clarify warning/error, custom thresholds, and `--strict` behavior.
   This follows the project's [design principles](../design-principles.md):
   display columns rather than character counts and a distinction between warnings and errors.
   More precise validation and prefix accounting reduce accidental exemptions but add implementation
   and maintenance complexity.

Useful acceptance-test candidates, with exact expected results to be chosen rather than assumed:

- Plain `https://example.org/a` and `Refs: <https://example.org/a#part>`;
  case variants and Unicode host/path such as `https://例え.テスト/道`.
- `[1]: https://example.org/a` under the chosen square-bracket-key grammar; `See https://example.org/a`,
  `[label](https://example.org/a)`, and relative `/path` do not match the chosen line shapes.
- `https://`, `https:///path`, `https://:443/path`, `https://user@/path`, and `https://[2001:db8::1]/path`;
  test host and authority separately.
- `%20`, `%ZZ`, raw ASCII space and tab, U+00A0, U+200E, and U+E000 in path versus query;
  raw vs percent-encoded forms are not interchangeable policy decisions.
- `https://example.org/a(b),`, `<https://example.org/a(b),>`, an unmatched outer bracket, an interior angle bracket,
  two URLs, and a very long key.
  These expose punctuation and whole-line boundaries rather than pretending to infer intent.

## Remaining uncertainty

At the time of this research, the user had not chosen lexical versus strict IRI validation,
an exact Unicode/host policy, how to delimit all allowed key forms and spaces, or whether to cap non-URL prefix width.
Version metadata and crate-author compliance statements do not establish maintenance guarantees or conformance;
no license review, binary-size measurement, corpus test, or dependency change was performed.
The scope of body/trailer/breaking-change rules
and effects on other diagnostics still require a separate implementation specification.
