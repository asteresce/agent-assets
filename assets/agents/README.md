# Shared agents catalog

These agent prompts are provider-neutral. Consumers import them and adapt
them for their agent.

Each agent is a Markdown file, referenced in a config by its name without the
`.md` extension. `agent-assets list` names what is here.

The sections an agent prompt may carry are declared in
[`spec.json`](../spec.json) under `agents.headings`, and its frontmatter
under `agents.frontmatter`: the asset authors the fields it declares
without a `value` when it is added; a field with one is the engine's to
fill.

Sources, by tier, as of 2026-11-30:

- **Tier 1 — Standards:** none exists for agent prompts.
- **Tier 2 — Conventions:** the de facto Claude Code / OpenCode subagent
  format — a `Role` body written as a system prompt, with `description` as
  the trigger that says when the agent runs — and the section vocabulary
  above.

Add a file here and it is importable; nothing else needs updating.
