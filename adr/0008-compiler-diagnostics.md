# 0008. Compiler diagnostics

- Status: Accepted
- Date: 2026-12-24

## Context

[Issue #2](https://github.com/Arne91/cerde/issues/2) asks how to explain a
missing reference binding to a C programmer. A useful answer often needs
more than one source location. For example, a write can conflict with a
borrow several lines earlier. [ADR 0004](0004-function-contracts.md) also
requires the compiler to distinguish definite failures from missing proofs.
Both problems need a consistent diagnostic format across compiler stages.

## Decision

Emit English diagnostics. Give each error category a unique, documented
code and a concise title. Keep its meaning stable when wording changes.
For a source error, show the file, one-based line and column of the primary
span, then label the relevant source excerpts. Use secondary spans to
connect the error to its cause, including declarations in other files.
Preserve [UTF-8 byte spans](0001-lossless-lexer.md) internally and derive
display locations when rendering. Use the language's line ending rules.

Explain which rule failed in terms of the program's values and operations.
Offer a specific remedy only when the evidence supports it. A suggestion
must never change ownership, mutability, borrowing or lifetime rules
automatically. If several repairs are plausible, explain the choices or
ask the programmer to specify their intent.

Reject both a proven safety violation and a missing mandatory proof.
For the former, identify the conflict. For the latter, say what could
not be established and why, including a deterministic analysis limit
when applicable. For instance, if two writes might overlap, report that
disjointness could not be proved. Claim an actual overlap only when
established. Warnings such as contradictory preconditions cannot excuse
an unproved obligation.

### Error code ranges

Use the following initial allocation. Assign codes by the rule being
diagnosed, independent of which compiler stage discovers the problem.
Document each code with a failing example, an explanation and a remedy
before publishing it. The numbers below are provisional until published.

| Range | Area |
| --- | --- |
| E0001–E0099 | Lexical errors |
| E0100–E0199 | Parsing |
| E0200–E0299 | Name resolution |
| E0300–E0399 | Type checking |
| E0400–E0499 | Integer safety |
| E0500–E0599 | Ownership |
| E0600–E0699 | Lifetimes and borrowing |
| E0700–E0799 | Function contracts |
| E0800–E0899 | C interoperability |

### Lifetime diagnostic examples

Each example is independent. Locations count from the first line of the
snippet in `example.cerde`. The last two snippets illustrate local code
inside a block. The examples describe expected diagnostics for the
initial lifetime design.

#### E0601 · Ambiguous return reference

```cerde
int* first(int* a, int* b) {
    return a;
}
```

```text
error[E0601]: ambiguous return reference
  --> example.cerde:1:1

1 | int* first(int* a, int* b) {
  | ^^^^ return reference needs a binding
  |                 -       - possible sources
  |
  = The signature allows two sources, 'a' and 'b'.

help: if the result always comes from 'a', declare the source
    int* first(int* a, int* b) [[bound_to(a)]]
```

The signature must identify the sources even when the body suggests
one. If both are possible, list both in a single binding.

#### E0602 · Escaping local reference

```cerde
int* invalid() {
    int local = 42;

    return &local;
}
```

```text
error[E0602]: reference to a local value escapes
  --> example.cerde:4:12

2 |     int local = 42;
  |         ----- local value declared here
4 |     return &local;
  |            ^^^^^^
  |
  = 'local' is destroyed when the function returns.

help: return the value directly or borrow from a caller-owned value
```

This signature has no eligible source. When the escaping local is known,
prefer this explanation over suggesting a binding that cannot be valid.

#### E0603 · Declared source mismatch

```cerde
int* first(int* a, int* b)
    [[bound_to(a)]]
{
    return b;
}
```

```text
error[E0603]: return reference violates declared binding
  --> example.cerde:4:12

2 |     [[bound_to(a)]]
  |                - declared source
4 |     return b;
  |            ^ actual source
  |
  = The returned reference must originate from 'a'.

help: return 'a' if the declared binding is intended
```

#### E0604 · Conflicting access

```cerde
mut int value = 42;

int* reader = &value;
mut int* writer = &mut value;
```

```text
error[E0604]: conflicting access to 'value'
  --> example.cerde:4:19

3 | int* reader = &value;
  |               ------ shared borrow starts here
4 | mut int* writer = &mut value;
  |                   ^^^^^^^^^^ exclusive access requested
  |
  = The shared borrow remains active until the end of the current block.

help: put 'reader' and its uses in a nested block before borrowing for writing
```

The conflict remains even if the last read precedes the write. Moving
the last read alone does not shorten a block-scoped borrow.

#### E0605 · Mutable borrow of immutable storage

```cerde
int value = 42;

mut int* writer = &mut value;
```

```text
error[E0605]: cannot mutably borrow immutable value
  --> example.cerde:3:19

1 | int value = 42;
  |     ----- declared as immutable
3 | mut int* writer = &mut value;
  |                   ^^^^^^^^^^

help: declare 'value' as mutable if modification is intended
    mut int value = 42;
```

## Alternatives and rationale

Free-form messages are easy to produce but difficult to search after
wording changes. Codes alone require a lookup even for simple mistakes.
Pairing a code with labeled source spans and a short explanation lets a
developer act locally and find a longer explanation when needed.

## Consequences

Compiler stages must retain the origin of relevant facts and source spans.
Tests should check codes, severity, locations and meaning while allowing
wording improvements. Rendering tests should include UTF-8 identifiers,
tabs, different line endings, missing tokens and spans in different files.
Define display width and tab expansion before freezing renderer tests.

## Implementation and references

This decision establishes the policy.
[Issue #6](https://github.com/Arne91/cerde/issues/6) tracks compiler support.
[M2](../TODO.md) introduces parser diagnostics. M6 exercises the
[lifetime rules](0005-named-lifetime-bindings.md). The
[integer safety example](../docs/language.md#verification-and-diagnostics)
illustrates an unproved obligation. Plan `cerdec --explain E0604` as a
later command that looks up a code's explanation and examples without
compiling a source file.
