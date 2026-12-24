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

Use one attribute per bracket pair after the complete function signature.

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

```text
error: integer overflow cannot be ruled out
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
