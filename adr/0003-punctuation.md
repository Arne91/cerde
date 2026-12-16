# 0003. Recognize six additional punctuation tokens

- Status: Accepted
- Date: 2026-12-16

## Context

The initial lexer emits the same unknown token for several ASCII symbols
that a parser may need to distinguish.

## Decision

Give `@`, `#`, `~`, `?`, `$` and `!` individual token kinds. Their grammar
and operator meanings remain open.

## Alternatives and rationale

Keeping them unknown would force later consumers to inspect source text
to distinguish these symbols. Combining operators now would preempt grammar
decisions and depart from [ADR 0001](0001-lossless-lexer.md).

## Consequences

Exhaustive matches must cover six new variants. Token lengths stay unchanged.

## Implementation and references

See the [M1](../TODO.md) [lexer](../compiler/cerdec_lexer/src/lib.rs),
[tests](../compiler/cerdec_lexer/src/tests.rs) and [rules](../docs/language.md).
