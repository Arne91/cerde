# 0005. Named lifetime bindings

- Status: Accepted
- Date: 2026-12-24

## Context

[Issue #2](https://github.com/Arne91/cerde/issues/2) asks how a caller can
tell which inputs a returned reference depends on by reading the signature.
The compiler must check the dependency statically. The spelling should fit
the attribute position used by [ADR 0004](0004-function-contracts.md).

## Decision

The examples use the [safe reference syntax](0007-reference-syntax.md)
selected in decision 6a.
`T*` permits reading, `mut T*` also permits writing, and `*r` accesses
the referenced value. Create these borrows with `&value` and `&mut value`.

### 1. Function attribute syntax

The selected spelling is `[[bound_to(...)]]`.

```ebnf
binding = "[[", "bound_to", "(", name, { ",", name }, ")", "]]" ;
```

- Place at most one binding after the complete function signature and
  before the body. The characters in each double bracket must be adjacent.
- List one or more distinct source parameter names, separated by commas.
  Reject an empty list, repeated attributes, duplicate names, unknown
  names and parameters that cannot supply the returned reference.
- Recognize `bound_to` in attribute position. It remains an ordinary
  identifier elsewhere.
- Check lifetimes at compile time. The annotation creates no runtime
  tracking and cannot make an invalid reference safe.

```cerde
int* first(int* a, int* b)
    [[bound_to(a)]]
{
    return a;
}

int* select(bool condition, int* a, int* b)
    [[bound_to(a, b)]]
{
    if (condition) {
        return a;
    }
    return b;
}
```

In `select`, the value parameter `condition` controls the branch but cannot
provide an `int*`. Reject `[[bound_to(condition)]]`. Also reject
`[[bound_to(a, a)]]`, `[[bound_to(missing)]]` and two attributes such as
`[[bound_to(a)]] [[bound_to(b)]]`. Decision 3 defines how the list in
`select` constrains the caller.

### 2. Signature-based lifetime elision

For a function returning a reference directly, count the direct reference
parameters in its signature. Additional value parameters do not count.

| Reference parameters | Rule for the returned reference |
| --- | --- |
| None | Reject the signature. Global and static sources are deferred. |
| Exactly one | Infer that parameter as the source. An explicit binding to it is also valid. |
| Two or more | Require an explicit binding, even if the body always returns the same parameter. |

The compiler checks every reachable return against the inferred or declared
binding. It must establish that the returned reference originates from an
allowed source and remains valid for the promised lifetime. A local
reference that stays within its scope needs no annotation and still
undergoes lifetime checking.

```cerde
int* identity(int* a) {
    return a;
}

int* example(int* a, int value) {
    return a;
}

int* explicit_identity(int* a) [[bound_to(a)]] {
    return a;
}
```

All three signatures bind the return to `a`. The following definitions
are rejected independently.

```cerde
int* ambiguous(int* a, int* b) {
    return a; // The signature needs an explicit binding.
}

int* invalid(int* a) {
    int local = 42;
    return &local; // The local expires on return. Adding bound_to(a) cannot fix this.
}

int* wrong_source(int* a, int* b) [[bound_to(a)]] {
    return b; // The declared source is a.
}
```

Deriving the binding from the signature keeps the common case concise.
Inferring it from the body could silently change a caller's obligations
when the implementation changes. Decision 4 extends this rule to struct
returns containing references.

### 3. Intersection of source lifetimes

The binding lists every possible source of a returned reference. At each
reachable return, the compiler must prove that every possible origin is
among the listed parameters and that the reference remains valid for the
promised lifetime. Returning any one of the listed sources is allowed.

At the call site, the guaranteed lifetime is the intersection of the valid
lifetimes of **all** listed arguments. Each must still be valid wherever
the result is used. This applies even when a constant argument selects a
known branch or the compiler can inspect the body. An extra eligible
source in the list can therefore restrict callers unnecessarily.

The same rule applies to any number of sources.

```cerde
int* choose(int index, int* a, int* b, int* c)
    [[bound_to(a, b, c)]]
{
    if (index == 0) {
        return a;
    }
    if (index == 1) {
        return b;
    }
    return c;
}
```

Omitting `c` from the binding would make the last return invalid. The
following independent examples use `first` and `select` from decision 1.
Both wrappers infer a binding to their only reference parameter, `a`.

```cerde
int* keep_first(int* a) {
    int local = 42;
    return first(a, &local); // Accepted. Only a constrains the result.
}

int* escape_selection(int* a) {
    int local = 42;
    return select(true, a, &local); // Rejected. The result also depends on local.
}
```

Allowing use while just one source remains valid could leave a dangling
reference if the other source supplied the result. A more precise rule
that relates a branch condition to a particular source is deferred.
Decision 6b defines conflicting accesses and decision 6c defines borrow duration.

### 4. Inferred lifetimes for structs

Declare reference fields without lifetime annotations. At construction,
track all possible sources of each stored reference, including those in
nested structs. Storing the result of `select` preserves both dependencies
from decision 3. Each instance has its own dependencies. Use of the whole
value requires all stored references to remain valid. Copying or moving
the value, when permitted, preserves those dependencies and cannot extend
their lifetimes.

```cerde
struct View {
    string* data;
};

View make_view(string* source) {
    return View { data: source };
}

View first_view(string* a, string* b) [[bound_to(a)]] {
    return View { data: a };
}

struct PersonView {
    string* firstname;
    string* lastname;
};

PersonView make_person_view(string* first, string* last)
    [[bound_to(first, last)]]
{
    return PersonView { firstname: first, lastname: last };
}
```

Apply decisions 2 and 3 when a function returns a struct containing
references. Infer the single direct reference parameter in `make_view`.
With multiple reference parameters, require a binding covering every
possible source of every returned reference field. In `first_view` only
`a` supplies the result. In `make_person_view` both sources constrain it.
The compiler checks every return, including nested construction.

```cerde
struct Envelope {
    View view;
};

Envelope invalid_view(string* source) {
    string local = "Hello, world!";
    return Envelope { view: View { data: &local } }; // Rejected.
}
```

The inferred binding to `source` cannot justify a reference to `local`.
The local expires at return, even though its reference is nested.

The original `struct View [[bound_to(source)]]` syntax is superseded.
A factory's parameter name has no scope in the type declaration.

### 4b. Lifetime precision for structs

**Initial scope (A).** Infer a common lifetime for each instance using
the intersection in decision 4. A reference obtained through a field
retains the instance's lifetime constraints. For example, extracting
`firstname` from a `PersonView` cannot discard the dependency on
`lastname`. The struct declaration needs no lifetime parameters.

**Planned extension (C).** Track field dependencies independently so a
reference extracted while the struct is valid could remain usable for
the lifetime of its own sources. The whole struct would still require
all sources to be valid. This example illustrates a possible future syntax.

```cerde
string* get_firstname(PersonView* person)
    [[bound_to(person.firstname)]]
{
    return (*person).firstname;
}
```

The initial grammar accepts only parameter names. Before adding field
paths, distinguish a reference stored in a field from a borrow of the
field's storage. Specify how callers learn each field's origins across
function boundaries. A combined `bound_to(first, last)` alone cannot tell
the caller which field uses which source. Retain the common lifetime
whenever that information is unavailable.

**Open alternative (B).** Revisit optional named lifetime parameters
only if inference and field paths cannot express a required relationship.
For example, a future declaration could introduce two type-local names.

```cerde
struct PersonView [[lifetime(first, last)]] {
    string* firstname [[bound_to(first)]];
    string* lastname  [[bound_to(last)]];
};
```

These names would have scope in the type declaration independently of
any factory. This alternative has no approved syntax or implementation
plan. Forwarding borrows from by-value aggregate parameters also remains
open. No annotation can extend a source's lifetime.

### 5. References in enum variants

Enum variants may contain references without annotations on the enum or
its fields. For direct construction, track the dependencies of the active
variant. A variant with no stored references contributes no lifetime
constraint. A variant with references requires all their possible sources
to remain valid, including references nested in structs or other enums.

```cerde
enum LookupResult {
    NotFound,
    Found {
        string* value;
    }
};

LookupResult missing = LookupResult::NotFound;
string text = "Hello, world!";
LookupResult hit = LookupResult::Found { value: &text };
```

Here `missing` is independent of `text`, while `hit` depends on it. If
the active variant is unknown, collect the possible sources across all
reachable alternatives and intersect their valid lifetimes. Joining a
`NotFound` path with a `Found` path retains the latter's dependencies.
Copying or moving a value, when permitted, cannot extend those lifetimes.

For functions returning an enum capable of storing references, apply
the signature rules from decisions 2 and 3. Check every reachable return.
At the call site, retain the entire inferred or declared binding even if
an argument suggests a particular variant.

```cerde
LookupResult find(bool found, string* source) {
    if (found) {
        return LookupResult::Found { value: source };
    }
    return LookupResult::NotFound;
}

LookupResult lookup(bool condition, string* a, string* b)
    [[bound_to(a, b)]]
{
    if (condition) {
        return LookupResult::Found { value: a };
    }
    return LookupResult::Found { value: b };
}
```

The result of `find(false, &text)` still depends on `text` through the
signature. The result of `lookup` depends on both sources. A returned
variant cannot hide an escaping local reference.

```cerde
LookupResult invalid(string* source) {
    string local = "Hello, world!";
    return LookupResult::Found { value: &local }; // Rejected. The binding is to source.
}
```

Plan refinement after pattern matching as a later extension. Explicit
lifetime parameters remain an open alternative as in decision 4b.

### 6a. Reference types and explicit mutable borrows

The star in a type denotes a safe, non-null reference. It grants no
pointer arithmetic or unchecked access. The position of `mut` distinguishes
permission to write through the reference from permission to reassign
the reference variable itself.

| Declaration | Write through `*r` | Reassign `r` |
| --- | --- | --- |
| `int* r = &value;` | No | No |
| `mut int* r = &mut value;` | Yes | No |
| `int* mut r = &value;` | No | Yes |
| `mut int* mut r = &mut value;` | Yes | Yes |

Each row is independent and assumes `mut int value = 42;`. The leading
`mut` qualifies the referenced value. The `mut` after the star qualifies
the binding. A plain value declaration such as `mut int value` still
declares a mutable integer.

```cerde
int read_value(int* value) {
    return *value;
}

void reset(mut int* value) {
    *value = 0;
}

int demo() {
    mut int value = 42;
    reset(&mut value);
    return read_value(&value);
}
```

Use `&` for a read-only borrow of immutable or mutable storage. Creating
a mutable borrow requires `&mut` and mutable storage. The expected type
never upgrades a read-only borrow. For example, `reset(&value)` is invalid
even when `value` is mutable. For `int fixed = 42;`, `reset(&mut fixed)`
is also invalid. Passing an existing reference of the required type is
distinct from creating a new borrow.

```cerde
mut int a = 10;
mut int b = 20;
mut int* mut writer = &mut a;
*writer = 100;
writer = &mut b;
*writer = 200;
```

The first write changes `a`. Reassignment changes which value the second
write targets. Without the second `mut`, assigning a new reference to
`writer` would fail. Each assignment must satisfy the lifetime rules.

```cerde
mut int* first_mut(mut int* a, mut int* b)
    [[bound_to(a)]]
{
    return a;
}
```

The binding rules apply to both kinds of reference. A lifetime binding
cannot grant write access to a read-only source. The [raw pointer
proposal](0006-raw-pointers.md) and a possible `->` shorthand remain
separate questions.

### 6b. Shared reads and exclusive writes

Check access to the underlying storage, including through aliases. For
each active borrow, apply the following rules to overlapping storage.

| Active borrow | Allowed | Rejected |
| --- | --- | --- |
| Shared (`T*`) | Reads by the owner and any number of shared readers | Writes, mutable borrows, moves and destruction of borrowed storage |
| Exclusive (`mut T*`) | Reads and writes through the exclusive reference | Independent access through the owner or another alias, competing borrows, moves and destruction of borrowed storage |

Reject conflicting accesses at compile time if disjointness cannot be
proved. Two shared reads need no such proof. Rebinding a variable or
copying a container must never duplicate exclusive access. A returned
reference preserves the corresponding borrow constraints for every
possible source in its binding. A call cannot use a narrow return binding
to excuse conflicts between its arguments.

```cerde
struct Point {
    int x;
    int y;
};

mut Point point = Point { x: 10, y: 20 };
mut int* a = &mut point.x;
mut int* b = &mut point.y;
*a = 100;
*b = 200;
```

The two integer fields occupy disjoint storage. Borrowing all of `point`
for writing would conflict with either field borrow. Distinct fields
holding references do not by themselves prove their targets disjoint.
Splitting access to fields does not relax the common lifetime from 4b.

```cerde
mut int value = 42;
int* reader = &value;
mut int* writer = &mut value; // Rejected. The shared borrow is still needed.
*writer = *reader;
```

Likewise, reject `first_mut(&mut value, &mut value)` even though only
the first parameter supplies the returned reference. Both arguments
require exclusive access during the call. A raw pointer or foreign
adapter must uphold the same restrictions when accessing borrowed
storage. The compiler cannot verify arbitrary foreign code.

#### Interaction with function contracts

Apply the independent checks from ADR 0004. A true `requires` clause
cannot grant access, and a verified `ensures` clause describes `result`
on normal return using the argument values at entry. Neither proves
that a mutable location still holds a previous value. The initial
contract subset excludes reference parameters and reference results.

```cerde
u8 increment(u8 n)
    [[requires(n < 255)]]
    [[ensures(result == n + 1)]]
{
    return n + 1;
}

void set_max(mut u8* target) {
    *target = 255;
}

u8 invalid_after_write() {
    mut u8 n = 41;
    u8 saved = increment(n);
    set_max(&mut n);
    return increment(n); // Rejected. The earlier bound no longer holds.
}
```

The verified result `saved` remains 42. The second call requires fresh
proof about `n`. A known write of 255 violates the precondition. If the
write effect is unknown, discard affected facts and reject the call as
unproved unless a new guard establishes the bound. Preserve facts about
unaffected values. The temporary exclusive borrow ends when `set_max`
returns. This restores access to `n` without restoring its old value.

### 6c. Block-scoped borrows and temporary call arguments

A named borrow stays active through the end of its declaring block,
even after its last read or write. A smaller block explicitly shortens
that scope. On each exit, account for cleanup that may use a reference.
Ending a borrow releases the access restriction. It does not destroy
the borrowed object.

Reassigning a reference variable does not release the previous borrow
early. In decision 6a, after `writer = &mut b`, writes through `writer`
target `b`, but direct access to `a` remains blocked until the end of
the block. Use separate inner blocks to release each borrow sooner.

```cerde
mut int value = 42;
{
    int* reader = &value;
    read_value(reader);
    // Writing value here would still conflict with reader.
}
value = 100; // Accepted. The inner block has ended.
```

A borrow created directly for a call lasts from evaluation of the argument
through the call. It ends on return if the compiler can prove it does
not escape. This includes checking for conflicts during evaluation of
other arguments. Passing an existing named reference does not shorten
its block lifetime.

```cerde
mut int value = 42;
read_value(&value);
reset(&mut value);
read_value(&value); // Accepted. Neither preceding call retained a borrow.
```

A returned or stored reference keeps the dependencies required by its
destination, including through nested structs, enum variants and further
calls. Follow the inferred or declared binding for each argument. At a
join, retain every dependency that may still be active. A borrow cannot
outlive its source. Reject an escape when validity cannot be established.

```cerde
mut int a = 1;
mut int b = 2;
{
    int* selected = first(&a, &b); // Only the borrow of a escapes.
    b = 3; // Accepted.
    read_value(selected);
    a = 4; // Rejected, even after the last read of selected.
}
```

In the same example, replacing `first(&a, &b)` with
`select(true, &a, &b)` also makes the write to `b` invalid. A temporary
argument does not bypass the intersection rule. Likewise, storing
`make_view(&text)` in a local `View` keeps `text` borrowed for the
binding's block. A loop-local borrow that does not escape ends on exit
from the iteration's block, including on `continue` and `break`.

**Deferred alternative.** Non-lexical lifetimes (NLL) could release a
borrow after its last necessary use on each control-flow path. This would
accept more programs and require reasoning about later uses, loop back
edges, escaped references and cleanup. For the initial subset, block
boundaries make release points visible and stable under later edits.
Optimization must preserve these acceptance rules.

### 7. Lifetime diagnostics

Follow the English diagnostic policy in [ADR 0008](0008-compiler-diagnostics.md).
Identify the failing expression, the relevant source declarations or
active borrows, and the reason for rejection. Distinguish a definite
violation from a missing proof. Both are compile-time errors. Offer
reliable remedies without changing the program's permissions automatically.

The [five example diagnostics](0008-compiler-diagnostics.md#lifetime-diagnostic-examples)
cover ambiguous return origins, escaping locals, mismatched bindings,
conflicting access and mutable borrows of immutable storage. In particular,
suggest a shorter block for a named borrow that blocks a later write.
Use the call boundary for a non-escaping temporary instead. Never suggest
an annotation to make a local value outlive its scope.

### 8. Scope of the first specification

Adopt decisions 1 through 7 together (option B). This includes binding
and elision, intersection at calls, common struct lifetimes, variant
dependencies, reference permissions, disjoint storage, block-scoped
borrows, the temporary argument exception and compile-time diagnostics.

Specifying only direct reference returns would leave callers without
rules for the same reference stored in a struct or enum. Specifying
access without duration would leave the first legal write ambiguous.
The compiler can implement these rules in stages against one
[verification matrix](../docs/lifetimes.md#verification-matrix).

Keep the [extensions](../docs/lifetimes.md#deferred-work) separate.
In particular, decision 4b adopts a common lifetime now, plans
field-specific inference and leaves explicit lifetime parameters open.

## Alternatives and rationale

`bound_to` names a dependency between the returned reference and its
sources. `borrows` could also describe a temporary borrow inside the body.
`via` leaves the dependency implicit. `scope_of` and `valid_while` risk
suggesting that staying in scope alone guarantees validity.

The star keeps declarations familiar to C programmers. Requiring `&mut`
when creating a mutable borrow makes that access visible at call sites.
Inferring it from a parameter type alone would hide the difference
between a read-only and a writable argument in the calling code.

## Consequences

Parameter names in a binding must be updated when parameters are renamed.
The parser can reuse the bracket tokens and attribute position. A binding
has its own name list grammar. The initial function contract subset still
excludes reference signatures, so combining a binding with `requires` or
`ensures` remains deferred.

## Implementation and references

The [language specification](../docs/language.md#safe-reference-syntax)
records the accepted rules. [Issue #5](https://github.com/Arne91/cerde/issues/5)
tracks compiler support for [M6](../TODO.md#m6--enforce-ownership-lifetimes-and-cleanup).
[Issue #6](https://github.com/Arne91/cerde/issues/6) tracks shared diagnostics.
