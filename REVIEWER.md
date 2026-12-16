# Reviewing Cerde

## Roles

- **Implementer:** Own the patch. Describe the intended behavior, list the checks already run, and hand off a specific revision for review.
- **Reviewer:** Use a separate Codex session or agent. Review the supplied revision independently and report actionable findings. Keep tracked files and the Git index untouched.
- **Integrator:** Usually the implementer or maintainer. Resolve findings, get a second look at substantive fixes, and integrate the reviewed revision. Ask the maintainer to decide disputed language behavior.

## Handoff and review loop

1. Pick a bounded change with an acceptance criterion from [TODO.md](TODO.md). Give one implementer ownership of each patch.
2. Share the task, acceptance criteria, relevant language rules, and results of any checks. Identify the review input with a base and candidate commit or a PR pinned to a head commit. For local uncommitted work, share an explicit diff and any new files it depends on. Keep the candidate stable while the review runs.
3. Give the reviewer the task and the patch in a fresh session. The reviewer reads this file and [AGENTS.md](AGENTS.md), inspects changed lines plus the surrounding code, and reports what was reviewed and which checks they ran, if any.
4. The implementer fixes confirmed issues and sends the new revision back. The reviewer checks the fixes and any other substantive changes since the prior review. Complete the change when the final revision has no unresolved blocking findings.

If several changes can proceed independently, give each implementation session its own branch and Git worktree. Agree on shared interfaces before splitting the work, and review and integrate dependencies first. Use one implementation session for tightly coupled changes.

## What to check

Use the acceptance criteria and documented language rules as the expected behavior. Flag gaps in those rules when they affect correctness. Apply the checks relevant to the patch.

- **Major decisions:** Look for a new or superseding [ADR](adr/README.md). Check that it explains the context, alternatives, rationale, and consequences, and that the patch follows the recorded decision.
- **Lexer:** Check UTF-8 byte lengths and suffix offsets, token boundaries, EOF, and progress on malformed source. Confirm that comments and invalid tokens remain available to later compiler stages where required.
- **Parser and semantic analysis:** Check precedence, scope, source spans, diagnostics, type checking, and mutability. Compare accepted and rejected examples against the language rules.
- **Ownership and lifetimes:** Check use after move, borrow conflicts, escaping references, and cleanup paths across branches and early returns.
- **LLVM and C interoperability:** Check that generated IR preserves the checked program's semantics. Inspect target layout, calling conventions, and foreign value handling where the patch touches them. Check for coverage that exercises object emission, linking, and execution when behavior changes there.
- **Coverage:** Look for missing cases that could hide a specific regression. Flag unexplained test removals, skips, or weaker assertions as blocking. Check that replacement tests preserve coverage for supported behavior and that changed expectations match an intentional behavior change. Treat the implementer's reported checks and the reviewer's own verification as separate evidence.

## Review response

Start with findings ordered by severity. For each, include `file:line`, the input or condition that triggers it, the observed or inferred behavior, and the expected behavior or a concrete fix. Mark correctness failures and violations of the milestone criteria as blocking. Keep style suggestions separate.

End with the reviewed revision and the checks performed, including anything material that could not be verified. If there are no actionable findings, say so plainly.

## Prompt for a review session

```text
Review this Cerde change independently using AGENTS.md and REVIEWER.md.
Base: <commit>
Candidate: <commit or local diff with any new files>
Task and acceptance criteria: <description>
Relevant language rules or decisions: <references>
Checks already run by the implementer: <commands and results>
Keep the repository source and Git index untouched. Report findings with
file and line, impact, and any limits on what you verified.
```
