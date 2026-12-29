# Domain Docs

This repository uses a single domain context: a root [glossary](../../GLOSSARY.md) and [ADRs](../adr/).
Read the glossary before naming domain concepts in project artifacts.
Read the relevant ADRs before designing, changing, or reviewing the area.

## Use the glossary's vocabulary

When your output names a domain concept
(in an issue title, a refactor proposal, a hypothesis, a test name), use the term as defined in `GLOSSARY.md`.
Prefer the glossary's term over the synonyms it lists under `_Avoid_`.

In English prose and glossary entries, write common-noun domain terms in lowercase: `lint rule`, `display column`,
and `trailer block`.
Use normal sentence capitalization in sentences and headings,
and preserve the spelling of proper names such as Conventional Commits, identifiers,
and exact literals such as `BREAKING CHANGE`.

If the concept you need isn't in the glossary yet, that's a signal:
either you're inventing language the project doesn't use (reconsider) or there's a real gap
(note it for `/domain-modeling`).

## Flag ADR conflicts

If your output contradicts an existing ADR, surface it explicitly rather than silently overriding:

> _Contradicts ADR 0001 (display column measurement), but worth reopening because…_
