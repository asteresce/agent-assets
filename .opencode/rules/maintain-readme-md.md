---
description: Keep README.md focused on the project's human-facing overview and usage by updating user-facing facts, verifying examples, and linking to specialized documentation instead of duplicating it.
---

## Summary

README.md is the project's human-facing entry point: what it is, who it
serves, how to get it running, and where to go deeper — current, concise,
and navigable.

## Scope

Every README.md the agent writes or revises — a repository's root README and
any package-level one. The rule governs what the document itself carries;
what belongs in the project's other documents — reference material,
contributor or agent guidance — is those documents' own.

## Guidelines

- Write for a human arriving cold: what the project is and who it serves,
  how to install or set it up, the smallest example that shows it in use,
  and where to learn more.
- Link to dedicated documentation instead of duplicating it — reference
  detail to the reference docs, contributor procedures to the contributor
  guide, agent procedures to the agent guidance. The README points; the
  destination keeps the detail.
- Update the README in the same change that moves what it describes:
  user-facing behaviour, installation, configuration, a common workflow.
- Derive factual claims from the authoritative sources — declarations,
  configuration, actual command output — and verify a copy-pasteable
  command or example against the current project before it ships.
- Keep the document short enough to read and easy to move around in:
  descriptive headings, a link where a detour helps, nothing that exists
  only to fill a template.
- Leave out what no arriving reader needs: internal task history, generated
  inventories, and implementation detail that has a home in specialized
  documentation.

## Exceptions

- Where no dedicated document exists yet, carrying the detail in the README
  beats omitting it; move it out when such a document appears.
- A project's established README style — section order, badges, a table of
  contents — is followed, not fought: this rule governs what the document
  says, not which headings it uses.

## Examples

Good — human-facing, verified, linked:

    # foobar

    Foobar pluralizes English words, for CLI tools that print
    human-readable output.

    ## Install

        pip install foobar

    ## Usage

        from foobar import pluralize
        pluralize("goose")        # "geese"

    ## Learn more

    - Reference: `docs/reference.md`
    - Contributing: `CONTRIBUTING.md`

Bad — each for one reason:

- A README that opens with the repository's directory tree — an inventory,
  not an introduction.
- `npm install` in a project whose manifests define `pnpm install` — an
  unverified command that fails for the reader.
- A full CLI reference pasted in beside the generated docs that already
  carry it — one of the two will drift.
- `## Sprint 14` — internal task history, stale the moment it is written.

## Rationale

The README is the first — sometimes the only — document a human reads, so
its examples must run and its claims must hold, or trust in the rest of the
documentation falls with it. Linking rather than duplicating keeps that
trust cheap to maintain: one authoritative page per fact, updated once, and
an entry point that stays short enough to be read at all. This rule
decides what the entry point itself says; how any documented fact stays
true is the stating document's own duty.

## References

- Standard Readme: https://github.com/RichardLitt/standard-readme
- Make a README: https://makeareadme.com/
