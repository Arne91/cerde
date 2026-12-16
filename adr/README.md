# Architecture decision records

An ADR records a significant decision and gives a future reader enough context to understand why Cerde works the way it does. Examples include choosing how Cerde binds to LLVM, deciding how token offsets are represented across compiler stages, or defining what happens when an owned value moves.

- Use one file per decision, named `NNNN-short-title.md`. Choose the next available number. Record dates as `YYYY-MM-DD`.
- Start with status `Proposed`. Mark it `Accepted` once the decision is made, and link to the implementation when it lands. Record discarded proposals as `Rejected` if they were already discussed in the repository.
- If a later decision replaces an accepted one, write a new ADR, mark the old one `Superseded`, and link the two records. Keep the original rationale available.
- Link to the relevant milestone, specification, PR, or commit when available. Describe current implementation progress in the implementation section, even when the decision itself is already accepted.

## Template

```markdown
# NNNN. Decision title

- Status: Proposed
- Date: YYYY-MM-DD

## Context

What needed to be decided? What constraints, goals, or prior decisions mattered?

## Decision

What did we choose? What behavior or interface does this establish?

## Alternatives and rationale

Which alternatives did we consider? Why did we choose this option?

## Consequences

What becomes easier or harder? What tradeoffs, compatibility effects,
or follow-up work should someone know about?

## Implementation and references

Explain what changed and where. Link to the milestone, specification,
and implementation PR or commit as available. List any work still pending.
```
