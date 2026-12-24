# 0004. Static function contracts and checked operations

- Status: Accepted
- Date: 2026-12-24

## Context

[Issue #3](https://github.com/Arne91/cerde/issues/3) asks for optional
function contracts and a practical hybrid of static and dynamic checking.
The language has lexical rules, but arithmetic, types, ownership and the C
ABI remain undecided. M5 plans typed control flow; M1–M4 must stay on track.
[Issue #2](https://github.com/Arne91/cerde/issues/2) proposes, but has not
settled, attribute syntax for reference origins.

## Decision

Adopt the initial [contract and integer safety rules](../docs/language.md#function-contracts-and-integer-safety).
Callers prove preconditions. Callees prove postconditions on normal return.
Contracts are optional. Use one `[[requires(...)]]` or `[[ensures(...)]]`
per clause after the signature. Repeated clauses of each kind are joined
by logical AND. Reject unproved clauses and unproved integer safety in
every function. A local guard can establish safety without a contract.
For example, the following function accepts every byte.

```cerde
u8 guarded_increment(u8 n) {
    if (n < 255) {
        return n + 1;
    }
    return n;
}
```

Removing the guard and returning `n + 1` unconditionally would require
excluding 255, for example with `[[requires(n < 255)]]`.

Start with direct calls to internal Cerde definitions in one compilation
unit, by-value integers and booleans, and no recursion through contracted
functions. This keeps every proof tied to an available implementation.

The [verification policy](../docs/language.md#verification-and-diagnostics)
requires reasoning about constants, ranges, branches, short-circuit logic,
simple symbolic relationships, assignments and verified contracts.
Reject both definite failures and missing proofs with distinct diagnostics.
Warn about provably contradictory preconditions. Apply deterministic analysis
limits independently of optimization. Exhaustion leaves a proof incomplete.
The baseline needs no external solver.

## Alternatives and rationale

Individual attributes match the placement proposed in #2 and make each
obligation easy to identify. Bare clauses would need another grammar rule.
Automatic runtime traps for uncertain integer operations would let an
unguarded increment compile and fail on 255. Requiring a proof makes
the programmer choose how to handle that input. This adds work when the
compiler cannot infer a sufficient bound. An SMT
solver from day one adds a dependency and trusted complexity before the typed
IR exists. A limited sound analysis with conservative rejection is a better
first experiment, with solver integration deferred. Intervals can show that
an increment fits in a byte. To prove its exact result, also retain symbolic
expressions over entry values. Use deterministic work limits so elapsed time
and optimization settings cannot determine acceptance.

## Consequences

Limited analysis rejects some correct programs and requires actionable
unknown-proof diagnostics. Contract semantics and runtime checks must be
consistent across optimization levels. Foreign calls need an explicit trust
boundary. Verification increases compiler complexity. LLVM and ownership
checking remain separate concerns. General integer types, promotions and
the behavior of other runtime checks need separate decisions.

## Implementation and references

The specification records the accepted rules. The compiler does not yet
implement them. [Issue #4](https://github.com/Arne91/cerde/issues/4) tracks
implementation using M5 typed control flow and the
[verification matrix](../docs/contracts.md#verification-matrix).
The [deferred work](../docs/contracts.md#deferred-work) includes stateful
contracts, loop annotations, recursive contracts, separate compilation,
C adapters and solver integration.
