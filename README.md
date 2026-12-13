# Shared Agent Assets

Provider-neutral rules, skills and agent prompts, plus a small engine that
puts them into a project tree: declarative, idempotent, and checkable in CI.

## What you get

- `agent-assets` — one self-contained binary with `sync`, `check`,
  `validate`, `render`, `status`, `list` and `show`. The registry of shared
  assets is compiled into it, so it runs anywhere with nothing installed
  beside it.
- `assets/` — that registry's source: its `spec.json` and one directory per
  category (`rules/`, `skills/`, `agents/`).
- A flake-parts module wiring `nix run .#sync`, `nix run .#check`,
  `nix run .#status` and `nix run .#validate`.

The engine targets Unix (Linux and macOS): its path-safety rules are Unix
symlink semantics.

## Install

```bash
cargo install agent-assets    # build it from source
cargo binstall agent-assets   # fetch the prebuilt release archive
```

Verified prebuilt Linux and macOS archives — with `SHA256SUMS` to check them
against — are on the
[releases](https://github.com/asteresce/agent-assets/releases) page. The
registry is compiled into the binary, so either way nothing else is needed
beside it. On a declaratively configured system, install the package instead
and pin it through your own `flake.lock` — see
[Quick start (Nix)](#quick-start-nix).

## Quick start

Write a config that says which assets you import — nothing else; where they
land defaults from [`defaults.json`](defaults.json).

```bash
cat > agent-assets.json <<'EOF'
{
  "rules":  { "imports": ["conventional-commits"] },
  "skills": { "imports": ["tdd"] },
  "agents": { "imports": ["code-reviewer"] }
}
EOF
```

And run the engine:

```bash
agent-assets list     # what the registry holds
agent-assets sync     # write the assets into the project
agent-assets check    # exit 1 if anything drifted (use it in CI)
agent-assets validate # every config and registry problem, at once
```

`--assets` swaps in a different registry — your own, or a pinned checkout —
without changing the binary; the directory carries its own
[`spec.json`](assets/spec.json) declaring its categories. Roots, renames
and injections are config keys rather than flags: see
[the reference](docs/api.md) for all of them.

## Quick start (Nix)

To install the binary declaratively, take the package and let your own
`flake.lock` pin it:

```nix
inputs.agent-assets.url = "github:asteresce/agent-assets";

environment.systemPackages = [ inputs.agent-assets.packages.${pkgs.system}.default ];
```

A flake-parts consumer wires the engine in as apps instead:

```nix
imports = [ agent-assets.flakeModules.default ];
agentAssets = { enable = true; config.rules.imports = [ "conventional-commits" ]; };
```

With `enable = true` and a non-empty `config`, the flake gains the `sync`,
`check`, `status` and `validate` apps — `nix run .#sync` and friends. The
options live at the module root, not inside `perSystem`; see
[the Nix module](docs/api.md#nix-module) for the full set, and
[the OpenCode example](docs/examples/opencode.md) for an end-to-end
walkthrough.

## How it behaves

`sync` renders the configured assets and reconciles them with the project.
`check` performs the same comparison and only reports. This is the canonical
description of both.

### Ownership

`sync` records each imported asset in the manifest (`defaults.manifest`): one
row per import, with the SHA-256 of every file it rendered. A file asset is
its emitted file; a directory asset is its emitted directory. Only those
paths are ever overwritten or deleted. JSON injection targets are the
deliberate exception, outside the manifest and only ever merged; and a
category's `README.md` is its catalog index, not an asset, so it is never
owned. The hash is the memory of what the last run intended to find on disk —
what tells a **source change** from a **hand edit** below.

### Shared roots

The category `root` is a shared namespace. Anything under it that no import
claims — a custom rule, a whole custom skill directory — is yours and is
never touched, including after neighbouring imports change.

### Immutable assets

After injection, an asset's contents are exactly the render. A file inside a
managed asset directory that we did not render is removed and reported as
`EXTRA`; the category root stays shared.

### Orphans

An asset in the manifest that the config no longer produces is deleted whole
(file or directory), and directories left empty by that are pruned. If the
manifest is missing or unreadable, `sync` warns and skips orphan removal
instead of guessing.

### Drift and conflicts

A rendered file that differs on disk is either a source change or a hand
edit, and the manifest hash decides which:

- the disk matches what the last run intended → the registry moved on;
  `sync` rewrites it (`UPDATE`), `check` reports `DRIFT`;
- the disk matches nothing we wrote → somebody edited it. `sync` leaves it
  alone and reports `CONFLICT`; `check` reports `CONFLICT`; `--force`
  overwrites it, as an `UPDATE`.

With no manifest there is no memory of what we wrote, so any difference is
a `CONFLICT`; `--force` is the way through. Managed files are outputs, not
shared state: there is no three-way merge.

### Wrong kinds of thing

A path holding the wrong kind of thing — a symlink, a directory where a
file belongs — is `DRIFT`, **whether or not we own it**: `check` has nothing
to refuse and everything to report. Only `sync` decides whether to replace
it, and only when the manifest says the path is ours; otherwise the whole
run refuses before writing anything. `sync` also refuses to write through a
symlinked directory, or a file where a directory belongs, anywhere between
the project root and the leaf, and writes are atomic. When a directory
asset's own path is the wrong kind, that asset's `DRIFT` is reported once;
the files behind it get no separate problem.

### Frontmatter

An entry file's frontmatter is assembled in layers:

1. the asset's own fields — authored when the asset was added, which is
   what makes an import work with nothing but its `import` key;
2. the engine's declared fills: every frontmatter field whose declaration
   carries a `value`, expanded as a macro against the import;
3. `injections.frontmatter`, category then per-import, winning per key.

The assembled map is emitted as YAML with sorted keys, so the bytes do not
depend on key order in the config. Every field the declaration marks required
must be present in the result; one that is not is an asset problem — it names
the asset and gates the run — not something the config has to supply.
`defaultFrontmatter: false`, per category or per import, opts the whole
layer out: the escape hatch for plain-`AGENTS.md` targets. Macros and merge
rules: [the reference](docs/api.md#frontmatter).

### JSON injections

`injections.json` *ensures presence* in a file you own: object keys merge,
arrays union (your items are kept), scalars are enforced. Targets are never
listed in the manifest and never deleted; `check` reports `INJECT` whenever
merging would still change the file.

### What gets printed

`check` prints nothing and exits 0 when clean; `sync` is silent when nothing
changed. Otherwise each line is `STATUS path`, with `(from <category>/<name>)`
when a particular import produced the file.

| Word | Command | Meaning |
|---|---|---|
| `WRITE` | `sync` | a file that was not there is now written |
| `UPDATE` | `sync` | a file we wrote before is rewritten |
| `REMOVE` | `sync` | an owned path is deleted |
| `MERGE` | `sync` | a JSON injection target is merged |
| `MISSING` | `check`, `status` | a rendered file is not on disk |
| `DRIFT` | `check`, `status` | the file on disk differs from the render, or is the wrong kind of thing |
| `CONFLICT` | `both` | the file differs and the manifest cannot vouch for it; `sync` skips it unless `--force` |
| `EXTRA` | `check`, `status` | a file inside a managed asset directory that we did not render |
| `ORPHAN` | `check`, `status` | an owned path the config no longer produces |
| `INJECT` | `check`, `status` | a JSON injection target is not yet merged |
| `CLEAN` | `status` | the file on disk is byte-identical to the render |

`check` never modifies the project, by construction: it plans and reports,
and only `sync` writes. `check` exits 1 when it reported anything; `sync`
exits 1 only on the `CONFLICT` lines it left alone — everything else it
prints is work it did.

### `status`

`status` is `check` without the filter: every path the run knows about,
`CLEAN` included, then a tally. A completed report exits 0 — the state of
the tree is information, not an error, the way `git status` is; a config or
runtime error still fails, like any other command. An import counts once,
as the worst of its files, so "clean" and "conflict" add up to the import
count. The custom files are the ones under a category root that nobody
owns — yours, and never touched.

### Validation

Before anything is written, every project command checks the config and
refuses with **every reason it is at fault**, all at once: an import that
does not resolve, two imports fighting over one output path, an injection
aimed at a file an asset owns, an unreadable or non-JSON injection target,
an entry file whose frontmatter block does not parse, and a rendered entry
file missing a required frontmatter field. The two frontmatter refusals
name the asset, because the render itself would be ill-defined without it.

`validate` runs that check and also reports registry conformance — an
undeclared category, an asset in the wrong shape, `##` sections departing
from the schema the category declares, a file outside the declared `dirs` —
one problem per line, exit 1 if it found any, modifying nothing. Registry
conformance is never a gate: a malformed asset still syncs, being a quality
problem in the registry rather than in this project's config — except the
pre-flight's own frontmatter refusals, which block the run and name the
asset.

### `list` and `show`

`list` names every importable asset with its kind, size and summary, and
closes with totals per category. `show <category>/<name>` prints one asset:
the source by default, or `--rendered` for every file `sync` would write,
each named by where it lands. An asset imported twice is two answers, not
an error; an asset nobody imports errors, because `sync` would write
nothing. `list` and a bare `show` read the registry alone — no project, no
config — while `--rendered` needs the project's config to answer.

## The registry

The registry's own [`spec.json`](assets/spec.json) declares every category:
its shape and the sections its assets carry.

| Category | Source | Emitted |
|---|---|---|
| `rules/` | `assets/rules/<name>.md` | one Markdown file |
| `skills/` | `assets/skills/<name>/` (entry file + artifacts) | a directory |
| `agents/` | `assets/agents/<name>.md` | one Markdown file |

Sources are provider-neutral apart from the standard's own frontmatter: an
asset carries the `description` its declaration requires from the moment it
is added — the firewall that makes an import work with only its `import`
key — and every frontmatter field the declaration gives a `value` is the
engine's to fill. No agent names, no references to where files land: that is
the consumer's to inject.

The registry is compiled into the binary, so `list` and `show` work with
nothing on disk; `--assets` reads the same layout from a directory instead,
which is how a consumer brings their own.

## Pinning and updates

The engine never contacts the network and has no notion of upstream HEAD:
what lands in your tree is a function of the binary and nothing else. As a
Nix consumer, that binary is the `agent-assets` flake input **as pinned by
your `flake.lock`**; standalone users get the same property by pinning the
release they install. Upstream releases cannot change your tree, and
`check` stays green across upstream evolution.

Updating is a deliberate, reviewable act: move the pin (`nix flake update
agent-assets`, or install a newer release), run `sync`, commit the diff.
Emitted files carry no provenance markers — the pin lives in `flake.lock`
or in the version you installed, so they stay plain Markdown.

## Documentation

- [`docs/api.md`](docs/api.md) — config schema, injections, manifest, CLI
  and the Nix module.
- [`docs/examples/opencode.md`](docs/examples/opencode.md) — end-to-end
  example wiring assets into OpenCode.
- [`assets/rules/README.md`](assets/rules/README.md),
  [`assets/skills/README.md`](assets/skills/README.md),
  [`assets/agents/README.md`](assets/agents/README.md) — what each category
  is for. What is in them is `agent-assets list`.
- [`AGENTS.md`](AGENTS.md) — contributing to this repository.
