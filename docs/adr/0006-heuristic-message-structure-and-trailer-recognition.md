# Recognize message structure loosely and lint strictly

Recognize message sections and trailers loosely, then apply strict lint rules to the recognized structure,
rather than trying to build an exact Git or Conventional Commits parser.
When a blank-line separator appears to be missing,
warn and prompt the author to rewrite the message rather than trying to eliminate every false positive
or accurately lint every subsequent line.
The goal is to catch formatting mistakes and typos, not to reproduce every downstream parser's interpretation.

Treat the first logical line as the header, require exactly one blank line between the header and body,
and require at least one blank line between the body and a trailer block or footer.
Multi-line header rules were dropped.
Exclude trailing blank lines when selecting the final paragraph as a candidate trailer block,
on the assumption that authors do not intentionally add trailing blank lines to prevent recognition.
Use a single `section-separator` lint rule for missing separators on both the footer and trailer sides,
without separate toggles; if both sides detect a violation, emit both diagnostics.
The trade-off is that users cannot disable one side independently.

Treat blank lines between Conventional Commits footer items as continuation lines of the preceding footer's value,
following the Conventional Commits specification.
Do not count `BREAKING-CHANGE` or other breaking-change footers as ordinary trailers when deciding
whether the final paragraph is a trailer block.
Keep breaking-change footer recognition separate from ordinary trailer-block detection,
and accept the resulting differences from Git's trailer parser
because the purpose is detecting mistakes rather than exact parsing.
See the [Message format reference](../references/message-format.md) for the full recognition rules
and differences from Git and Conventional Commits.
