# Use an explicit known-key registry to anchor mixed trailer blocks

To anchor recognition of a mixed paragraph (prose combined with trailers) as a trailer block,
match trailer starts against an explicit list of known trailer keys using ASCII case-insensitive exact matching,
rather than using syntactic heuristics such as requiring an uppercase initial letter.
The trade-off is that a mixed paragraph containing only unregistered keys cannot be recognized as a trailer block,
even though an all-trailer paragraph with unknown keys is still recognized.
Do not support globs or regular expressions for registering known trailer keys:
broad patterns would cause typos such as `Reviewd-by` to match as registered keys and hide mistakes.

Ship a built-in set of 11 known trailer keys
(`Signed-off-by`, `Co-authored-by`, `Reviewed-by`, `Acked-by`, `Tested-by`, `Reported-by`, `Suggested-by`, `Helped-by`,
`Approved-by`, `Refs`, and `on-behalf-of`) alongside project-configured keys.
An earlier approach that avoided implicit built-in keys at runtime was considered and dropped,
because common trailers would otherwise require boilerplate configuration in every repository.

Several common keys were deliberately excluded from the built-in list.
`Link` was excluded because its usage is heavily skewed toward the Linux kernel.
`Changelog` was excluded because it collides with prose headings and its usage is skewed toward Rust.
`Fixes`, `Closes`, and `Resolves` were excluded because GitHub
and GitLab match them anywhere in a commit message rather than only in trailers,
and as common words they would increase false recognition in prose.
Conversely, `on-behalf-of` was included despite having no occurrences in sampled history
because GitHub handles it specially and its usage is narrow enough to keep false recognition low.
