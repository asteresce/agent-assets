# Contributing to agent-assets

This repository ships provider-neutral agent assets and a small engine that
emits them into consumer projects. It contains no agent-specific glue: what
an agent is, and how it discovers files, is the consumer's business.

## Purpose and sources of truth

Three declarations are read and never restated in production behaviour or
behaviour-bearing prose (option tables, flag defaults, CLI text) — refer to
the key instead (`defaults.manifest`, `assets/spec.json`'s
`skills.entryFile`):

- [`Cargo.toml`](Cargo.toml) — the package's identity: name, description,
  version (`env!` in the engine, `builtins.fromTOML` in the flakes).
- [`defaults.json`](defaults.json) — the engine's defaults; the file *is*
  the object, one level deep.
- [`assets/spec.json`](assets/spec.json) — the registry's categories: their
  shape, section schema, `dirs` and frontmatter.

Test fixtures and illustrative snapshots may carry explicit expected values;
documentation links to the declarations rather than copying them. The
behavioural specification lives in one place — `README.md`'s "How it
behaves" — and `tests/integration.rs` is its executable form: change the two
in the same commit.

## Invariants

- Config is pure data (JSON-serialisable): no functions, no Nix evaluation.
- Only manifest-listed paths are ever overwritten or deleted. JSON injection
  targets are the deliberate exception: they sit outside the manifest and
  are merged, never owned.
- `check` must never modify the project.
- Emitted files carry no provenance markers; pinning lives in the
  consumer's `flake.lock`.
- The engine and the assets are provider-neutral: nothing names an agent,
  a model or a destination. That is the consumer's to inject.
- Path safety follows Unix symlink semantics (Linux and macOS).

## Where to make changes

- **An asset** — authoring rules live in [`assets/AGENTS.md`](assets/AGENTS.md):
  shape, sections, frontmatter, concern ownership, self-containment.
- **Engine behaviour** — `src/`, a Rust crate with a thin binary.
  [`src/lib.rs`](src/lib.rs) records the module reading order. New behaviour
  takes pure data in the config schema, implemented in `plan`/`apply`;
  document the shape in `docs/api.md` with a worked example, and extend
  the behaviour suite in the same commit.
- **The section vocabulary or a category** — an `assets/spec.json` change
  that lands in one release: declaration, assets and tests together. Keep a
  heading's name and meaning the same across categories; never rename one
  in place — add the new name, migrate the assets, then remove the old.
- **`.opencode/rules/*.md`** — emitted copies of registry assets, synced by
  this repository's own config. Edit `assets/rules/`, run
  `cargo run -- sync`, and commit the regenerated rules with the change.
  `.opencode/` as a whole is this repository's tooling, not public API.

## Verification

Run these inside `nix develop` first: it provides the Rust toolchain and the
C linker that `cargo` needs, which a bare `cargo` on NixOS does not have.

```bash
cargo fmt --check                          # formatting, as CI runs it
cargo clippy --all-targets -- -D warnings   # lints, as CI runs them
cargo test                                 # behaviour suite + registry conformance
nix flake check                            # the package build, which runs cargo test
```

`cargo test` enforces structural registry conformance — shapes, sections,
frontmatter, `dirs`. Sourcing tiers, provider neutrality, self-containment
and concern ownership remain review rules; the category `README.md`s record
the tiers. CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)) also
verifies the MSRV declared in `Cargo.toml` and runs `cargo-deny`
([`deny.toml`](deny.toml)) for licences, sources and advisories — checks a
local run does not repeat.

## Releases

A release is `Cargo.toml` → commit → tag `vX.Y.Z`, in that order: set
`version`, commit, tag that commit `v<version>`. A tag that is not the
version in `Cargo.toml` fails the release build rather than shipping a
mismatched binary.

Pushing the tag runs
[`.github/workflows/release.yml`](.github/workflows/release.yml); see it
for the build targets and the archive layout. It publishes to crates.io
last, once the version has matched the tag and four platforms have built.
That step needs `CARGO_REGISTRY_TOKEN` under Settings → Secrets and
variables → Actions, and it is the one irreversible step in the process.

Release notes are generated from `git log`, listing the `feat:`, `fix:` and
`docs:` subjects between the tags. The subject is the public changelog
line, so write one for somebody who did not read the diff. The engine
contract — config schema, CLI, manifest shape — is the stable surface a
release promises; registry declarations follow their standards and may
change in any release, with the notes saying what a consumer must edit.
