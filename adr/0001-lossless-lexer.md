# 0001. Preserve source boundaries in the lexer

- Status: Accepted
- Date: 2026-12-16

## Context

M1 needs reproducible spans for diagnostics before a parser or type system exists.
The unfinished cursor truncates offsets to 32 bits and assumes an emoji classifier.

## Decision

Emit a contiguous partition of the input with token lengths and relative
suffix offsets in UTF-8 bytes (`usize`). Keep trivia, unknown scalars and
literal recovery flags. Use the existing Unicode XID predicates uniformly.
Leave keywords, adjacent punctuation combinations and literal value validation
to later stages. The [lexical rules](../docs/language.md) define the boundaries.

## Alternatives and rationale

Character counts would need conversion before slicing. Fixed-width offsets
would require a source size limit. Dropping trivia loses adjacency information.
Grouping emoji into invalid identifiers requires another classification rule
and can hide a valid identifier. Validating values during scanning would
couple recovery to type and escape rules.

## Consequences

Consumers accumulate lengths and must validate literal text before use.
Offsets grow on 64-bit hosts. A single displayed symbol may span several tokens.

## Implementation and references

[M1](../TODO.md) covers the [cursor](../compiler/cerdec_lexer/src/lib.rs)
and [tests](../compiler/cerdec_lexer/src/tests.rs). Parser diagnostics remain pending.
