# Shared rules catalog

These rules are provider-neutral. Consumers import them and adapt them for
their agent.

Each rule is a Markdown file, referenced in a config by its name without the
`.md` extension. `agent-assets list` names what is here.

The sections a rule may carry are declared in [`spec.json`](../spec.json)
under `rules.headings`, and its frontmatter under `rules.frontmatter`: the
asset authors `description` when it is added, and that is the whole of it.

Sources, by tier, as of 2026-11-30:

- **Tier 1 — Standards:** the AGENTS.md standard — plain Markdown, nothing
  required of the document itself; scope lives in consumer config.
- **Tier 2 — Conventions:** the section vocabulary above, and the
  Cursor-style `description` (what the rule does and when to apply it).

Add a file here and it is importable; nothing else needs updating.
