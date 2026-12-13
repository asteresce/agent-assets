---
description: Keep AGENTS.md files focused on durable, actionable project guidance by updating them when working conventions or commands change and placing each instruction at the scope where it applies.
---

## Summary

AGENTS.md carries the durable, actionable guidance an agent needs to work in
the project — kept current, kept lean, and placed at the scope where it
applies.

## Scope

Every AGENTS.md the agent creates or revises, root or nested, and the
decision whether a nested one is warranted at all. The rule governs which
instructions belong in the file and at what scope, continuously — whenever
guidance is written, revised, or found to have drifted — not only when a
task happens to touch the file.

## Guidelines

- Record what an agent needs while working here: how to set the project up,
  how to verify a change, the conventions code must follow, where the
  architectural boundaries run, and the pitfalls that are not obvious from
  the code itself.
- Leave out what does not help a future task: task status, changelogs,
  generated output, and anything already maintained authoritatively
  elsewhere.
- Place each instruction at the narrowest scope where it holds.
  Repository-wide guidance lives in the root file; a nested AGENTS.md
  appears only when a subtree genuinely needs different instructions, and
  it says what differs — never a restatement of what it inherits.
- Update the file in the same task that changes the work it describes — a
  command, a convention, an architectural boundary, a constraint, a
  procedure — and equally when existing guidance is found stale, duplicated,
  or contradictory.
- Check that referenced paths exist, and verify a documented command by
  running it where practical.
- Write plain Markdown with whatever headings suit the content — the format
  requires none — and keep the file lean: when guidance is superseded,
  remove it rather than stacking a correction beside it.
- Preserve instructions already in the file, including intentional local
  differences, unless the task explicitly authorizes changing them.

## Exceptions

- A task that explicitly asks for a rewrite or a prune may replace existing
  instructions wholesale; preservation yields to the explicit instruction.

## Examples

Good — durable guidance, placed at its scope:

    ## Verification
    Run `nix flake check` from the root; `cargo test` alone misses the Nix
    build. See `justfile` for what each recipe covers.

    Never edit `src/generated/` by hand — `just generate` rewrites it.

Bad — each for one reason:

- `Currently working on the auth refactor; next: sessions.` — task status,
  stale the moment it is written.
- A nested AGENTS.md repeating the root file's build commands unchanged —
  the subtree needed no different instructions, so it needed no file.

Placement, preservation, supersession:

- `Run the formatter before committing` belongs in the root file; `never
  edit the generated parser by hand` belongs in the subtree that owns it.
- A root file saying `run tests with pytest` and a nested one saying `here,
  use cargo test` is an intentional local difference — keep both. A nested
  file that merely repeats the root's pytest line has no reason to exist.
- When the check command changes from `make check` to `just check`, replace
  the old line in the same task; do not leave both for the reader to weigh.

## Rationale

An AGENTS.md is read before any code is, so every line in it spends the
agent's attention on every task. Durable guidance pays that cost back; task
status and copied catalogs do not, and both go stale — the status
immediately, the copy silently. Lean, current, and scoped is also what
makes the file worth acting on without checking: an instruction that was
wrong once is discounted forever. This rule decides which guidance earns a
place in the file, and at what scope.

## References

- The AGENTS.md format: https://agents.md/
