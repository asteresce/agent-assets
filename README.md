# Shared Agent Assets

Provider-neutral rules, skills and agent prompts, plus a small engine that
puts them into a project tree: declarative, idempotent, and checkable in CI.

## What you get

- `agent-assets` — one self-contained binary with `sync`, `check`, `validate`,
  `render`, `status`, `list` and `show`. The registry of shared assets is
  compiled into it, so it runs anywhere with nothing installed beside it.
- `assets/` — that registry's source: its `spec.json` and one directory per
  category (`rules/`, `skills/`, `agents/`).
- A flake-parts module wiring `nix run .#sync`, `nix run .#check`,
  `nix run .#status` and `nix run .#validate`.

The engine targets Unix (Linux and macOS): its path-safety rules are Unix
symlink semantics.

## Quick start

Get the binary. From the
[releases](https://github.com/asteresce/agent-assets/releases), pick
`agent-assets-<version>-<target>.tar.gz` for your platform, check it against
`SHA256SUMS`, and put `agent-assets` on your `PATH`:

```bash
version=0.3.0 target=x86_64-unknown-linux-musl
base=https://github.com/asteresce/agent-assets/releases/download/v$version
curl -fsSLO "$base/agent-assets-$version-$target.tar.gz"
curl -fsSLO "$base/SHA256SUMS"
sha256sum --check --ignore-missing SHA256SUMS
tar xzf "agent-assets-$version-$target.tar.gz"
```

Or let a package manager put it on your `PATH` — the registry is in the
binary, so any of these needs nothing else beside it:

```bash
cargo install agent-assets                 # build it from source
cargo binstall agent-assets                # prebuilt, for systems without Nix
mise use -y github:asteresce/agent-assets
```

`mise` hides releases younger than a day by default; pin the version
(`github:asteresce/agent-assets@0.3.0`) or lower `minimum_release_age` when you
want one the moment it ships.

If your system is configured declaratively — NixOS, home-manager — install it
there instead and pin it through your own `flake.lock`, rather than letting a
package manager write outside the store. See
[Quick start (Nix)](#quick-start-nix).

Then write a config that says which assets you import and where they go:

```bash
cat > agent-assets.json <<'EOF'
{
  "rules":  { "root": "./.opencode/rules",  "imports": ["conventional-commits"] },
  "skills": { "root": "./.opencode/skills", "imports": ["tdd"] },
  "agents": { "root": "./.opencode/agents", "imports": ["code-reviewer"] }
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
without changing the binary. The directory carries its own
[`spec.json`](assets/spec.json) declaring its categories; everything else
defaults from [`defaults.json`](defaults.json); see
[the reference](docs/api.md).

## Quick start (Nix)

To install the binary declaratively, take the package and let your own
`flake.lock` pin it:

```nix
inputs.agent-assets.url = "github:asteresce/agent-assets";

environment.systemPackages = [ inputs.agent-assets.packages.${pkgs.system}.default ];
```

For a Nix consumer the flake module wires the same engine in, pinned by your
`flake.lock`:

```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
    agent-assets.url = "github:asteresce/agent-assets";
  };

  outputs = inputs@{ flake-parts, agent-assets, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [ "x86_64-linux" "aarch64-linux" "aarch64-darwin" "x86_64-darwin" ];
      imports = [ agent-assets.flakeModules.default ];

      # Declared at the module root, not inside `perSystem`.
      agentAssets = {
        enable = true;
        config = {
          rules = {
            root = "./.opencode/rules";
            imports = [ "conventional-commits" ];
            injections.json = [{
              file = "./opencode.json";
              content.instructions = [ ".opencode/rules/**/*.md" ];
            }];
          };
          skills = { root = "./.opencode/skills"; imports = [ "tdd" ]; };
          agents = { root = "./.opencode/agents"; imports = [ "code-reviewer" ]; };
        };
      };
    };
}
```

```bash
nix run .#sync      # write the assets into the project
nix run .#check     # exit 1 if anything drifted (use it in CI)
nix run .#status    # every path, matching or not; always exits 0
nix run .#validate  # every config and registry problem, at once
```

## How it behaves

`sync` renders the configured assets from `--assets` and reconciles them with
the project. `check` performs the same comparison and only reports. This is
the canonical description of both.

### Ownership

`sync` records each imported asset in the manifest (`defaults.manifest`): one
row per import, with the SHA-256 of every file it rendered. A file asset is
its emitted file; a directory asset is its emitted directory. Only those
paths are ever overwritten or deleted. A category's `README.md` is its
catalog index, not an asset: it cannot be imported, so it is never owned.

The hash is what lets the engine tell a **source change** from a **hand edit**.
It is the memory of what the last run intended to find on disk: comparing the
disk against it is the whole basis for `UPDATE` versus `CONFLICT` below.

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
  alone and reports `CONFLICT`; `check` reports `CONFLICT`. `--force`
  overwrites it, as an `UPDATE`.

With no manifest there is no memory of what we wrote, so any difference is a
`CONFLICT`. `--force` is the way through.

Managed files are outputs, not shared state: there is no three-way merge.

### Wrong kinds of thing

A path holding the wrong kind of thing — a symlink, a directory where a file
belongs — is `DRIFT`, **whether or not we own it**: `check` has nothing to
refuse and everything to report. Only `sync` gets to decide whether to
replace it, and it replaces it only when the manifest says the path is ours.
Otherwise the whole run refuses before writing anything.

`sync` also refuses to write through a symlinked directory, or a file where a
directory belongs, anywhere between the project root and the leaf. Writes are
atomic: a reader sees either the old content or the new.

When a directory asset's own path is the wrong kind, that asset's `DRIFT` is
reported once. The files behind it get no separate problem — the asset's own
line already says what is wrong.

### Frontmatter

An entry file's frontmatter is assembled in layers:

1. the asset's own fields — authored when the asset was added to the
   registry, which is what makes an import work with nothing but its
   `import` key;
2. the engine's declared fills: every frontmatter field whose declaration
   carries a `value`, expanded as a macro against the import being
   rendered, set over the authored base — no field name is magical;
3. `injections.frontmatter`, category then per-import, winning per key.

The assembled map is emitted as YAML with sorted keys, so the bytes do not
depend on key order in the config; a sequence of mappings opens each item's
first key on the dash line (`- key: value`, the rest aligned under it), the
style formatters normalize to. Every field the declaration marks
required must be present in the assembled result; one that is not is an
asset problem — it names the asset and gates the run before anything is
written — not something the config has to supply. `defaultFrontmatter:
false`, per category or per import, opts the whole layer out: no carried
fields, no fill, no enforcement, the escape hatch for plain-`AGENTS.md`
targets. Values in `injections.frontmatter` may carry `{@name}`,
`{@filename}` and `{@category}` macros (`\` escapes a character); no clock,
random or environment macro exists, so emitted bytes stay a function of the
pinned inputs.

### JSON injections

`injections.json` *ensures presence* in a file you own: object keys merge,
arrays union (your items are kept), scalars are enforced. Targets are never
listed in the manifest and never deleted; `check` reports `INJECT` whenever
merging would still change the file.

### What gets printed

`check` prints nothing and exits 0 when clean. `sync` is silent when nothing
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
| `CONFLICT` | both | the file differs and the manifest cannot vouch for it; `sync` skips it unless `--force` |
| `EXTRA` | `check`, `status` | a file inside a managed asset directory that we did not render |
| `ORPHAN` | `check`, `status` | an owned path the config no longer produces |
| `INJECT` | `check`, `status` | a JSON injection target is not yet merged |
| `CLEAN` | `status` | the file matches the render and the manifest vouches for it |

`check` never modifies the project, by construction: it plans and reports,
and only `sync` writes. `check` exits 1 when it reported anything. `sync`
exits 1 only on the `CONFLICT` lines it left alone; everything else it
prints is work it did.

### `status`

`status` is `check` without the filter: every path the run knows about,
`CLEAN` included, then a tally. It always exits 0 — the state of the tree is
information, not an error, the way `git status` is.

```
$ agent-assets status
CLEAN .opencode/agents/build.md (from agents/build)
CONFLICT .opencode/rules/security.md (from rules/security)
...
4 imports · 3 clean · 1 conflict · 2 custom files
```

An import counts once, as the worst of its files, so "clean" and "conflict"
add up to the import count. The custom files are the ones under a category
root that nobody owns — yours, and never touched.

### Validation

Before anything is written, every project command checks the config and
refuses with **every reason it is at fault**, all at once: an import that does
not resolve, two imports fighting over one output path, an injection aimed at
a file an asset owns, an injection target that is unreadable or not JSON, an
entry file whose frontmatter block does not parse, and a rendered entry file
missing a required frontmatter field. The two frontmatter refusals name the
asset, because the render itself would be ill-defined without it. A config
with four mistakes says all four, not one per run.

`validate` runs that check and also reports registry conformance — a category
the registry's [`spec.json`](assets/spec.json) does not declare, an asset in
the wrong shape for its category, `##` sections that depart from the schema
the category declares, a required frontmatter field the source never
carried, a file outside the declared `dirs`, an undeclared directory, or a
missing `required` directory. It prints one problem per line, exits 1 if it
found any, and modifies nothing.

```
$ agent-assets validate
rules/broken: missing required section 'Guidelines'
```

Registry conformance is never a gate. A malformed asset still syncs: it is a
quality problem in the registry, not in this project's config. `validate` is
how you find out about it — with the one exception the pre-flight already
owns: an entry file's frontmatter is the one part of an asset the render
cannot do without, so a block that does not parse, or a required field with
no value, blocks the run and names the asset.

### `list` and `show`

`list` names every importable asset in the registry with its kind, size and
summary, and closes with totals per category. `show <category>/<name>`
prints one asset: the source by default, or `--rendered` for every file
`sync` would write for it, each named by where it lands. An asset imported
twice is two answers, not an error; an asset nobody imports errors, because
`sync` would write nothing. `list` and a bare `show` need no project at all.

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
engine's to fill, from that value, not the source's. No agent names and
no references to where files land: that is the consumer's to inject. Each
category declares its shape — `kind: "file"` with an `extension`, or
`kind: "dir"` with an `entryFile` — and in a directory asset that entry file
receives the assembled frontmatter; every other file is an artifact, copied
verbatim, and must live under one of the category's declared `dirs` when it
declares them — a category without `dirs` keeps artifacts free-form. A
declared directory may also be `required`, and the requirement is that it
exists: an empty one satisfies it, a same-named file does not. The same
declaration fixes the sections the category's assets carry.

This registry is compiled into the binary, so `list` and `show` work with
nothing on disk. `--assets` reads the same layout from a directory instead,
which is how a consumer brings their own — and that directory must carry its
own `spec.json`.

Adding an asset is a file or a directory in the registry, with the
frontmatter its declaration requires authored at the same moment;
`agent-assets list` sees it and nothing else has to change. Adding a
category is a new directory in the registry plus an entry in its `spec.json`
and the matching config key: the declaration, not the layout, decides what
shape the category's assets have.

## Pinning and updates

The engine never contacts the network and has no notion of upstream HEAD.
The registry is compiled into the binary, so what lands in your tree is a
function of the binary and nothing else.

As a Nix consumer, that binary is the `agent-assets` flake input **as pinned
by your `flake.lock`**. Upstream releases cannot change your tree, and
`check` stays green across upstream evolution. Standalone users get the same
property by pinning the release they install — a version number, or a
checksum-verified download.

Updating is therefore a deliberate, reviewable act: move the pin
(`nix flake update agent-assets`, or install a newer release), run `sync`,
commit the diff. Emitted files carry no provenance markers — the pin lives
in `flake.lock` or in the version you installed, so they stay plain Markdown.

`--assets` swaps in a different registry — your own, or a pinned checkout —
without changing the binary.

## Versions

`Cargo.toml` holds the version, and a release is that number carried through
three steps:

1. set `version` in `Cargo.toml`;
2. commit;
3. tag that commit `v<version>`.

A tag that is not the version in `Cargo.toml` fails the release build rather
than shipping a mismatched binary. So the rule is short: **`Cargo.toml` →
commit → tag `vX.Y.Z`**.

The engine contract — config schema, CLI, manifest shape — is the stable
surface a release promises; registry declarations follow their standards and
may change in any release, with the notes saying what a consumer must edit.

## Documentation

- [`docs/api.md`](docs/api.md) — config schema, injections, manifest, CLI and
  the Nix module.
- [`docs/examples/opencode.md`](docs/examples/opencode.md) — end-to-end
  example wiring assets into OpenCode.
- [`assets/rules/README.md`](assets/rules/README.md),
  [`assets/skills/README.md`](assets/skills/README.md),
  [`assets/agents/README.md`](assets/agents/README.md) — what each category
  is for. What is in them is `agent-assets list`.
- [`AGENTS.md`](AGENTS.md) — contributing to this repository.

## Project layout

```
build.rs           # compiles assets/ into the binary
src/               # the engine: config, registry, render, manifest, plan, apply
tests/             # the behaviour suite, and registry conformance
defaults.json      # the declared defaults
assets/            # the shared registry: spec.json, rules/, skills/, agents/
docs/              # reference and examples
flake.nix          # packages, apps, checks, flakeModules.default
flake-module.nix   # the consumer-facing module
.github/workflows/ # ci, and the release pipeline
opencode.json      # tooling config for maintaining this repo (not public API)
```
