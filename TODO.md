# Cerde compiler milestones

Build `cerdec` into an LLVM-based compiler that turns Cerde source into native executables. The [README](README.md) describes the language goals. The milestones below define a first native compiler (M4) and an experimental release of a documented, memory-safe subset (M8).

## M0 · Build downloadable artifacts on tags — complete

- [x] Add a GitHub Actions workflow that runs on a tag push and generates `cerde-documentation.pdf` from the README and the language specification when present.
- [x] Configure an independent Linux x86_64 release build for the `cerdec` binary. Upload the executable in a tar archive so it retains its executable permission. Tags before the compiler crate exists still produce the PDF and report that the binary was skipped.
- [x] Download the PDF from the first successful [tagged build](https://github.com/Arne91/cerde/actions/runs/51585219571) (`test-m1-003`).

**Done when** a tag produces a downloadable PDF and the workflow has a build and upload path for the compiler crate. M4 verifies the first tag containing a working `cerdec` binary.

## M1 · Build and finish the lexer — complete

- [x] Restore the build of `cerdec_lexer`. Reconcile the token variants used by `advance_token` with `TokenKind`, make `/` fall back to `Slash` when it does not start a comment, and align the cursor's byte counts with `Token::len` and `suffix_start`.
- [x] Finish scanning integer, float, string, and character literals. Implement the missing scanning helpers and define token boundaries for malformed literals, including incomplete prefixes, exponents, and quoted literals.
- [x] Decide how to handle emoji in identifiers and resolve the current `is_emoji_char` calls. Document which Unicode characters can start or continue an identifier.
- [x] Replace the placeholder `add` test with lexer tests. Cover the README example, standalone `/`, comments and unterminated comments, valid and malformed literals, and UTF-8 byte offsets.
- [x] Record the initial lexical rules in `docs/language.md`, with accepted and rejected examples. Cover whitespace, line endings, identifiers, comments, punctuation, and literals.
- [x] Specify which bases, digit separators, suffixes, exponents, and escapes are legal. Decide how to represent invalid or unterminated literals so diagnostics can point to the source.
- [x] Decide where keywords are classified and how multi-character syntax such as `::` is recognized. Specify whether block comments can nest and what ends a line comment.
- [x] Add basic CI for formatting, compilation, and tests.
- [x] Verify the first successful [lexer run](https://github.com/Arne91/cerde/actions/runs/49896382789).

**Done when** CI passes and the lexer returns the expected token kinds for the README example with byte lengths that cover the full source.

## M2 · Parse a source file into an AST — current

- [ ] Specify the grammar for functions, blocks, typed declarations with optional `mut`, integer literals, assignments, calls, and `return`. Add operator precedence as expressions are introduced.
- [ ] Build the AST and parser. Carry source spans into the AST and report syntax errors at their source locations.
- [ ] Start [shared compiler diagnostics](https://github.com/Arne91/cerde/issues/6) with the parser. Follow [ADR 0008](adr/0008-compiler-diagnostics.md) for documented codes, primary and related spans and actionable explanations.
- [ ] Decide how the parser handles comments, whitespace, and invalid tokens from the lexer.

**Done when** the README's `int main()` example parses into the expected AST, and a missing delimiter produces a diagnostic with the corresponding source location.

## M3 · Resolve names and check types

- [ ] Resolve local variables and functions, define block scope, and check function signatures, arguments, and returns.
- [ ] Define the first integer and boolean types, the meaning of `int` on the first target, assignment compatibility, and which conversions require explicit syntax.
- [ ] Enforce immutable bindings by default and report invalid assignments, unknown names, and type mismatches with source spans.
- [ ] Expose the checked program to later stages with resolved names and types.

**Done when** the checker accepts `int main() { return 42; }`, accepts assignment to a compatible `mut` binding, and rejects the same assignment to an immutable binding.

## M4 · Produce the first native executable with LLVM

- [ ] Pick one host target and an LLVM integration for the Rust compiler. Record the supported LLVM version, how to install it, and which linker or linker driver the compiler uses.
- [ ] Add the `cerdec` command to read a source file and run the lexer, parser, and checker before code generation.
- [ ] Lower the checked program to LLVM IR. Set the target triple and data layout, apply the platform calling convention for `main`, and verify generated modules with LLVM before object emission.
- [ ] Emit an object file and link it into a native executable. Make LLVM IR output available for inspecting code generation.
- [ ] Provide the `cerdec` binary target at `compiler/cerdec/Cargo.toml`, keep its Cargo lockfile tracked, and configure the selected LLVM dependencies in the tagged build job. Verify that a tag publishes a downloadable binary archive and that the downloaded compiler runs the native smoke example on the supported host.

**Done when** `cerdec` builds `int main() { return 42; }` from source on the supported host, and running the linked executable exits with status `42`.

## M5 · Compile control flow and function calls

- [ ] Extend the language rules, parser, and checker for arithmetic, comparisons, conditions, loops, and calls between Cerde functions. Apply the [integer safety rules](docs/language.md#checked-integer-operations) to supported operations and define short-circuit evaluation before lowering to LLVM.
- [ ] Introduce a typed control flow representation with basic blocks and explicit branches. Use it for return path checks and as the basis for ownership analysis in M6.
- [ ] Lower control flow, mutable locals, and calls to LLVM IR. Cover branches, loops, and function calls with programs that are compiled and run.

**Done when** a Cerde program using a loop, a conditional, and a separate function compiles and returns the expected result, and a function with a missing return path is diagnosed.

## M6 · Enforce ownership, lifetimes, and cleanup

- [x] Specify [safe references and lifetime bindings](docs/language.md#safe-reference-syntax) for [issue #2](https://github.com/Arne91/cerde/issues/2) in [ADR 0005](adr/0005-named-lifetime-bindings.md) and [ADR 0007](adr/0007-reference-syntax.md).
- [ ] [Implement ownership and borrow checking](https://github.com/Arne91/cerde/issues/5) on M5 control flow. Turn the [verification matrix](docs/lifetimes.md#verification-matrix) into tests as the relevant syntax becomes available.
- [ ] Specify which values can be copied and which values move. Define deterministic cleanup for owned resources.
- [ ] Parse `[[bound_to(...)]]`, infer single sources and check every reachable return against the [binding](docs/language.md#return-bindings). Preserve the intersection of all listed lifetimes at calls.
- [ ] Enforce [block-scoped borrows](docs/language.md#borrow-duration) and the exception for temporary, non-escaping call arguments. Test returned and stored references, loop exits and cleanup. Revisit non-lexical lifetimes as a possible later extension.
- [ ] Implement [safe reference syntax](docs/language.md#safe-reference-syntax) and distinguish access through a reference from reassignment of its binding.
- [ ] Analyze initialization, moves, and borrows across branches and loops. Enforce [shared and exclusive access](docs/language.md#shared-and-exclusive-access), including disjoint fields. Reject use after move and references that outlive their values.
- [ ] Implement a common inferred lifetime for each [struct instance](docs/language.md#references-in-structs-and-enums), including nested values and field projections.
- [ ] Apply [enum lifetime rules](adr/0005-named-lifetime-bindings.md#5-references-in-enum-variants) to direct construction, nested values, control-flow joins and function returns. Defer refinement through pattern matching.
- [ ] Test the [lifetime diagnostic examples](adr/0008-compiler-diagnostics.md#lifetime-diagnostic-examples) and the distinction between an actual conflict and unproved disjointness.
- [ ] Invalidate affected proof facts after possible writes and test the [interaction with contracts](docs/language.md#interaction-with-contracts).
- [ ] Lower cleanup to LLVM so owned resources are released exactly once on each applicable exit path, including early returns.

**Done when** representative invalid ownership and lifetime examples are rejected, and an executed example confirms that an owned resource is cleaned up once on both normal and early exits.

## M7 · Add a small standard library and C interoperability

- [ ] Add the types and operations needed for the initial library and examples, including strings and tagged variants for `Option` and `Result`. Specify their representation and the semantics of any accessible indexing or other operations that require safety checks.
- [ ] Define the C ABI subset for the first target, including supported types, linkage, and how C values with nullability or [raw pointers](adr/0006-raw-pointers.md) cross into Cerde. Make the boundary explicit and document its safety requirements.
- [ ] Add a minimal output facility such as `println` and exercise it using a local variable from the README example.

**Done when** a Cerde executable can print output, call one function compiled from C, and handle an optional foreign value according to the documented rules.

## M8 · Package the first experimental compiler release

- [ ] Document the supported Cerde subset, target, LLVM and linker prerequisites, and steps to build and run an example from a clean checkout.
- [ ] Run CI from source to native execution, with compiler diagnostics for rejected programs and a C interop smoke test.
- [ ] Publish a versioned release with the compiler and runnable examples. Track broader platform support, optimization work, tooling, and self-hosting in the [README roadmap](README.md#status).

**Done when** a developer can follow the release instructions on the supported host and build and run the included examples.

## Later tooling

- [ ] Add `cerdec --explain <code>` with extended explanations and examples from the diagnostic catalog.

## Later lifetime extensions

- [ ] Plan field-specific inference separately. Keep [deferred work and open alternatives](docs/lifetimes.md#deferred-work) outside the initial M6 requirements.

## Function contracts and integer safety

- [x] Adopt the [initial rules](docs/language.md#function-contracts-and-integer-safety) and [ADR 0004](adr/0004-function-contracts.md) for [issue #3](https://github.com/Arne91/cerde/issues/3).
- [x] Document the [diagnostic policy](docs/language.md#verification-and-diagnostics) and [verification matrix](docs/contracts.md#verification-matrix).
- [ ] [Implement static verification](https://github.com/Arne91/cerde/issues/4) using the typed control flow planned for M5. Test the matrix in debug and optimized builds. Full contract support is separate from M1–M5.
- [ ] Revisit [deferred extensions](docs/contracts.md#deferred-work) separately, including stateful contracts, recursion, separate compilation and C adapters.
