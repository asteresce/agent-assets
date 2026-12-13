# Authoring registry assets

An asset is a file or a directory under `assets/`, in the shape its category
declares in [`spec.json`](spec.json). A consumer imports any subset, so every
asset must stand alone and be whole alone; this file is how to keep them
that way. The category `README.md`s remain authoritative for what a category
is for and which source each tier draws on.

## Sourcing

Authoring follows **Standards → Conventions → Best Practices**, in that
order of precedence — always the most agreed-upon option the sources offer.
The category `README.md`s name the source each tier draws on, with an "as
of" date; update the date when a tier's source moves.

## Shape

Drop the asset in its category, in the declared shape: `rules/<name>.md`,
`agents/<name>.md`, or `skills/<name>/` with its declared entry file plus
artifacts under the declared `dirs`. Use only the `##` sections the category
declares, in the order it declares them: required sections present and
non-empty, optional ones omitted. Subheadings (`###` and below) are free.
Fenced code blocks are opaque, so an example may contain headings of its
own.

`cargo test` enforces all of this — the registry conformance suite, and
therefore `nix flake check`, rejects for the asset (entry file, for a
directory asset):

- an unknown, repeated or out-of-order `##` section;
- an h1 title, or any text before the first `##` (the asset's own
  frontmatter block is not text — the firewall checks it separately);
- an empty section (a subheading alone is not content);
- a required frontmatter field the source does not carry;
- a file outside the declared `dirs` — a root file named like a declared
  directory is not inside it — or a directory the declaration does not
  name, an empty one included;
- a missing `required` directory: `required` asks that the directory
  exists, so an empty one satisfies it and a same-named file does not.

`agent-assets validate` reports the same departures for one consumer's
config. Sourcing tiers, provider neutrality and self-containment stay
review rules: the suite cannot read taste.

## Frontmatter

Author the frontmatter the declaration requires when the asset is added —
today that is the standard's `description`, one or two sentences of what the
asset does and when to use it, written from the `Description` / `When to
Use` sections. The engine supplies every field the declaration gives a
`value` — today that is `name`, from the emitted name. Everything else stays
provider-neutral: no agent names, no references to where files land.

Frontmatter is YAML, and a narrow subset: quote a value that carries `: `,
starts with an indicator, or is a string that could be misread as a number
or a boolean. Nested mappings and sequences (Agent Skills `metadata` and
friends) parse; anchors, aliases, tags, block scalars and comments are
refused by name.

## Lean and self-contained

Keep the entry file lean: the required sections carry the decision, and
detail that only matters sometimes goes to an artifact under the declared
`dirs` — not into ever-longer prose.

Keep the asset self-contained: nothing in it may name, rely on, or defer to
another asset of this registry. Where two assets would touch, each states
its own boundary instead of pointing at the other; standards and other
external sources are reference material, not assets, and stay welcome in
`References`.

## Changing the vocabulary

Changing the section vocabulary is a `spec.json` change that lands in one
release — declaration, assets and tests together. Keep a heading's name and
meaning the same across categories, never rename one in place (existing
assets would break — add the new name, migrate, then remove the old). The
release notes say what a consumer must edit, and `validate`'s messages name
every asset that must follow.

Adding a **category** is a new registry directory plus its `spec.json`
entry and the matching config key in consumers — the declaration, not the
layout, decides what shape the category's assets have. Unknown `spec.json`
keys keep failing loudly.

There is no catalog to keep in step: `agent-assets list` is the listing.
