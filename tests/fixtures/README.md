# Shared Cerde test inputs

The [lexer tests](../../compiler/cerdec_lexer/src/tests.rs) scan every example,
including programs that later stages should reject. The compiler expectations
below are targets from the [roadmap](../../TODO.md) and
[lexical rules](../../docs/language.md). Only tokenization is tested today.

| Source | Expected compiler behavior |
| --- | --- |
| [return_42.cerde](return_42.cerde) | Exit with status 42 (M4). |
| [mutable_local.cerde](mutable_local.cerde) | Accept the assignment (M3) and exit with status 42 (M5). |
| [immutable_assignment.cerde](immutable_assignment.cerde) | Reject the assignment to immutable `counter` on line 3 (M3). |
| [missing_paren.cerde](missing_paren.cerde) | Report the missing `)` before `{` on line 1 (M2). |
| [empty_hex.cerde](empty_hex.cerde) | Diagnose `0x` on line 2 as missing hexadecimal digits. The lexer preserves the following statement. |
