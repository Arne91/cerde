# Verifying function contracts

The [language specification](language.md#function-contracts-and-integer-safety)
defines the accepted subset. [ADR 0004](../adr/0004-function-contracts.md)
records the rationale. [Issue #4](https://github.com/Arne91/cerde/issues/4)
tracks implementation. The examples below illustrate the intended behavior
of a future compiler.

## Hello world

A basic program needs no contract.

```cerde
int main() {
    println("Hello, world!");
    return 0;
}
```

Running this example requires a parser, a compiler and `println`.
M4 targets a smaller `return 42` example. M7 adds output.

## Examples and boundaries

The specification defines `increment`, `increment_positive`, `guarded`
and `guarded_increment`. These additional examples use the same assumptions.

The following definition is rejected even though its precondition is valid.

```cerde
u8 insufficient_bound(u8 n)
    [[requires(n > 0)]]
{
    return n + 1; // Error, 255 is still possible.
}
```

Add the upper bound as in `increment_positive`, or guard the operation
inside the function. The next function uses its guard to prove the addition
safe. Its `ensures` clause adds a separate obligation on both returns.

```cerde
u8 increment_if_possible(u8 n)
    [[ensures(result >= n)]]
{
    if (n < 255) {
        return n + 1;
    }
    return n;
}
```

### Relationship to lifetime attributes

[Issue #2](https://github.com/Arne91/cerde/issues/2) selects the following
spelling for the [lifetime design](../adr/0005-named-lifetime-bindings.md).

```cerde
int* first(int* a, int* b)
    [[bound_to(a)]]
{
    return a;
}
```

The [return binding](language.md#return-bindings) identifies the source
of the result. The initial contract subset excludes reference signatures,
so `requires` and `ensures` cannot accompany `bound_to`.

### Foreign calls

An exported entry callable from C cannot assume a C caller satisfied a Cerde
precondition. Initial contract-bearing functions therefore cannot be exported
or called via a foreign ABI. A later boundary design may use a checked wrapper
with a defined failure path; raw external declarations confer no proven
postcondition. Trusted adapters, their validation and the interface artifact
must be explicit before relaxing this restriction. No unchecked foreign promise
may justify omitting a safety check.

## Minimum analysis and limits

The verifier must handle constants, ranges, simple arithmetic relationships,
branch conditions, short-circuit logic, entry requirements, verified return
guarantees and changes to local values as illustrated in the verification
matrix. Run the same analysis before optimization in every build. The typed
control flow planned for M5 provides a basis for the following approach.

1. Start each function with the full ranges of its parameter types narrowed
   by its preconditions. Give each entry value a stable symbolic name.
   Evaluate arguments once and retain the actual values passed, even if a
   later argument changes a local. Check callees before using their summaries.
2. Propagate constants and intervals. Refine both the `if` and `else` paths.
   Check the right operand of `&&` assuming the left operand is true and
   the right operand of `||` assuming it is false. Skip an obligation only on a path
   proved impossible. Still check names and types in dead code. At a join,
   take the interval hull and keep equalities common to all incoming paths.
   Replace facts on assignment and discard facts invalidated by possible writes.
3. Preserve exact expressions such as `entry(n) + 1` through copies and
   value-preserving operations. For machine arithmetic use the mathematical
   expression only where the result is proved to fit.
   Substitute the returned expression for `result` and compare normalized
   terms. For loops, widen changing bounds and drop unstable equalities.
   Use loop facts for proofs only after checking that they hold on entry
   and every back edge.
4. Use a documented, deterministic work limit per function, measured in
   analysis steps independent of elapsed time or optimization level. When
   exhausted, discard incomplete proofs and classify outstanding obligations
   as unknown. Report exhaustion as the reason for a missing proof. The
   baseline requires no external solver. An optional SMT solver is a future
   extension. Verifying Cerde control flow leaves LLVM, the linker and
   hardware outside the proof.

### Worked proof

Assume `u8` ranges over 0 through 255 and adding the literal 1 in the
example computes a checked byte result. At entry to `increment`, the
precondition narrows `n` to 0 through 254. The sum lies in 1 through 255,
so the addition needs no overflow check. This interval alone would also
allow a constant return of 1. Keeping the exact term `entry(n) + 1` proves
the equality in `ensures`. On the true edge in `guarded`, the same bound
proves the call valid. The false edge returns 255 without a call.

### Example diagnostics

See the [source diagnostic](language.md#verification-and-diagnostics)
for an unguarded addition. The examples below refer to independent edits
of the functions in the specification and this guide.

```text
error at increment(255) — precondition violated
  requires(n < 255) in increment fails for n = 255.

error at increment(n) — precondition unproved
  requires(n < 255) in increment needs an upper bound of 254.
  The known range is 0..255. Guard the call or propagate the requirement.

error at return n — postcondition violated
  ensures(result == n + 1) in increment requires one more than the entry value.

error at n + 1 in insufficient_bound — byte addition may overflow
  requires(n > 0) allows 255. Guard the addition or add requires(n < 255).
```

## Comparison and recommendations

| Source | Useful idea and recommendation | Cost and limitation for Cerde |
| --- | --- | --- |
| [Rattle](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md) | Adapt explicit obligations and documented trust; defer invariants and termination. | More verification machinery and annotations; low-level assumptions require scrutiny, no C ABI guarantee follows. |
| [Rust borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html) | Adapt static ownership and alias checking, already planned for M6; compare origin annotations with issue #2. | Static analysis and possible annotations, normally no runtime borrow checks; C-like spelling alone does not establish safety at foreign boundaries. |
| [Verus](https://verus-lang.github.io/verus/guide/) | Learn from separate specifications and modular proofs; defer SMT and proof language. | Solver and specification complexity; static proofs add no runtime checks but depend on assumptions and trusted tooling. |
| [SPARK](https://docs.adacore.com/spark2014-docs/html/ug/en/source/subprogram_contracts.html) | Adapt caller/callee contracts and clear data-flow boundaries; defer richer contracts and loop invariants. | Verification and annotations cost; runtime assertion policy and foreign assumptions need explicit design. |

These are research comparisons, not claims that their semantics or memory
models transfer to Cerde. General dependent types, mandatory proof syntax and
a formally verified replacement for LLVM are not initial goals. Benefits to
code size and timing must be measured; no hard real-time guarantee is implied.

## Verification matrix

These cases specify expected behavior for the implementation. Unless stated
otherwise, `n` is an unconstrained byte. Each row is an independent case.

| Case | Expected outcome | Reason |
| --- | --- | --- |
| Hello world without clauses | Accept once output exists | Contracts are optional |
| Split and combined preconditions of `increment_positive` | Accept 1 and 254, reject 0 and 255 | Both spellings require both bounds |
| `insufficient_bound` with only `requires(n > 0)` | Reject | Cannot prove the addition safe for 255 |
| `increment_if_possible` with only `ensures` | Accept | The guard protects the addition and both returns meet the clause |
| Replace the guarded body above with `return n + 1;` | Reject | The postcondition cannot justify the addition |
| Exhaust the proof budget on arithmetic in a contracted body | Reject, unproved | A runtime check cannot replace the proof |
| `increment(41)` and `increment(254)` | Accept, return 42 and 255 | Both inputs satisfy the bound |
| `increment(255)` | Reject, violated | Constant argument fails the clause |
| `unguarded(n)` in the specification | Reject its body, unproved | The argument to `increment` could be 255 |
| Call under `if (n < 255)` or from a caller requiring `n < 255` | Accept | Branch or entry fact supplies the bound |
| Call `increment(n)` in the `else` branch of `if (n == 255)` | Accept | A byte unequal to 255 is at most 254 |
| `n < 255 && increment(n) > n` | Accept | The right side runs only below 255 |
| `n == 255 \|\| increment(n) > n` | Accept | The right side runs only when n differs from 255 |
| `n < 255 \|\| increment(n) > n` | Reject, violated | Only 255 reaches the call |
| Call after both branches rejoin without excluding 255 | Reject, unproved | A fact from only one branch cannot survive |
| Guard mutable `x < 255`, assign `x = 255`, then call `increment(x)` | Reject, violated on that path | The guard describes the old value |
| Replace the body of `increment` with `if (n == 0) { return 1; } return n + 1;` | Accept | Both returns establish the equality |
| Change the early return above to `return 0;` | Reject, violated | When n is zero the result must be 1 |
| Wrapper with the same clauses returns `increment(n)` | Accept | Substitute the verified summary on normal return |
| Exhaust proof budget for a postcondition | Reject, unproved | No complete proof on every normal return |
| `[[requires(n < 0)]]` on a byte | Warn at definition, reject reachable calls | No byte satisfies the requirement |
| `[[requires(n > 10)]] [[requires(n < 5)]]` | Warn at definition, reject reachable calls | The clauses cannot hold together |
| `result` in a precondition, conflicting parameter name or division in a clause | Reject before proof | Invalid name or excluded expression |
| `unguarded_increment` without clauses | Reject, unproved | Input 255 is possible even if all known calls pass 41 |
| `guarded_increment` without clauses | Accept, return 255 for both 254 and 255 | The addition executes only below 255 |
| No clauses, `u8` addition of constants 41 and 1 | Accept | The result fits without an explicit guard |
| Integer division by an unconstrained divisor without clauses | Reject | Zero cannot be excluded |
| Guaranteed evaluated checked byte addition of 255 and 1 | Reject | Definite overflow at a reachable site |
| Checked byte addition `n + 1` inside `if (n == 255)` | Reject | Input 255 reaches the addition and every execution there overflows |
| Same addition in a provably dead branch of ordinary code | No execution or overflow diagnostic | No evaluated operation, still type-check |
| Foreign declaration carrying `ensures` or exported contracted definition | Reject | Outside the initial trust boundary |

In debug and optimized builds compare acceptance, diagnostics and observable
results. Inspect emitted IR for the absence of a redundant overflow check in
`increment`. Exercise both branches of `guarded_increment` with dynamic inputs.
Preserve the guard or equivalent behavior. Reject `unguarded_increment`
before code generation in both builds.
Also test entry values after local mutation, short-circuiting, loop back
edges, specification arithmetic beyond machine bounds and calls after
unverified foreign input. Traps must have no normal successor carrying
postconditions. Retain independent ownership and lifetime negative tests.

## Lexer impact

The examples and operators need no lexer change. The lexer
already emits individual bracket, parenthesis and operator tokens, recognizes
names including `requires`, `ensures` and `result` as identifiers, and scans
the string literal in the hello-world example. The future parser must combine
adjacent punctuation for `[[`, `]]`, `==`, `&&` and `||` and interpret
contract names in context; semantic checking and proofs belong to later
stages. See [lexical rules](language.md#names-and-punctuation). A future
syntax decision could introduce new lexical requirements.

## Deferred work

- M3 and M5 must settle exact integer types, contextual literal typing,
  promotions and explicit conversion rules. Define APIs for fallible,
  wrapping and saturating arithmetic separately. Bounds checks, traps
  and cleanup also need their own rules.
- During implementation, define work units and budgets, additional loop
  reasoning and compatibility across compiler versions. Evaluate an optional
  SMT solver only if the baseline proves insufficient.
- Contracts over references or mutable state and `old(...)` require rules
  for effects, snapshots and aliasing. Apply the existing
  [borrow rules](language.md#interaction-with-contracts) independently.
- Defer loop invariants, recursive contracts and termination proofs.
  Separate compilation needs a verified link between an interface and the
  actual implementation. C wrappers need input validation and defined
  failure behavior before the boundary can be relaxed.
