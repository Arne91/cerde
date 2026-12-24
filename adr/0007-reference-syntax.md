# 0007. C-style safe reference types and explicit mutable borrows

- Status: Accepted
- Date: 2026-12-24

## Context

Early examples in [issue #2](https://github.com/Arne91/cerde/issues/2)
used prefix `&T` for reference types. Decision 6a selects a C-like
declaration while keeping writable borrows explicit at the call site.
The language needs to distinguish changing a value through a reference
from assigning a different reference to a variable.

## Decision

Write `T*` for a safe read-only reference and `mut T*` for a safe
writable reference. The star belongs to the type. In an expression,
`*r` accesses the referenced value. All safe references are non-null,
subject to static lifetime checking and unavailable for pointer arithmetic.

Create a read-only borrow with `&value` and a writable borrow of mutable
storage with `&mut value`. The expected type cannot implicitly strengthen
the permission. A `mut` after the star permits reassignment of the
reference variable. Without it, the binding is fixed.

```cerde
void reset(mut int* target) {
    *target = 0;
}

int example() {
    mut int value = 42;
    reset(&mut value);
    int* reader = &value;
    return *reader;
}
```

In this example, `reset(&value)` is invalid because the borrow is
read-only. Given `int fixed = 42;`, `reset(&mut fixed)` is invalid
because the storage is immutable.

## Alternatives and rationale

Prefix `&T` and `&mut T` mirror borrow expressions but depart from
C-style declarations. Writing `T*mut` for a writable target would put
the qualifier on the binding side of the star. Inferring write access
from the parameter type would hide it at a call such as `reset(&value)`.
The selected syntax keeps the two permissions distinct.

## Consequences

The parser must distinguish a star in a type from dereference and
multiplication in expressions. The lexer already emits the required
tokens. A raw C pointer has different validity requirements, discussed
in [ADR 0006](0006-raw-pointers.md). This decision covers spelling and
access permissions. [ADR 0005](0005-named-lifetime-bindings.md)
records the access rules in decision 6b and borrow duration in decision 6c.

## Implementation and references

The [language specification](../docs/language.md#safe-reference-syntax)
records the syntax. Compiler support is pending. [M2, M3 and M6](../TODO.md)
cover parsing, type checking and ownership analysis respectively.
