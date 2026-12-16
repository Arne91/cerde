# 0002. Balance nested block comments

- Status: Accepted
- Date: 2026-12-16

## Context

Closing a comment at the first `*/` exposes code when a developer wraps
a region containing an existing block comment.

## Decision

Count paired delimiters iteratively. Emit one token for the entire region,
marked unterminated if any opening delimiter remains at EOF.

## Alternatives and rationale

The first-closer rule is simpler but prevents wrapping such regions.
Recursive scanning would consume stack space proportional to nesting depth.

## Consequences

Scanning uses constant extra space. A literal `/*` inside a comment now
requires a matching closer, even inside text that looks like a string.

## Implementation and references

See the [M1](../TODO.md) [lexer](../compiler/cerdec_lexer/src/lib.rs),
[tests](../compiler/cerdec_lexer/src/tests.rs) and [rules](../docs/language.md).
