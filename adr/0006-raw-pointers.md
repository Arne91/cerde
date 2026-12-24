# 0006. Raw pointers for C interoperability

- Status: Proposed
- Date: 2026-12-24

## Context

C interfaces may return a null pointer, retain an address or invalidate
storage on a later call. A [safe Cerde reference](0007-reference-syntax.md)
requires a valid target for every permitted use. A C pointer type alone
cannot establish that guarantee.

## Decision

Propose a separate family of raw pointer types for the C boundary in M7.
Use the target C ABI representation and calling convention for supported
pointee types. A raw pointer carries no hidden lifetime or ownership data.
It may be null. A raw pointer by itself grants no guarantee of validity,
exclusive access or responsibility for freeing storage.

| C declaration | Proposed Cerde binding | Access through the pointer |
| --- | --- | --- |
| `const int *p` | `raw int* mut p` | Read only |
| `int *p` | `raw mut int* mut p` | Read or write |
| `int *const p` | `raw mut int* p` | Read or write, fixed binding |

These examples assume that the target maps Cerde `int` to C `int`.
The trailing `mut` controls reassignment of the local pointer variable.
It has no effect on the ABI. A writable pointer still requires storage
that permits the actual write.

### Example boundary

The following illustrative adapter copies one integer. Its caller must
guarantee that a non-null input points to a live, aligned, initialized
integer that can be read without conflicting access for the entire read.
The spelling of unsafe functions and blocks is provisional.

```cerde
unsafe int read_or_zero(raw int* p) {
    if (p == null) {
        return 0;
    }
    unsafe {
        return *p;
    }
}
```

Allow a null test without dereferencing. Require an explicit unsafe
boundary for raw dereferences and calls relying on unchecked foreign
promises. Reject implicit conversions between raw pointers and safe
references in either direction. In particular, checking for null alone
cannot establish a safe borrow.

```cerde
int* invalid(raw int* p) {
    return p; // Rejected. No valid reference lifetime has been established.
}
```

An adapter exposing a safe reference must establish the correct type,
alignment, initialized extent, validity for the full borrow, and compatible
access by every alias, including foreign code. A mutable reference also
requires writable storage and exclusive access. An address passed to C
must remain valid for every permitted use by C, including retained uses.
An unchecked foreign declaration or a raw address cannot serve as proof
for `bound_to`. Keep ownership transfer and deallocation explicit.

## Alternatives and rationale

Using `T*` for both categories would hide the trust boundary at a call
site. An optional safe reference can represent absence but still requires
validity in the present case. A separate `raw` qualifier preserves C-like
declarations while making the extra obligations visible.

## Consequences

Safe callers can use a checked adapter whose implementation discharges
the foreign obligations. Where they cannot be established, the adapter
must expose its preconditions to unsafe callers. Safe code may test a
raw pointer for null. A raw dereference requires an unsafe boundary.
Safe references permit no pointer arithmetic. Unsafe access does not
relax ordinary integer safety rules.

## Implementation and references

No compiler support exists. [M7](../TODO.md) must settle the supported
target and C type mappings, unsafe boundary syntax, explicit conversion
operations, provenance, pointer arithmetic, `void*`, retained pointers
and allocator pairing. Before acceptance, specify the trusted operations
and test a C round trip with null and live inputs, rejected unchecked
dereferences, and failed conversions from raw to safe references.
