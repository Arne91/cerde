# Verifying safe references and lifetimes

These are acceptance cases for the [language rules](language.md#safe-reference-syntax)
adopted in [ADR 0005](../adr/0005-named-lifetime-bindings.md).
[Issue #5](https://github.com/Arne91/cerde/issues/5) tracks implementation.
The examples describe expected behavior for a future checker.

## Worked example

```cerde
struct Point {
    int x;
    int y;
};

int* select(bool condition, int* a, int* b) [[bound_to(a, b)]] {
    if (condition) {
        return a;
    }
    return b;
}

void reset(mut int* target) {
    *target = 0;
}

int example() {
    mut Point point = Point { x: 10, y: 20 };
    {
        int* selected = select(true, &point.x, &point.y);
        int saved = *selected;
        // reset(&mut point.y) here would conflict with selected.
    }
    reset(&mut point.y);
    return point.y;
}
```

Accept this program and return zero from `example`. Both fields stay
borrowed until the inner block ends, even after reading `selected`.
Moving the call to `reset` inside that block must fail. After the block,
the temporary borrow for `reset` ends at the call boundary, allowing the
final read. If `select` instead declared only `bound_to(a)`, the checker
would have to reject its `return b;`, regardless of the arguments here.

## Verification matrix

Run each case independently. Use the definitions in the
[specification](language.md#return-bindings) unless stated otherwise.
Assume distinct mutable integer locals `a` and `b` at call sites.
For rejected cases, require a compile-time error for the specified reason.

| ID | Input or change | Expected result and reason |
| --- | --- | --- |
| L01 | `identity` with an extra by-value parameter, with or without `[[bound_to(a)]]` | Accept. There is one direct reference source. |
| L02 | Return a reference or reference-capable aggregate with no direct reference parameter | Reject. There is no eligible source, even for an always-empty variant. |
| L03 | Remove the binding from `first` | Reject. Two possible parameters require a choice in the signature. |
| L04 | Empty list, trailing comma, repeated attribute, duplicate name, split double bracket or misplaced binding | Reject each malformed declaration. |
| L05 | Bind `select` to `condition`, an unknown name or a field path | Reject each ineligible source. |
| L06 | Use `bound_to` as a local identifier | Accept. Recognition is contextual. |
| L07 | Return an unlisted parameter on one reachable path or a local on any reachable path | Reject each invalid return, including under an inferred binding. |
| L08 | Return `first(a, &local)` or `select(true, a, &local)` from the wrappers in the specification | Accept the first and reject the second. The latter requires both sources. |
| L09 | Bind a result to three parameters and let any one expire before use | Reject for each source position. Intersection includes every listed source. |
| L10 | Construct `Pair` with two valid sources and read a field within their common scope | Accept. Infer dependencies for this instance only. |
| L11 | Return `p.left` from `invalid_projection`. Repeat with `Pair p = Pair { left: a, right: &local };`. Also try returning a nested struct containing `&local`. | Reject all three. Projection and nesting preserve the common lifetime even with direct construction. |
| L12 | Directly construct `Lookup::Missing` or `Lookup::Found { value: &a }` | Accept both. Only the latter borrows `a`. |
| L13 | Join an empty variant with a variant containing a nested reference, then invalidate its source | Reject. A reachable alternative retains that dependency. |
| L14 | Store `find(false, &a)` and write `a` in the same block | Reject. The function binding still applies. |
| L15 | Copy or move a container where permitted, then let a source expire while the destination retains the reference | Reject. A transfer cannot extend validity or duplicate exclusive access. |
| L16 | Use each of the four [reference declarations](language.md#safe-reference-syntax) | Check write and rebinding permissions independently against the table. |
| L17 | Pass `&a` to `reset`, borrow immutable storage with `&mut` or return a writable reference from a read-only source | Reject each attempt to strengthen access. |
| L18 | Initialize a safe reference with null or perform pointer arithmetic on it | Reject both operations. |
| L19 | Read `a` through two shared references and the owner, then separately try `&mut a`, a write, a move or destruction | Accept the reads. Reject each conflict, including creation of an unused exclusive borrow. |
| L20 | Hold a mutable borrow and access its target | Accept access through that reference. Reject independent owner reads, writes, moves, destruction and competing borrows. |
| L21 | Mutably borrow `point.x` and `point.y` together, then borrow the whole point | Accept the disjoint field borrows. Reject the overlapping whole-object borrow. |
| L22 | Write through potentially overlapping aliases held in distinct fields | Reject if disjointness is unproved. Distinct fields alone give no proof about their targets. |
| L23 | Call `first_mut(&mut a, &mut a)` | Reject the second borrow during argument evaluation, even with a narrow return binding. |
| L24 | Reassign `mut int* mut r = &mut a;` to `&mut b` and write through `r` | Accept the write to `b`. Reject direct access to `a` until block exit, even after the last use of `r`. |
| L25 | Call `reset(&mut a)` twice, then read `a` | Accept. Neither temporary escapes. Passing a named reference instead preserves its block lifetime. |
| L26 | Store `first(&a, &b)`, then write each input independently | Accept the write to `b` only. With `select(true, &a, &b)` reject both writes. |
| L27 | Retain a temporary through a further call or nested aggregate in an outer block | Keep its borrow through the destination lifetime. Reject if a source expires earlier. |
| L28 | Exit a loop block normally, by `continue` or by `break` | Release non-escaping iteration borrows after applicable cleanup. Preserve escaping dependencies at joins and back edges. |
| L29 | Call `increment` again after [writing through a reference](../adr/0005-named-lifetime-bindings.md#interaction-with-function-contracts) | Reject a known violation or missing proof. Preserve unrelated facts. A fresh sufficient guard permits the call. |
| L30 | Combine `requires` or `ensures` with a reference signature, or rely on an integer proof to waive a conflicting borrow | Reject each. Contract scope and access checks are independent. |

## Compiler checks

- Check [E0601 through E0605](../adr/0008-compiler-diagnostics.md#lifetime-diagnostic-examples)
  against L03, L07, L19 and L17. Check primary and related spans,
  severity, cause and help. Compare L22 with L23 to distinguish missing
  evidence from a definite violation. Codes remain provisional until published.
- Exercise initialization, use after move and cleanup on normal and early
  exits once the ownership rules are specified. Require exactly one
  cleanup per live owned resource on each applicable path.
- Compare acceptance, diagnostics and observable results in debug and
  optimized builds. Inspect generated code for unintended runtime
  lifetime tracking. Optimization cannot shorten a borrow for acceptance.

## Deferred work

Plan independent field inference separately. Before allowing field paths
in bindings, distinguish a stored reference from a borrow of field storage.
Keep [explicit lifetime parameters](../adr/0005-named-lifetime-bindings.md#4b-lifetime-precision-for-structs)
as an open alternative. Other extensions include forwarding references from
by-value aggregates, static or global sources, condition-specific bindings,
variant refinement after matching, non-lexical lifetimes and `->` shorthand.

[Contracts on references](contracts.md#deferred-work) require effect and
alias rules. [Raw pointers and unsafe C boundaries](../adr/0006-raw-pointers.md)
remain a separate proposal.
