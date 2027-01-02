# Design principles

- **Do not treat guesses as facts.**
  Do not assume Git's effective settings or what the author intended.
  The CLI follows its [filtering policy](adr/0002-default-message-filtering.md) rather than guessing Git's cleanup mode.
- **Prioritize catching mistakes over exact parsing.**
  [Recognize message structure loosely, then lint it strictly](adr/0006-heuristic-message-structure-and-trailer-recognition.md).
  A warning about a possible missing separator can help the author fix the message even if recognition is imperfect.
  Do not let [overly broad matching](adr/0007-known-trailer-key-registry.md) make a mistyped key look known.
- **Do not hide Git pitfalls.**
  Avoid linter-only handling that makes a problem in Git appear harmless.
  Document where linting differs from Git and what those differences mean for users
  ([message filtering](design/commit-message-filtering.md#scope-and-trade-offs)).
- **Measure display width, not character counts.**
  Use [East Asian character widths](adr/0001-display-column-measurement.md) to better reflect commit-log display.
  Rendering can still vary by terminal and font.
- **Distinguish recommendations from requirements.**
  Use warnings for recommended limits and errors for hard limits, giving agents discretion to preserve meaning.
