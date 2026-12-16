# Commit message linter

This context covers how a team’s shared commit-message conventions are validated.

## Language

**Conventional Commit**:
A commit message that follows the Conventional Commits specification and consists of a type, an
optional scope, and a subject.
_Avoid_: Conventional Commits format, convention-based commit

**type**:
An identifier at the start of the header that indicates the kind of change.
_Avoid_: category, kind

**scope**:
An optional header component that specifies the target of the change represented by the type.
_Avoid_: module, area

**subject**:
A required summary in the header that briefly describes the change and follows the type and optional
scope.
_Avoid_: description, summary

**header**:
The first line of a commit message, containing the Conventional Commit type, optional scope, and
subject.
_Avoid_: title, subject line

**body**:
An optional free-form section that explains or supplements the header.
_Avoid_: description, message

**footer**:
An optional structured section containing one or more trailers, placed after the header or body.
Unconsumed prose remains part of the body.
_Avoid_: metadata

**trailer**:
A structured item in the footer consisting of a key (also called a token) and a value.
_Avoid_: footer entry

**trailer block**:
A paragraph recognized as containing one or more trailers; unconsumed prose remains part of the body.
_Avoid_: footer candidate

**known trailer key**:
A trailer key that can anchor recognition of a mixed trailer block. It is not necessarily required
or permitted by a lint rule.

**allowed trailer key**:
A trailer key permitted by the team's key policy. It is not necessarily a known trailer key.

**breaking-change heading**:
The case-sensitive `BREAKING CHANGE` heading that introduces a free-form explanation of an incompatible change.
_Avoid_: breaking-change trailer

**Conventional Commits footer**:
Structured supplementary information in a commit message as defined by the Conventional Commits
specification.

**Git trailer**:
A structured token-and-value item in a commit message as understood by Git's trailer conventions.

**display column**:
A unit of visual width based on Unicode display width, used to measure commit-message line length.
_Avoid_: byte length, character count

**lint rule**:
A rule that determines whether a commit message complies with the conventions and produces a
diagnostic with a severity when it does not.
_Avoid_: check, validator

**ignored message**:
A commit message excluded from all lint rules. An ignored message may be generated or written
manually.

**commit message linter**:
A tool that determines whether a commit message complies with the team’s conventions.
_Avoid_: formatter, commit generator
