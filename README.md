# Cerde

> A modern, memory-safe evolution of C.

Cerde is an experimental systems programming language inspired by C,
with the goal of solving some of the fundamental safety problems of C
without abandoning its simplicity, syntax, and low-level capabilities.

The project is in a very early stage and is currently being developed
from the ground up.

## Why Cerde?

C is still one of the most important languages for systems programming.
It is small, fast, portable, and provides direct access to the underlying
hardware.

However, some of C's most powerful features are also sources of
well-known problems:

- Null pointers
- Use-after-free
- Double-free
- Dangling pointers
- Buffer overflows
- Unclear ownership
- Implicit and unsafe type conversions
- Undefined behavior

Cerde aims to address these problems at the language level while
remaining familiar to C developers.

## Design Goals

Cerde is designed around a few core principles:

- C-like syntax
- Memory safety
- Explicit ownership
- Lifetime-aware references
- Immutable variables by default
- Explicit mutability
- No null pointers
- `Option` types for optional values
- `Result` types for recoverable errors
- Strong and explicit type conversions
- RAII / deterministic resource cleanup
- Low-level control
- Interoperability with existing C code

The goal is not to create another Rust.

Cerde aims to cover the common use cases of a modern systems language
while keeping the language close to C and making existing C developers
feel at home.

## Example

A simple Cerde program might look like this:

```cerde
int main() {
    int value = 42;
    mut int counter = 0;

    counter = value;

    println(counter);
}
```

Variables are immutable by default.

Mutable variables must explicitly use `mut`:

```cerde
int x = 10;
mut int y = 20;

y = 30; // OK
x = 30; // Error
```

## Types

Cerde retains familiar C type names while defining their behavior more
strictly.

```cerde
char
short
int
long
float
double

unsigned int
```

Exact-width integer types can also be provided:

```cerde
i8
i16
i32
i64

u8
u16
u32
u64
```

Implicit conversions between incompatible types are intentionally
restricted.

## Function contracts and integer safety

The [language specification](docs/language.md#function-contracts-and-integer-safety)
allows optional contracts. Callers must prove each `requires` clause.
The function must prove each `ensures` clause on every normal return,
where `result` denotes the returned value.

```cerde
u8 increment(u8 n)
    [[requires(n < 255)]]
    [[ensures(result == n + 1)]]
{
    return n + 1;
}
```

Integer safety requires proof even without a contract. A local guard can
establish the same upper bound. An unguarded addition that might overflow
is a compile-time error. [Compiler support](https://github.com/Arne91/cerde/issues/4)
is pending.

## Safe references and lifetimes

Use `T*` for reading and `mut T*` for writing through a safe reference.
Create the corresponding borrows with `&value` and `&mut value`.
For a single reference parameter, Cerde infers the source of a returned
reference. With several, name the possible sources in the signature.

```cerde
int* select(bool condition, int* a, int* b)
    [[bound_to(a, b)]]
{
    if (condition) {
        return a;
    }
    return b;
}
```

The result is valid only while both inputs remain valid. A named borrow
lasts through its block. A temporary borrow passed directly to a function
ends on return if it cannot escape. The [specification](docs/language.md#safe-reference-syntax)
also covers references in structs and enums. [Compiler support](https://github.com/Arne91/cerde/issues/5)
is pending.

## Enums

Cerde uses C-like syntax for enums while supporting data associated with
individual variants.

```cerde
enum TestEnum {
    ValueA,
    ValueB {
        string a;
    }
}
```

Variants are accessed using the enum's namespace:

```cerde
TestEnum::ValueA
```

Pattern matching will allow enum values to be handled safely.

## Status

Cerde is currently **experimental**.

The first goal is not to build a complete programming language,
but to build the foundations step by step.

Current roadmap:

- [ ] Language specification ([lexical rules, contracts and safe references](docs/language.md) available)
- [x] [Lexer](compiler/cerdec_lexer)
- [ ] Parser
- [ ] Abstract Syntax Tree
- [ ] Semantic analysis
- [ ] Type system
- [x] [Initial lifetime and borrowing rules](adr/0005-named-lifetime-bindings.md)
- [ ] [Implement ownership, lifetime and borrow checking](https://github.com/Arne91/cerde/issues/5)
- [ ] [Implement shared compiler diagnostics](https://github.com/Arne91/cerde/issues/6)
- [x] [Initial contract design and integer safety rules](adr/0004-function-contracts.md)
- [ ] [Implement contract verification and integer safety checks](https://github.com/Arne91/cerde/issues/4)
- [ ] Code generation
- [ ] LLVM backend
- [ ] C interoperability
- [ ] Standard library
- [ ] Formatter
- [ ] Language Server
- [ ] First self-hosted program

The lexer is complete for the initial language subset. The next milestone
is parsing a source file into an abstract syntax tree.

See [compiler milestones](TODO.md) for the path from the lexer to a native
compiler and the criteria for completing each stage.

## Documentation and tagged builds

Each tag pushed to GitHub runs **Tagged builds**. Open the run under
**Actions** and choose an artifact.

- `cerde-documentation.pdf` combines this README and the language specification.
- `cerde-rustdoc` contains the Rust API reference. Extract the entire archive
  and open `cerdec_lexer/index.html` so search, navigation and styles work offline.

To build and open the API reference locally, run the following from the repository root.

```sh
cargo doc --manifest-path compiler/cerdec_lexer/Cargo.toml --locked --no-deps --open
```

Tags that include the `cerdec` compiler crate also build a Linux x86_64
binary and provide it as `cerdec-linux-x86_64.tar.gz`.

## Compiler Architecture

The compiler is planned to follow a traditional pipeline:

```text
Source Code
    │
    ▼
  Lexer
    │
    ▼
  Parser
    │
    ▼
   AST
    │
    ▼
Semantic Analysis
    │
    ├── Type Checking
    ├── Ownership
    └── Lifetimes
    │
    ▼
  LLVM IR
    │
    ▼
 Native Code
```

LLVM will be used as the initial compiler backend.

## Philosophy

Cerde is not intended to replace C by adding every feature found in
modern programming languages.

Instead, the goal is to ask a simpler question:

> What would C look like if its most dangerous properties had been
> designed differently from the beginning?

The language should remain small, explicit, predictable, and suitable
for systems programming.

## Contributing

English is the development language for Cerde. Always write tests,
documentation, examples, and code comments in English, including
comments in `.cerde` files.

The project is currently in an early experimental phase.

The language design is expected to evolve significantly before the
first stable release. Contributions, discussions, and ideas are welcome.

## License

Cerde is licensed under the Apache License 2.0.
