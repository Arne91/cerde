# Cerde lexical rules

Source is UTF-8. Tokens cover the entire input in order. Lengths and
literal suffix offsets count bytes from each token's start. An absent suffix
starts at the end. Only the cursor emits a zero-length EOF token.

## Whitespace and comments

Each run of Unicode Pattern_White_Space (U+0009 through U+000D, U+0020,
U+0085, U+200E, U+200F, U+2028 and U+2029) forms one token.
LF, CR and CRLF end lines. Other whitespace does not end a line.
A line comment begins with `//` and stops before the line ending or at EOF.
Block comments nest. Each `/*` opens a level and each `*/` closes one,
even within quoted text inside a comment. The outer comment and its contents
form one token. At EOF any open level makes that token unterminated
(`terminated: false`).

~~~cerde
/* outer /* inner */ still outer */ int x = 1;
/* outer /* inner */ // missing outer closer
~~~

## Names and punctuation

Identifiers start with underscore or Unicode XID_Start and continue with
XID_Continue, using the compiler's locked unicode-ident version. For example,
`_2` and `café` are names. `2x` is a number with a suffix. There is no emoji
exception. In `x🙂`, the face is a separate unknown scalar. Keywords such as
`mut` remain identifiers until parsing.

Each character below forms one token. The parser recognizes combinations
such as `::` only when adjacent. Each otherwise unrecognized scalar is
one unknown token.

~~~text
; , . ( ) { } [ ] : = < > - + & | * / ^ % @ # ~ ? $ !
~~~

For example, `!=` produces `Bang` followed by `Eq`. Contract predicates use the
operators defined below. General expression grammar remains open.

## Numbers

Integers use ASCII decimal digits or a lowercase prefix (`0b` binary,
`0o` octal, `0x` hexadecimal with either case for A through F).
Every digit run requires at least one digit. A single underscore may
separate two digits in the same run. Decimal floats require a decimal
integer part and a fraction or exponent. A fraction begins with a dot
immediately followed by a decimal digit. An exponent begins with `e` or
`E`, an optional sign and decimal digits. A leading sign is separate.
No suffix is legal in this initial subset.

~~~cerde
int n = 0xCA_FE; // valid
1.25e-2          // valid float
0b102 0x 1__2 1e+ 12u8 // invalid numbers
1.x              // integer, dot, name
~~~

For recovery, digit runs consume all ASCII decimal digits and underscores,
even misplaced ones, plus hexadecimal letters in base 16. A decimal
exponent marker always takes priority over a suffix. An immediately
following identifier is retained as a numeric suffix. A prefixed integer
with no digit valid in its base sets `empty_int`. A missing exponent digit
sets `empty_exponent`. Later validation must check the spelling, including
digit ranges, separators and suffixes, even when both flags are clear.

## Strings and characters

Double quotes enclose strings. Single quotes enclose exactly one Unicode
scalar after escape decoding. Only `\\`, `\"`, `\'`, `\n`, `\r`, `\t` and
`\0` are allowed escapes. Quoted tokens never absorb suffixes.
The scanner consumes a backslash and the next scalar together unless
at a line ending or EOF. Either boundary ends an unfinished token with
`terminated: false` and leaves any line ending for whitespace scanning.
Later validation checks escapes and character count.

~~~cerde
"hello\n" 'é' '\'' // valid
'' 'ab' "\q"       // invalid
"unfinished
int next = 1;      // scanning resumes here
~~~

# Function contracts and integer safety

[ADR 0004](../adr/0004-function-contracts.md) adopts the following rules
for the initial subset. Compiler support is pending in
[issue #4](https://github.com/Arne91/cerde/issues/4). The examples assume
that `u8` holds 0 through 255 and that adding 1 to a byte produces a
checked byte result. General literal typing and promotions remain open.

Contracts are optional. Use one bracketed attribute per clause. Every
ordinary integer operation must be proved safe at compile time, including
in functions without contracts. Types, constants, local guards and declared
preconditions can supply the proof. Reject an unproved operation. The
compiler never silently inserts a trap as a substitute for this proof.
Explicit clauses also require proof.

## Contract syntax and scope

For contracted functions, use one attribute per bracket pair after the
complete function signature. [Return bindings](#return-bindings) use
the same position with a separate grammar.

```ebnf
definition = signature, { attribute }, block ;
attribute  = "[[", clause, "(", predicate, ")", "]]" ;
clause     = "requires" | "ensures" ;
```

Here `signature` ends at the closing parameter parenthesis. Each double
bracket and each multi-character operator must use adjacent characters.
For example, `= =` cannot stand for `==`. Permit whitespace and comments
between tokens otherwise. Reject unknown attributes and malformed pairs such as
`[ [requires(n < 255)] ]`. Recognize attribute names only in this position.
Accept either clause order. Write `requires` before `ensures` by convention.
Conjoin repeated clauses of the same kind. A comma between predicates in
one clause is invalid.

Restrict contracts to direct calls to internal Cerde functions with a single
definition in the same compilation unit. Reject contracts on prototypes,
entry points, imports and exports. Reject separate declarations or indirect
uses of a contracted function, including taking its address. Initially reject
call cycles involving contracted functions to avoid circular proof assumptions.
Other functions, including `main`, may call them directly.

```cerde
u8 increment(u8 n)
    [[requires(n < 255)]]
    [[ensures(result == n + 1)]]
{
    return n + 1;
}

u8 guarded(u8 n) {
    if (n < 255) {
        return increment(n); // accepted: the branch establishes the precondition
    }
    return n;
}

int main() {
    u8 value = increment(41); // accepted: 41 satisfies the precondition
    return 0;
}
```

The guard in `guarded` establishes the precondition. Without the guard,
the following call fails verification.

```cerde
u8 unguarded(u8 n) {
    return increment(n); // rejected: the precondition is not established
}
```

### Combining preconditions

These are alternative definitions of the same function. The split form
lets a diagnostic point directly to the clause that failed.

```cerde
u8 increment_positive(u8 n)
    [[requires(n > 0)]]
    [[requires(n < 255)]]
    [[ensures(result == n + 1)]]
{
    return n + 1;
}
```

The equivalent single precondition uses logical AND.

```cerde
u8 increment_positive(u8 n)
    [[requires(n > 0 && n < 255)]]
    [[ensures(result == n + 1)]]
{
    return n + 1;
}
```

Both accept inputs 1 through 254. Passing 0 violates the lower bound.
Passing 255 violates the upper bound. Only the upper bound is needed
to prove the addition safe. The lower bound expresses an extra API rule.

## Contract expressions

Contracted functions take integer or boolean parameters by value and
return an integer or boolean. Both kinds of clause refer to parameter
values at function entry. Only postconditions can use the contextual name
`result` for the value returned normally. Reject a parameter named `result`
in a contracted function.

Clauses cannot access mutable state, globals or pointers, call functions,
use `old`, or contain loops, floats, casts, division, remainder, indexing
or user-defined operators. Function bodies may use ordinary operations
subject to the proof rules below.

Contract expressions are side-effect-free booleans built from integer and
boolean literals, the permitted names, parentheses, comparisons, `!`, `&&`,
`||`, and integer `+`, `-`, `*`. Contract arithmetic and comparison use
unbounded mathematical integers, including for literals. There is no
machine overflow or implicit narrowing in a clause. The boolean operators
`&&` and `||` short-circuit from left to right. Equality compares two
integers or two booleans.
Mixed boolean/integer uses are rejected. Because this subset excludes
partial operations, every well-typed expression is defined. Later extensions
must prove definedness on every evaluated path, including short-circuit paths.
Use C precedence from highest to lowest with prefix `!` and unary `-`,
then `*`, additive `+` and `-`, integer relations (`<`, `<=`, `>`, `>=`),
equality (`==`, `!=`), `&&`, and finally `||`. Binary operators associate
to the left. Boolean literals are `true` and `false`.
The example's `n + 1` is mathematical in the postcondition but is an ordinary
checked operation in the body.

## Proof obligations and execution

- At each reachable Cerde call, prove every precondition after argument
  evaluation using facts valid at that point. An unproved or disproved
  precondition rejects the call, with the call site and failed clause identified.
- Verify the body under its preconditions. At each reachable normal return,
  prove each postcondition with `result` bound to the returned value. A trap,
  divergence or other non-normal exit does not establish a postcondition and
  the contract promises neither termination nor absence of traps.
- A caller may use a postcondition only after a normal return from a verified
  implementation, substituting the evaluated argument values and return value.
  Unresolved or mismatched declarations supply no facts.
- Contracts cannot be used to establish ownership, lifetime or aliasing. Those
  remain independent static checks. Mutations invalidate facts about changed
  values. Joins keep only facts true on all incoming paths. Unknown effects
  conservatively invalidate affected facts.
- Distinguish a proved violation from a missing proof. Unsupported reasoning
  about a valid expression yields an unknown result. Reject both outcomes
  for required proofs. Never use an unproved obligation as a fact.

## Checked integer operations

Check signed and unsigned arithmetic for overflow, integer division and
remainder for zero divisors and unrepresentable results, and explicit
narrowing for representability. Reject implicit lossy conversions.
Wrapping and saturation require explicit operations with separately
defined semantics. The same rules apply in debug and optimized builds.

| Integer safety at a reachable operation | With or without a function contract |
| --- | --- |
| Proved safe | Accept and omit redundant checks |
| Definite failure | Reject and identify the violation |
| Unproved, including exhausted analysis budget | Reject and explain the missing proof |

Prove safety for each intermediate result using facts available before the
operation. A postcondition being checked cannot justify the body. The caller
proves every precondition, even if the caller has no contract of its own.
Check each body for its full permitted input range independently of inlining
or known call sites. Calling the next function only with 41 cannot make
this definition valid.

```cerde
u8 unguarded_increment(u8 n) {
    return n + 1; // Error, n could be 255.
}
```

Without a contract, the programmer can handle the boundary locally.
This version deliberately leaves 255 unchanged. The branch runs at runtime
and establishes the bound needed to verify the addition at compile time.

```cerde
u8 guarded_increment(u8 n) {
    if (n < 255) {
        return n + 1;
    }
    return n;
}
```

The same safety rule applies to argument expressions in the caller and to
each Cerde callee independently. Indexing and other non-arithmetic operations
require separate safety rules. Foreign declarations supply no proof facts.

## Verification and diagnostics

Before optimization, analyze constants and ranges, simple symbolic
relationships, both branches of a condition, short-circuit evaluation,
mutations, entry requirements and verified return guarantees. The
[verification matrix](contracts.md#verification-matrix) illustrates the
minimum cases. Skip proof obligations only on paths proved unreachable.
Still check names and types on those paths. Facts used across a loop
must hold on entry and every back edge.

Use a documented, deterministic work limit per function independent of
elapsed time and optimization level. Reject outstanding obligations when
the limit is reached and report exhaustion. The baseline requires no
external solver.

Distinguish a definite violation at a reachable site from a missing proof.
A range containing both valid and invalid inputs is insufficient to claim
a definite failure. Report the operation, call or return span and point to
the relevant clause if one exists. Include known bounds or the analysis
limit and a relevant remedy.

For example, consider this rejected definition in `example.cerde`.

```cerde
u8 increment(u8 n) {
    return n + 1;
}
```

The diagnostic explains the missing bound and offers both remedies.
The example uses a provisional code from the
[compiler diagnostic policy](../adr/0008-compiler-diagnostics.md).

```text
error[E0401]: integer overflow cannot be ruled out
  --> example.cerde:2:12

2 |     return n + 1;
  |            ^^^^^

  n may have a value between 0 and 255.
  The result may exceed the maximum value of u8.

help: guard the operation with 'if (n < 255)'
help: or add '[[requires(n < 255)]]'
```

Warn by default when the conjunction of preconditions is provably
unsatisfiable, including contradictions with parameter types. Point to the
conflicting clauses. Suppressing this warning never permits an unproved call.

# Safe reference syntax

[ADR 0007](../adr/0007-reference-syntax.md) defines the spelling of safe
references. Compiler support is pending. A reference is non-null and
permits no pointer arithmetic. Use `&` to borrow for reading, `&mut` to
borrow for writing and `*` in an expression to access the borrowed value.

The following declarations are independent and assume `mut int value = 42;`.

| Declaration | Write through `*r` | Reassign `r` |
| --- | --- | --- |
| `int* r = &value;` | No | No |
| `mut int* r = &mut value;` | Yes | No |
| `int* mut r = &value;` | No | Yes |
| `mut int* mut r = &mut value;` | Yes | Yes |

In a reference type, `mut` before the referenced type permits writes
through the reference. After the star, `mut` permits rebinding. A
read-only borrow can refer to immutable or mutable storage. A mutable
borrow requires mutable storage. A read-only reference cannot be
implicitly or explicitly upgraded to a writable one.

```cerde
void reset(mut int* target) {
    *target = 0;
}

mut int value = 42;
reset(&mut value); // Accepted.
reset(&value);     // Rejected. The argument permits only reading.
```

## Return bindings

For a function returning a reference or a value capable of containing
references, determine the possible sources from the signature. Count
direct reference parameters, ignoring parameters passed by value.

| Direct reference parameters | Required binding |
| --- | --- |
| None | Reject the signature. There is no eligible source. |
| One | Infer that parameter. Naming it explicitly is also valid. |
| Several | Require one explicit binding, even if the body uses only one source. |

```ebnf
reference_result_definition = signature, [ binding ], block ;
binding = "[[", "bound_to", "(", name, { ",", name }, ")", "]]" ;
```

Place the binding after the closing parameter parenthesis and before
the body. The two characters of each double bracket must be adjacent.
`bound_to` is an ordinary identifier outside attribute position. List
one or more distinct direct reference parameters that can supply a
returned reference. Reject repeated attributes, empty lists, trailing
commas, duplicate or unknown names, value parameters and field paths.
Local borrows need no annotation.

On every reachable return, prove that each possible origin belongs to
the inferred or declared set and remains valid for the promised lifetime.
A binding cannot extend a lifetime or grant stronger access. At a call,
intersect the valid lifetimes of **all** listed arguments, even if a
constant selects a branch or the body is visible. Check these rules
statically without runtime lifetime tracking.

```cerde
int* identity(int* a) {
    return a; // Inferred source is a.
}

int* first(int* a, int* b) [[bound_to(a)]] {
    return a;
}

int* select(bool condition, int* a, int* b) [[bound_to(a, b)]] {
    if (condition) {
        return a;
    }
    return b;
}

int* keep(int* a) {
    int local = 42;
    return first(a, &local); // Accepted. Only a supplies the result.
}

int* escape(int* a) {
    int local = 42;
    return select(true, a, &local); // Rejected. local expires on return.
}
```

## References in structs and enums

Infer dependencies per instance from stored references, including nested
values. A struct has one common lifetime, the intersection of all its
source lifetimes. Extracting a reference from one field retains the
constraints of the entire instance. A permitted copy or move preserves
dependencies and cannot extend validity or duplicate exclusive access.

```cerde
struct Pair {
    int* left;
    int* right;
};

Pair pair(int* a, int* b) [[bound_to(a, b)]] {
    return Pair { left: a, right: b };
}

int* invalid_projection(int* a) {
    int local = 42;
    Pair p = pair(a, &local);
    return p.left; // Rejected. Both fields share the shorter lifetime.
}
```

For a directly constructed enum, use only the active variant. A variant
without stored references contributes no dependency. If the variant is
unknown, retain all possible origins across reachable alternatives and
intersect their lifetimes. At a function boundary, apply the return
binding to the entire result, including variants without references.

```cerde
enum Lookup {
    Missing,
    Found {
        int* value;
    }
};

Lookup find(bool found, int* source) {
    if (found) {
        return Lookup::Found { value: source };
    }
    return Lookup::Missing;
}

Lookup invalid_lookup(int* source) {
    int local = 42;
    return Lookup::Found { value: &local }; // Rejected. local cannot escape.
}
```

Directly constructing `Lookup::Missing` creates no borrow.
`find(false, &value)` still ties its result to `value`.

## Shared and exclusive access

While either kind of borrow is active, reject moves or destruction of
the borrowed storage. A shared borrow allows shared and direct reads
but forbids writes and exclusive borrows of overlapping storage.
While a mutable borrow is active, only the exclusive reference
may access that storage. Reject direct owner access and competing
borrows. These restrictions apply to every possible source of a returned
borrow. Copying, moving or rebinding must never create two active
exclusive permissions for overlapping storage.

Permit simultaneous accesses involving a writer only when the compiler
proves that the storage regions are disjoint. A whole object overlaps its
fields. Distinct non-overlapping fields can be borrowed separately.

```cerde
struct Point {
    int x;
    int y;
};

mut Point point = Point { x: 10, y: 20 };
mut int* x = &mut point.x;
mut int* y = &mut point.y;
*x = 100;
*y = 200;
```

This separation concerns the fields themselves. Two reference fields
can still point to the same storage. Reject a possible conflict when
independence cannot be proved. Check all arguments during evaluation
and through the call, including those omitted from the return binding.

```cerde
mut int* first_mut(mut int* a, mut int* b) [[bound_to(a)]] {
    return a;
}

mut int value = 42;
first_mut(&mut value, &mut value); // Rejected. Both arguments need exclusive access.
```

## Borrow duration

A named borrow remains active until its declaring block ends, even
after its last use. Neither passing the reference to a function nor
rebinding its variable releases the original borrow early. An inner
block can delimit the borrow explicitly.

A temporary borrow created directly for a call starts when its argument
is evaluated and lasts through the call. Release it on return only if
it cannot escape. A reference returned or stored directly or through an
aggregate retains the required source borrows for its destination's
lifetime. Retain possible dependencies when control flow joins. Reject
an escape unless the sources remain valid. Account for cleanup on every
block exit. Ending a borrow does not end the owner's lifetime.

```cerde
mut int value = 42;
reset(&mut value);
value = 10; // Accepted. The temporary borrow ended on return.
{
    mut int* writer = &mut value;
    *writer = 20;
    // Direct access to value would still conflict here.
}
value = 30; // Accepted. The named borrow ended at the closing brace.
```

After `int* r = first(&a, &b);` only `a` stays borrowed through `r`.
After `int* r = select(true, &a, &b);` both do. A non-escaping borrow
local to a loop iteration ends on exit from its block, including on
`break` and `continue`. Automatic release after the last use
(non-lexical lifetimes) is deferred.

## Interaction with contracts

The initial function contract subset still excludes reference signatures.
Check permissions independently of `requires`, `ensures` and `result`.
After a possible write through an alias, discard facts about affected
storage before checking later obligations. A verified postcondition
continues to describe the original argument values and result.
See the [example with a write through a reference](../adr/0005-named-lifetime-bindings.md#interaction-with-function-contracts).

## Lifetime diagnostics

Reject both definite violations and missing safety proofs at compile
time. Distinguish a known conflict from an inability to prove disjointness.
Identify the failing expression and label relevant declarations, bindings
or earlier borrows. Follow [ADR 0008](../adr/0008-compiler-diagnostics.md#lifetime-diagnostic-examples)
for codes and conditional remedies. The [verification matrix](lifetimes.md#verification-matrix)
covers the accepted rules in [ADR 0005](../adr/0005-named-lifetime-bindings.md).
