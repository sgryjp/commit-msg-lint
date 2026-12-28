# Exempt narrowly shaped HTTP(S) identifier lines from width diagnostics

HTTP(S) identifiers can be broken by wrapping, while long prose can often be rewritten.
Exempt identifier-only lines and trailer-key-shaped lines whose value is only an identifier,
rather than every line containing an identifier.
Exempt the whole qualifying line without measuring its prefix;
even an unusually long prefix can therefore escape the width diagnostic.
Other diagnostics still apply.

Treat a bracketed key such as `[1]:` as a generic prefix without checking whether a reference uses it.
Numbered references can occur in non-Markdown writing,
and checking their use would require the linter to interpret the document's grammar.
Do not parse Markdown or give code blocks special treatment.

Default to ASCII HTTP(S) URIs, with options to accept IRIs or disable the width exception.
An IRI may contain Unicode whitespace or adjacent text that the author did not intend as part of the identifier.
For example, an author using a Japanese IME may accidentally enter an ideographic space
(U+3000, called `全角空白` in Japanese) immediately after a URL.
In IRI mode, the space and following text may be treated as part of the identifier,
exempting an otherwise overlong line from width diagnostics.
URI mode avoids that particular ambiguity by default;
IRI mode preserves internationalized identifiers but accepts the ambiguity.
Do not add a separate warning for Unicode whitespace in an IRI:
commit-message authors often do not control the referenced identifier,
and valid IRI characters need not make a human-readable commit message invalid.
Independent existing whitespace diagnostics remain in effect.
