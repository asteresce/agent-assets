---
description: Commit messages follow the Conventional Commits specification, for every commit the agent creates.
---

## Summary

The specification fixes the header's shape and mandates the `feat` and `fix`
types; the full type list, the description rules, and the exceptions below
are this rule's own policies on top of it.

## Scope

Every commit the agent creates, on any branch. It does not govern merge
commits, history imported from elsewhere, or a message a human already wrote
before the agent was asked to help.

## Guidelines

The specification requires a header of the form
`<type>[optional scope][optional !]: <description>`, and that a breaking
change carry `!` plus a `BREAKING CHANGE:` footer describing what breaks
and how to migrate.

On top of the specification, this rule fixes:

- the types and their reading:
  - `feat` — new behaviour for whoever consumes the code.
  - `fix` — a defect in existing behaviour.
  - `docs` — documentation only.
  - `style` — formatting only; no behaviour change.
  - `refactor` — restructuring that changes no behaviour.
  - `perf` — a performance improvement.
  - `test` — adding or correcting tests.
  - `build` — build system or dependency changes.
  - `ci` — continuous-integration configuration.
  - `chore` — maintenance that fits nothing above.
  - `revert` — reverts a previous commit.
- `scope` is a noun naming the area touched (`parser`, `api`, `docs`); omit
  it when the change spans the repository.
- `description` is imperative mood, lowercase, no trailing period, and at
  most 72 characters.
- an optional body explains the motivation and contrasts it with the
  previous behaviour; optional footers carry metadata: `Refs: #123`,
  `Co-authored-by: Name <email>`.

## Exceptions

- Merge commits and conflict-resolution commits carry no type.
- `revert` of a single commit uses the type with the original subject and a
  `This reverts commit <sha>.` body.
- `fixup!` and `squash!` commits during a session are allowed and must be
  squashed before the branch lands.
- The first commit of a repository may use `chore: initial commit`.

## Examples

Good:

    feat(parser): support quoted scopes
    fix(api)!: remove the deprecated list endpoint

    BREAKING CHANGE: `list` is gone; use `search` with an empty query.

    refactor(engine): hoist the config loader
    test(queue): cover the retry ceiling

Bad:

- `fixed stuff` — no type, no description discipline.
- `feat: Added New Thing.` — past tense, capitalised, trailing period.
- `update` — not a Conventional Commits type.

## Rationale

Typed history makes commits machine-readable: changelogs generate
themselves, semantic versions infer from the types, and `git bisect` can
skip commits that provably change nothing. A uniform subject line is also
the cheapest possible review surface.

## References

- Conventional Commits 1.0.0: https://www.conventionalcommits.org/en/v1.0.0/
- Semantic Versioning 2.0.0: https://semver.org/
