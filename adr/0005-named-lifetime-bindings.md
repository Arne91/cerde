# 0005. Named lifetime bindings

- Status: Proposed
- Date: 2026-12-24

## Context

[Issue #2](https://github.com/Arne91/cerde/issues/2) asks how a caller can
tell which inputs a returned reference depends on by reading the signature.
The compiler must check the dependency statically. The spelling should fit
the attribute position used by [ADR 0004](0004-function-contracts.md).

## Decision

### 1. Function attribute syntax

The selected spelling is `[[bound_to(...)]]`. The overall lifetime design
remains under review.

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
&int first(&int a, &int b)
    [[bound_to(a)]]
{
    return a;
}

&int select(bool condition, &int a, &int b)
    [[bound_to(a, b)]]
{
    if (condition) {
        return a;
    }
    return b;
}
```

In `select`, the value parameter `condition` controls the branch but cannot
provide an `&int`. Reject `[[bound_to(condition)]]`. Also reject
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
&int identity(&int a) {
    return a;
}

&int example(&int a, int value) {
    return a;
}

&int explicit_identity(&int a) [[bound_to(a)]] {
    return a;
}
```

All three signatures bind the return to `a`. The following definitions
are rejected independently.

```cerde
&int ambiguous(&int a, &int b) {
    return a; // The signature needs an explicit binding.
}

&int invalid(&int a) {
    int local = 42;
    return &local; // The local expires on return. Adding bound_to(a) cannot fix this.
}

&int wrong_source(&int a, &int b) [[bound_to(a)]] {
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
&int choose(int index, &int a, &int b, &int c)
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
&int keep_first(&int a) {
    int local = 42;
    return first(a, &local); // Accepted. Only a constrains the result.
}

&int escape_selection(&int a) {
    int local = 42;
    return select(true, a, &local); // Rejected. The result also depends on local.
}
```

Allowing use while just one source remains valid could leave a dangling
reference if the other source supplied the result. A more precise rule
that relates a branch condition to a particular source is deferred.
Mutation and aliasing may further restrict use under decision 6.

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
    &string data;
};

View make_view(&string source) {
    return View { data: source };
}

View first_view(&string a, &string b) [[bound_to(a)]] {
    return View { data: a };
}

struct PersonView {
    &string firstname;
    &string lastname;
};

PersonView make_person_view(&string first, &string last)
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

Envelope invalid_view(&string source) {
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
&string get_firstname(&PersonView person)
    [[bound_to(person.firstname)]]
{
    return person.firstname;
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
    &string firstname [[bound_to(first)]];
    &string lastname  [[bound_to(last)]];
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
        &string value;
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
LookupResult find(bool found, &string source) {
    if (found) {
        return LookupResult::Found { value: source };
    }
    return LookupResult::NotFound;
}

LookupResult lookup(bool condition, &string a, &string b)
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
LookupResult invalid(&string source) {
    string local = "Hello, world!";
    return LookupResult::Found { value: &local }; // Rejected. The binding is to source.
}
```

Plan refinement after pattern matching as a later extension. Explicit
lifetime parameters remain an open alternative as in decision 4b.

### Remaining decisions

6. How do mutation, borrowing and aliasing constrain a binding?
7. Which diagnostics explain missing, ambiguous or invalid bindings?
8. Which subset should enter the language specification first?

## Alternatives and rationale

`bound_to` names a dependency between the returned reference and its
sources. `borrows` could also describe a temporary borrow inside the body.
`via` leaves the dependency implicit. `scope_of` and `valid_while` risk
suggesting that staying in scope alone guarantees validity.

## Consequences

Parameter names in a binding must be updated when parameters are renamed.
The parser can reuse the bracket tokens and attribute position. A binding
has its own name list grammar. The initial function contract subset still
excludes reference signatures, so combining a binding with `requires` or
`ensures` remains deferred.

## Implementation and references

The compiler does not yet implement bindings. [M6](../TODO.md) covers
ownership and lifetime analysis. Decisions 6 through 8 remain open.
