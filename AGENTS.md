# Working on Cerde

## Project direction

Cerde is an experimental systems language with C-like syntax and a goal of memory safety. `cerdec` is the planned compiler. The [README](README.md) describes the language goals and the long-term roadmap. [TODO.md](TODO.md) tracks the next implementation steps and open decisions.

Preserve the goals of explicit ownership and mutability, lifetime-aware references, and predictable behavior. Treat README examples as proposed syntax. When a change introduces language behavior, record the rule and illustrate it with a small Cerde example. Keep open questions visible until a decision is made.

## Development language

English is the project's development language. Always write tests, documentation, examples, identifiers, and code comments in English. This includes all comments in Cerde source files (`.cerde`).

## Repository layout

- `compiler/cerdec_lexer/Cargo.toml` is the manifest for the Rust 2024 lexer crate. The repository has no root Cargo workspace yet.
- `compiler/cerdec_lexer/src/lib.rs` holds the token definitions, cursor, and tokenizer.
- `compiler/cerdec_lexer/src/tests.rs` is the place for lexer unit tests.

## Lexer changes

- Keep token boundaries and source positions in the lexer. Leave grammar, type checking, and ownership rules to later compiler stages.
- Use UTF-8 byte units for token lengths and literal suffix offsets. Keep cuts on character boundaries so callers can use them to slice the source.
- Ensure lexing makes progress on malformed input. Preserve whitespace, comments, and malformed tokens so later stages can recover and report useful diagnostics.
- Keep `tokenize` and `Cursor::advance_token` consistent. `tokenize` omits the cursor's end-of-file token.

## Development

Check `git status --short` before editing, preserve existing staged and unstaged work, and keep changes scoped to the task. For lexer work, use these commands from the repository root as applicable:

```sh
cargo fmt --manifest-path compiler/cerdec_lexer/Cargo.toml -- --check
cargo check --manifest-path compiler/cerdec_lexer/Cargo.toml
cargo test --manifest-path compiler/cerdec_lexer/Cargo.toml
```

Keep the README and TODO accurate when a change completes a milestone or settles a language decision.

## Test coverage

Remove, skip, or weaken an existing test only when the change explains why the original check is obsolete or identifies an equivalent replacement. Preserve coverage for all behavior that remains supported. If an intentional behavior change makes a test fail, update the test to assert the new behavior and explain the change in the review handoff.

## Architecture decision records

Write an Architecture Decision Record (ADR) in [`adr/`](adr/README.md) for every significant decision about language semantics, compiler architecture, public interfaces, dependencies, or supported targets. Start the ADR while the decision is being discussed and include it in the review of the decision or the first change that depends on it. Record the context, alternatives considered, rationale, consequences, and where the decision was implemented. Update the language specification when a decision changes Cerde behavior.

## Code review

Request an independent review from a separate Codex session or reviewer agent for changes to compiler behavior, language rules, or public compiler interfaces. Follow [REVIEWER.md](REVIEWER.md) for the handoff and review criteria. The reviewer reports findings. The implementation session owns changes and sends any fixes back for review before the work is merged or marked complete.
