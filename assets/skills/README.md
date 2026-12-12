# Shared skills catalog

These skills are provider-neutral. Consumers import them and adapt them for
their agent.

Each skill is a directory containing an entry file (`SKILL.md`) and any
artifacts it needs, referenced in a config by its directory name.
`agent-assets list` names what is here.

The sections a skill's entry file may carry are declared in
[`spec.json`](../spec.json) under `skills.headings`; the entry file's name is
`skills.entryFile`. Its frontmatter is declared under `skills.frontmatter`:
the asset authors the fields it declares without a `value` when it is
added; a field with one is the engine's to fill.
Artifacts live under the `skills.dirs` whitelist.

Sources, by tier, as of 2026-11-30:

- **Tier 1 — Standards:** the Agent Skills standard (agentskills.io) — the
  `SKILL.md` entry file and its `name`/`description` frontmatter, a
  free-form body (the standard fixes no sections), and bundled files
  referenced from the body at one level of depth — `scripts/`,
  `references/`, `assets/`.
- **Tier 2 — Conventions:** the `scripts|references|assets` layout and the
  section vocabulary above, with `Instructions` as the operative heading.
- **Tier 3 — Best practices:** entry-file budgets — the required sections
  carry the decision, detail that only matters sometimes goes to an
  artifact.

Add a directory here and it is importable; nothing else needs updating.
