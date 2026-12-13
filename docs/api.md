# Reference

Behavioural semantics — ownership, orphans, drift, conflicts, idempotence —
are described once in [README — How it behaves](../README.md#how-it-behaves).
This page is the data and interface reference: what the keys and flags *mean*.
The values are not stated here: [`defaults.json`](../defaults.json) is the
declared source for the defaults, and the registry's own
[`spec.json`](../assets/spec.json) for its categories' shapes, section
schemas, `dirs` and frontmatter; this page refers to those keys instead of
repeating them.

## Config

A single JSON object. Each top-level key is an asset **category**; its value
describes where that category's assets are emitted.

An import needs nothing but its `name`: everything the declaration marks
required is already carried by the asset or filled by the engine, so this
config emits complete entry files as it stands:

```json
{
  "rules":  { "imports": ["conventional-commits"] },
  "skills": { "imports": ["tdd"] },
  "agents": { "imports": ["code-reviewer"] }
}
```

Everything below — roots, renames, destinations, injections,
`defaultFrontmatter` — is optional adaptation.

```json
{
  "rules": {
    "root": "./.opencode/rules",
    "imports": [
      {
        "name": "conventional-commits",
        "rename": "commits",
        "destination": "conventions",
        "injections": { "frontmatter": { "owner": "platform" } }
      }
    ],
    "injections": {
      "frontmatter": { "team": "platform" },
      "json": [
        {
          "file": "./opencode.json",
          "content": { "instructions": [".opencode/rules/**/*.md"] }
        }
      ]
    }
  },
  "skills": { "root": "./.opencode/skills", "imports": ["tdd"] },
  "agents": { "root": "./.opencode/agents", "imports": ["code-reviewer"] }
}
```

Category names are not a fixed set — see [Declared shapes](#declared-shapes).
Unknown keys are rejected anywhere in the document, and every error names the
JSON path it is about: `rules.imports[1].rename: …`.

### Category

| Key | Type | Meaning |
|---|---|---|
| `root` | string | output directory, project-relative; defaults to `defaults.rootPrefix` + the category |
| `imports` | array | assets to emit; defaults to none |
| `injections` | object | category-wide transformations; defaults to none |
| `defaultFrontmatter` | bool | run this category on the default frontmatter layer; defaults to `true` (see [`frontmatter`](#frontmatter)) |

### Import

Either a string (shorthand for `{ "name": "<string>" }`) or an object:

| Key | Type | Default | Meaning |
|---|---|---|---|
| `name` | string | required | registry entry to import |
| `rename` | string | `name` | output basename: without `.md` for file assets, the directory name for directory assets |
| `destination` | string | `""` | subdirectory of `root`; `..` is rejected |
| `injections` | object | `{}` | per-import transformations |
| `defaultFrontmatter` | bool | `true` | per-import half of the frontmatter opt-out; `false` at either level opts out |

### Declared shapes

The registry carries its own [`spec.json`](../assets/spec.json): one entry
per category, declaring `kind`, the section schema its assets follow, the
`dirs` a directory asset's files may live under, and the frontmatter an
emitted entry file carries. A frontmatter entry may also declare the
`value` the engine fills that field with — macros allowed; a field with
one is the engine's to supply, and a source never has to carry it. For
each import the engine looks up the
category's declaration, then the source it names in `--assets` (or the
registry compiled into the binary):

- `kind: "file"` — a **file asset** at `<category>/<name>.<extension>`,
  where `extension` is the category's declared suffix, emitted to
  `<root>/<destination>/<rename>.md`.
- `kind: "dir"` — a **directory asset** at `<category>/<name>/`, emitted to
  `<root>/<destination>/<rename>/`. Every file in the source is copied;
  `entryFile` is the entry file and is the one that receives frontmatter,
  the rest are artifacts and are copied verbatim — under the declared `dirs`
  whitelist, when the category declares one.
- neither — the run fails naming the path it tried.

The declaration decides, not the layout: a file in a directory category, or
a directory in a file category, is not an asset — `list` and `sync` skip it
and `validate` reports it. A registry directory must carry its `spec.json`;
one that does not, or whose categories the config names without a
declaration, is refused.

## Injections

```json
"injections": {
  "frontmatter": { "key": "value" },
  "json": [ { "file": "<path>", "content": { } } ]
}
```

Both are optional at category and at import level.

### `frontmatter`

Overrides the assembled frontmatter **per key**. The assembly it sits on,
top to bottom (see
[README — Frontmatter](../README.md#frontmatter)):

1. the asset's own fields, authored when the asset was added to the
   registry;
2. the fields the category's `frontmatter` declaration gives a `value`,
   macro-expanded against the import — the shipped declarations fill
   `name` from `{@name}` — winning over the authored base;
3. the category's `injections.frontmatter`, then the import's — this key's
   layer, winning on collision.

The result is rendered as YAML with sorted keys (so the emitted bytes do not
depend on key order in the config); a sequence of mappings opens each
item's first key on the dash line, the rest aligned under it:

```markdown
---
description: Commit messages follow the Conventional Commits specification, for every commit the agent creates.
owner: platform
team: platform
---

## Summary

Commit messages follow the Conventional Commits specification.
...
```

from the asset's own `description` plus
`category = { "team": "platform" }` and
`import = { "owner": "platform" }`. Applied to file assets and to a
directory asset's entry file; other files in a directory asset are copied
verbatim.

Every field the category's `frontmatter` declaration marks `required` must
be present in the assembled result. A missing one is an asset problem: it
names the asset, `validate` reports it, and it gates `sync`'s pre-flight —
the config never has to supply it. `defaultFrontmatter: false` (category or
import) opts the whole layer out: no carried fields, no declared fills, no
enforcement — only whatever explicit `injections.frontmatter` remains. The
escape hatch for plain-`AGENTS.md` targets.

Values may carry macros, expanded against the import being rendered:

| Macro | Expands to |
|---|---|
| `{@name}` | the import's output name: `rename` when given, otherwise the asset's |
| `{@filename}` | the emitted entry file's name: `<output>.md` for a file asset, the declared `entryFile` for a directory one |
| `{@category}` | the category |

`\` escapes a character (`\{` is a literal `{`). An unknown generator or an
unterminated brace is a load error, reported with the JSON path of the
value. There is no clock, random or environment macro: emitted bytes stay a
function of the pinned inputs.

### `json`

Ensures static content is present in a JSON file you own (typically the
agent's own config). Entries are
`{ "file": <project-relative path>, "content": <object> }`. Chunks from every
category that target the same file are combined first, then merged into the
target:

- **objects** — key-wise merge; keys only the target has are kept.
- **arrays** — union: the target's items and order are kept, chunk items not
  already present are appended. Re-running is therefore idempotent.
- **scalars** — the chunk value is enforced.

Merging `{ "instructions": [".opencode/rules/**/*.md"], "nested": {"a": 1} }`
into `{ "user_key": true, "nested": {"b": 2} }` yields:

```json
{
  "user_key": true,
  "instructions": [ ".opencode/rules/**/*.md" ],
  "nested": { "a": 1, "b": 2 }
}
```

The target is created if missing and must be a JSON object if present
(invalid JSON fails the run). Targets are **not** recorded in the manifest
and are never deleted; `check` reports `INJECT` whenever merging would still
change the file. A target that collides with a rendered asset path fails the
run before anything is written.

## Manifest

The manifest lives at `defaults.manifest` (path configurable). Written by
`sync`, read by `check`. One entry per **imported asset** — a file asset's
emitted file, a directory asset's emitted directory — with the SHA-256 of
every file rendered inside it:

```json
[
  {
    "path": ".opencode/rules/conventional-commits.md",
    "files": [
      { "path": ".opencode/rules/conventional-commits.md", "hash": "sha256:…" }
    ]
  },
  {
    "path": ".opencode/skills/tdd",
    "files": [
      { "path": ".opencode/skills/tdd/SKILL.md", "hash": "sha256:…" },
      { "path": ".opencode/skills/tdd/references/checklist.md", "hash": "sha256:…" }
    ]
  }
]
```

The hash is of the **rendered** bytes, not of the source, so an injection
change shows up too. Rows and files are sorted by path, so the manifest's
bytes do not depend on the order imports happened to be written in.

The manifest is what makes a path ours — those paths may be overwritten or
deleted, and anything inside a listed directory is ours to keep exactly as
rendered. Anything else under the category `root` is untouched.

### What the hash decides

Comparing the disk against the manifest separates two very different
situations — see
[README — Drift and conflicts](../README.md#drift-and-conflicts):

| disk vs render | manifest hash vs disk | verdict |
|---|---|---|
| equal | anything | clean |
| differs | equal | `UPDATE` — the registry moved on |
| differs | differs (or absent) | `CONFLICT` — somebody edited it |

## CLI

```
agent-assets sync
agent-assets check
agent-assets status
agent-assets validate
agent-assets render --out DIR
agent-assets list
agent-assets show <category>/<name> [--rendered]
```

| Flag | Meaning |
|---|---|
| `--config FILE` | config path (default `defaults.config`) |
| `--assets DIR` | asset registry root; must carry its `spec.json` (default: the registry compiled into the binary) |
| `--project DIR` | project root to reconcile (default `defaults.project`) |
| `--manifest PATH` | manifest, relative to `--project` (default `defaults.manifest`) |
| `--out DIR` | destination tree (`render` only) |
| `--force` | replace files the manifest cannot vouch for (`sync` only) |
| `--color WHEN` | `auto`, `always` or `never`; `NO_COLOR` is honoured |

`--project` may be omitted: the engine walks up from the current directory
looking for the declared config basename, the way `git` finds its repository
root.

`list` and `show` read the registry alone — no project, no config — so they
work wherever the binary lands. `show` prints the source; `--rendered`
prints every file `sync` would write for that asset, and is the only form
that needs a config. An asset imported twice is two answers: each file is
printed behind a `==> <output path> <==` header, so the preview and the tree
cannot disagree. An asset nobody imports errors, because `sync` would write
nothing. Output goes through `bat`, then `less`, then `cat` on a terminal,
and straight out otherwise so `show` still composes with a pipe.

`status` is `check` without the filter: every path, `CLEAN` included, then
a tally. A completed report exits 0; a config or runtime error still fails,
like any other command.

`validate` reports every problem with the config and the registry at once,
rather than the first one each command would hit: an import that does not
resolve, two imports fighting over one output path, an injection aimed at a
file an asset owns, an injection target that is unreadable or not JSON, an
entry file whose frontmatter block does not parse, a rendered entry file
missing a required frontmatter field — both of those name the asset — and
any departure from the registry's own `spec.json` — an undeclared category,
a shape the category does not declare, `##` sections that depart from the
schema it declares, a required frontmatter field the source never carried,
a file outside the declared `dirs`, an undeclared directory, or a missing
`required` directory. It prints one problem per line, exits 1 when it found
any, and modifies nothing. It needs a project, because the config half needs
one.

The config half is also a pre-flight: `sync`, `check`, `status`, `render` and
`show --rendered` refuse with every reason the config is at fault at once
before writing anything, and the two frontmatter refusals belong to it — an
entry file's own block is the one part of an asset the render cannot do
without. The rest of the registry's findings are never a gate — a malformed
asset still syncs, because it is a quality problem in the registry rather
than in this project's config.

Output tokens: `check` prints `MISSING`, `DRIFT`, `EXTRA`, `ORPHAN`,
`INJECT`, `CONFLICT`; `status` prints those plus `CLEAN`; `sync` prints
`WRITE`, `UPDATE`, `REMOVE`, `MERGE`, and `CONFLICT` for the ones it refused
to touch. `check` and `sync` are silent when there is nothing to say.
`validate` prints plain problem lines rather than status tokens. `render`
writes the expected tree and touches nothing else — no manifest, no JSON
injections, no project.

Status words are coloured on a terminal; paths stay plain so the output is
greppable, and the `(from <category>/<name>)` attribution is dimmed.

## Nix module

```nix
{
  imports = [ agent-assets.flakeModules.default ];

  agentAssets = {
    enable = true;
    config = { rules = { root = "./.opencode/rules"; imports = [ "conventional-commits" ]; }; };
  };
}
```

Options live at the **module root** (sibling of `perSystem`), not inside
`perSystem`:

| Option | Type | Meaning |
|---|---|---|
| `enable` | bool | emit the apps; when false nothing is emitted (default `false`) |
| `config` | attrs or path | attrs are serialized to JSON; a path must point at a JSON file (default `{}`) |
| `manifest` | str | passed through as `--manifest` (default `defaults.manifest`) |

With `enable = true` and a non-empty `config`, the flake gains `apps`:

```bash
nix run .#sync
nix run .#check
nix run .#status
nix run .#validate
```

All four run the package **this flake builds**, with `--project` set to
`$PROJECT_ROOT`, falling back to `$PWD`. Extra arguments after `--` are
forwarded to the engine. Because the program is this flake's own binary, and
the registry is compiled into it, emitted bytes depend on your `flake.lock`
and nothing else — the consumer's nixpkgs cannot drift them.

The flake also exposes `packages.default` (the engine), and
`apps.{sync,check,status,validate,render,list,show}` for running it outside a module.
