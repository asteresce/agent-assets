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
guidance is written, revised, or found to have drifted — not only when a task
happens to touch the file.

## Guidelines

- Record what an agent needs while working here: how to set the project up,
  how to verify a change, the conventions code must follow, where the
  architectural boundaries run, and the pitfalls that are not obvious from
  the code itself.
- Leave out what does not help a future task: task status, changelogs,
  generated output, and anything already maintained authoritatively
  elsewhere. Link to that source instead of copying it — the linked page
  stays true; a copy drifts.
- Place each instruction at the narrowest scope where it holds.
  Repository-wide guidance lives in the root file; a nested AGENTS.md
  appears only when a subtree genuinely needs different instructions, and
  it says what differs — never a restatement of what it inherits.
- Update the file in the same task that changes the work it describes — a
  command, a convention, an architectural boundary, a constraint, a
  procedure — and equally when existing guidance is found stale, duplicated,
  or contradictory.
- Derive every command and factual claim from the current scripts,
  configuration, and documentation; never invent a command because it seems
  conventional. Check that referenced paths exist, and verify a documented
  command by running it where practical.
- Write plain Markdown with whatever headings suit the content — the format
  requires none — and keep the file lean: when guidance is superseded,
  remove it rather than stacking a correction beside it.
- Preserve instructions already in the file, including intentional local
  differences, unless the task explicitly authorizes changing them.

## Exceptions

- A task that explicitly asks for a rewrite or a prune may replace existing
  instructions wholesale; preservation yields to the explicit instruction.
- Linking to generated or fast-changing material is fine — the exclusion is
  on copying that material into the file, not on pointing at it.

## Examples

Good — durable guidance, derived and scoped:

    ## Verification
    Run `nix flake check` from the root; `cargo test` alone misses the Nix
    build. See `justfile` for what each recipe covers.

    Never edit `src/generated/` by hand — `just generate` rewrites it.

Bad — each for one reason:

- `Currently working on the auth refactor; next: sessions.` — task status,
  stale the moment it is written.
- `The suite has 214 tests.` — a tally copied from a run; the source of
  truth is the run itself.
- `Run npm test to verify.` in a repository whose scripts define no such
  command — an invented convention; the file now documents a command that
  fails.
- A nested AGENTS.md repeating the root file's build commands unchanged —
  the subtree needed no different instructions, so it needed no file.

## Rationale

An AGENTS.md is read before any code is, so every line in it spends the
agent's attention on every task. Durable guidance pays that cost back; task
status and copied catalogs do not, and both go stale — the status
immediately, the copy silently. Lean, current, and scoped is also what makes
the file worth acting on without checking: an instruction that was wrong
once is discounted forever. This rule decides which facts earn a place in
agent guidance at all, and at what scope; how any documented fact stays
true is the stating document's own duty.

## References

- The AGENTS.md format: https://agents.md/
