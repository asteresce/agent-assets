//! The registry's declaration.
//!
//! `assets/spec.json` is the single source of truth for the registry's
//! categories: one entry per category, its shape (`kind`, `extension`,
//! `entryFile`), its section schema, the `dirs` a directory asset's files
//! live under, and the frontmatter an emitted entry file carries. It lives
//! with the assets, travels with `--assets`, and is embedded from `assets/`
//! so a built binary carries its registry's declaration too. This module
//! reads that one file; nothing else in the crate restates a value from it.
//!
//! The package's other declaration — the defaults — is [`crate::defaults`],
//! from `defaults.json`.

use std::collections::BTreeMap;

use serde::Deserialize;

/// The registry's declaration, embedded at build time from `assets/`.
pub const ASSETS_SPEC_JSON: &str = include_str!("../assets/spec.json");

// These types mirror `assets/spec.json` field for field, and reject keys
// they do not know: a typo in the declaration must fail loudly rather than
// silently fall back to a default. Values come from the file; nothing here
// restates one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Heading {
    pub name: String,
    #[serde(default)]
    pub required: bool,
    /// The value the engine fills this frontmatter field with,
    /// macro-expanded against the import being rendered. Declared only on
    /// `frontmatter` entries: a field with one is the engine's to supply,
    /// so the source never has to carry it. Forbidden on `headings`.
    #[serde(default)]
    pub value: Option<String>,
}

/// One declared subdirectory of a `dir` category: its path relative to the
/// asset root, and whether every asset of the category must carry it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirDecl {
    pub path: String,
    #[serde(default)]
    pub required: bool,
}

/// Which shape a category's assets have. Declared, never inferred.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetKind {
    File,
    Dir,
}

/// One category's declaration: the shape its assets have, the `##`
/// sections their entry files may carry, the subdirectories a directory
/// asset's files may live under, and the frontmatter an emitted entry file
/// carries.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AssetSpec {
    pub kind: AssetKind,
    /// Source suffix for a `file` category, without the dot. Required for
    /// `file`, forbidden for `dir`.
    #[serde(default)]
    pub extension: Option<String>,
    /// Entry file inside a `dir` category's asset directory. Required for
    /// `dir`, forbidden for `file`.
    #[serde(default)]
    pub entry_file: Option<String>,
    /// Declared subdirectories of a `dir` category's assets: the whitelist
    /// every artifact must live under. `None` keeps artifacts free-form.
    /// Forbidden for `file`.
    #[serde(default)]
    pub dirs: Option<Vec<DirDecl>>,
    pub headings: Vec<Heading>,
    /// The frontmatter fields an emitted entry file of this category
    /// carries. Absent means the category declares none.
    #[serde(default)]
    pub frontmatter: Option<Vec<Heading>>,
}

/// Every category's declaration, keyed by category name, as `assets/spec.json`
/// declares it: the file's top-level keys are the categories.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetSpecs(pub BTreeMap<String, AssetSpec>);

impl AssetSpecs {
    /// Parse a registry's declaration, `label` naming the file in errors.
    pub fn parse(text: &str, label: &str) -> Result<Self, String> {
        let map: BTreeMap<String, AssetSpec> =
            serde_json::from_str(text).map_err(|e| format!("{label} is not valid JSON: {e}"))?;
        let specs = AssetSpecs(map);
        specs.check(label)?;
        Ok(specs)
    }

    /// The declaration embedded from `assets/`.
    pub fn embedded() -> Result<Self, String> {
        Self::parse(ASSETS_SPEC_JSON, "the embedded assets/spec.json")
    }

    /// The declaration of `category`, when it has one.
    pub fn get(&self, category: &str) -> Option<&AssetSpec> {
        self.0.get(category)
    }

    /// Every declaration, in category order.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &AssetSpec)> {
        self.0.iter()
    }

    /// Every way a declaration is inconsistent with itself: a shape that
    /// cannot name its source, an empty schema, or a `dirs`/`frontmatter`
    /// list that could never be satisfied. Empty when it is sound.
    fn check(&self, label: &str) -> Result<(), String> {
        for (category, spec) in &self.0 {
            match spec.kind {
                AssetKind::File => {
                    let Some(extension) = spec.extension.as_deref() else {
                        return Err(format!(
                            "{label}: {category}: a file category needs `extension`"
                        ));
                    };
                    if extension.is_empty() || extension.starts_with('.') || extension.contains('/')
                    {
                        return Err(format!(
                            "{label}: {category}: `extension` is a suffix without a dot or path, got {extension:?}"
                        ));
                    }
                    if spec.entry_file.is_some() {
                        return Err(format!(
                            "{label}: {category}: a file category has no `entryFile`"
                        ));
                    }
                    if spec.dirs.is_some() {
                        return Err(format!(
                            "{label}: {category}: a file category has no `dirs`"
                        ));
                    }
                }
                AssetKind::Dir => {
                    let Some(entry_file) = spec.entry_file.as_deref() else {
                        return Err(format!(
                            "{label}: {category}: a directory category needs `entryFile`"
                        ));
                    };
                    if entry_file.is_empty()
                        || entry_file.contains('/')
                        || entry_file.contains('\\')
                    {
                        return Err(format!(
                            "{label}: {category}: `entryFile` is a bare file name, got {entry_file:?}"
                        ));
                    }
                    if spec.extension.is_some() {
                        return Err(format!(
                            "{label}: {category}: a directory category has no `extension`"
                        ));
                    }
                }
            }
            if spec.headings.is_empty() {
                return Err(format!("{label}: {category}: empty section schema"));
            }
            if !spec.headings[0].required {
                return Err(format!(
                    "{label}: {category}: the first section must be required"
                ));
            }
            check_names(label, category, "headings", &spec.headings)?;
            for heading in &spec.headings {
                if heading.value.is_some() {
                    return Err(format!(
                        "{label}: {category}: a heading declares no `value`, got {:?}",
                        heading.name
                    ));
                }
            }
            if let Some(dirs) = &spec.dirs {
                let mut seen: Vec<&str> = Vec::new();
                for dir in dirs {
                    let path = dir.path.as_str();
                    if path.is_empty()
                        || path.starts_with('/')
                        || path.ends_with('/')
                        || path
                            .split('/')
                            .any(|s| s.is_empty() || s == "." || s == "..")
                        || path.contains('\\')
                    {
                        return Err(format!(
                            "{label}: {category}: `dirs` paths are relative directory paths, got {path:?}"
                        ));
                    }
                    if seen.contains(&path) {
                        return Err(format!(
                            "{label}: {category}: duplicate `dirs` path {path:?}"
                        ));
                    }
                    seen.push(path);
                }
            }
            if let Some(frontmatter) = &spec.frontmatter {
                check_names(label, category, "frontmatter", frontmatter)?;
                for field in frontmatter {
                    if let Some(raw) = &field.value {
                        if let Err(e) = crate::template::parse(raw) {
                            return Err(format!(
                                "{label}: {category}: frontmatter field {:?} declares an invalid `value`: {e}",
                                field.name
                            ));
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

/// Every `frontmatter`/`headings` entry is a named, unique field: an empty
/// name or a repeat could never be satisfied by an asset.
fn check_names(label: &str, category: &str, what: &str, entries: &[Heading]) -> Result<(), String> {
    let mut seen: Vec<&str> = Vec::new();
    for entry in entries {
        if entry.name.is_empty() {
            return Err(format!("{label}: {category}: empty {what} name"));
        }
        if seen.contains(&entry.name.as_str()) {
            return Err(format!(
                "{label}: {category}: duplicate {what} name {:?}",
                entry.name
            ));
        }
        seen.push(entry.name.as_str());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn declaration(kind: &str, extra: &str) -> String {
        format!(
            r#"{{ "rules": {{ "kind": "{kind}", {extra} "headings": [ {{ "name": "Summary", "required": true }} ] }} }}"#
        )
    }

    #[test]
    fn embedded_asset_specs_parse() {
        let specs = AssetSpecs::embedded().expect("embedded assets/spec.json should parse");
        assert!(!specs.0.is_empty());
    }

    #[test]
    fn a_file_category_needs_an_extension() {
        let message = AssetSpecs::parse(&declaration("file", ""), "test").unwrap_err();
        assert!(message.contains("needs `extension`"), "{message}");
    }

    #[test]
    fn a_directory_category_needs_an_entry_file() {
        let message = AssetSpecs::parse(&declaration("dir", ""), "test").unwrap_err();
        assert!(message.contains("needs `entryFile`"), "{message}");
    }

    #[test]
    fn entry_file_is_rejected_on_a_file_category() {
        let message = AssetSpecs::parse(
            &declaration("file", r#""extension": "md", "entryFile": "SKILL.md","#),
            "test",
        )
        .unwrap_err();
        assert!(message.contains("has no `entryFile`"), "{message}");
    }

    #[test]
    fn extension_is_rejected_on_a_directory_category() {
        let message = AssetSpecs::parse(
            &declaration("dir", r#""entryFile": "SKILL.md", "extension": "md","#),
            "test",
        )
        .unwrap_err();
        assert!(message.contains("has no `extension`"), "{message}");
    }

    #[test]
    fn an_extension_carries_no_dot() {
        let message =
            AssetSpecs::parse(&declaration("file", r#""extension": ".md","#), "test").unwrap_err();
        assert!(message.contains("without a dot"), "{message}");
    }

    #[test]
    fn an_entry_file_is_a_bare_file_name() {
        let message = AssetSpecs::parse(&declaration("dir", r#""entryFile": "a/b.md","#), "test")
            .unwrap_err();
        assert!(message.contains("bare file name"), "{message}");
    }

    #[test]
    fn every_category_schema_starts_with_a_required_section() {
        let specs = AssetSpecs::embedded().unwrap();
        for (category, spec) in specs.iter() {
            assert!(
                !spec.headings.is_empty(),
                "{category}: empty section schema"
            );
            assert!(
                spec.headings[0].required,
                "{category}: the first section must be required"
            );
        }
    }

    fn dir_declaration(extra: &str) -> String {
        format!(
            r#"{{ "skills": {{ "kind": "dir", "entryFile": "SKILL.md", {extra}
                 "headings": [ {{ "name": "Description", "required": true }} ] }} }}"#
        )
    }

    #[test]
    fn a_file_category_has_no_dirs() {
        let message = AssetSpecs::parse(
            &declaration("file", r#""extension": "md", "dirs": [ { "path": "x" } ],"#),
            "test",
        )
        .unwrap_err();
        assert!(message.contains("has no `dirs`"), "{message}");
    }

    #[test]
    fn dirs_paths_are_relative_directory_paths() {
        for bad in ["", "/abs", "trailing/", "a//b", "a/../b", "./a", "a\\b"] {
            let declaration = serde_json::json!({
                "skills": {
                    "kind": "dir",
                    "entryFile": "SKILL.md",
                    "dirs": [{ "path": bad }],
                    "headings": [{ "name": "Description", "required": true }]
                }
            });
            let message = AssetSpecs::parse(&declaration.to_string(), "test").unwrap_err();
            assert!(
                message.contains("relative directory paths"),
                "{bad:?}: {message}"
            );
        }
    }

    #[test]
    fn duplicate_dirs_paths_are_rejected() {
        let message = AssetSpecs::parse(
            &dir_declaration(r#""dirs": [ { "path": "a" }, { "path": "a" } ],"#),
            "test",
        )
        .unwrap_err();
        assert!(message.contains("duplicate `dirs` path"), "{message}");
    }

    #[test]
    fn a_dirs_path_may_carry_declared_subdirectories() {
        let specs = AssetSpecs::parse(
            &dir_declaration(r#""dirs": [ { "path": "references/old", "required": true } ],"#),
            "test",
        )
        .unwrap();
        let dirs = specs.get("skills").unwrap().dirs.as_ref().unwrap();
        assert_eq!(dirs.len(), 1);
        assert_eq!(dirs[0].path, "references/old");
        assert!(dirs[0].required);
    }

    #[test]
    fn a_dirs_entry_defaults_to_not_required() {
        let specs = AssetSpecs::parse(
            &dir_declaration(r#""dirs": [ { "path": "scripts" } ],"#),
            "test",
        )
        .unwrap();
        let dirs = specs.get("skills").unwrap().dirs.as_ref().unwrap();
        assert!(!dirs[0].required);
    }

    #[test]
    fn duplicate_frontmatter_names_are_rejected() {
        let message = AssetSpecs::parse(
            &declaration(
                "file",
                r#""extension": "md",
                   "frontmatter": [ { "name": "a" }, { "name": "a" } ],"#,
            ),
            "test",
        )
        .unwrap_err();
        assert!(message.contains("duplicate frontmatter name"), "{message}");
    }

    #[test]
    fn an_empty_frontmatter_name_is_rejected() {
        let message = AssetSpecs::parse(
            &declaration(
                "file",
                r#""extension": "md", "frontmatter": [ { "name": "" } ],"#,
            ),
            "test",
        )
        .unwrap_err();
        assert!(message.contains("empty frontmatter name"), "{message}");
    }

    #[test]
    fn a_frontmatter_field_may_declare_the_value_the_engine_fills() {
        let specs = AssetSpecs::parse(
            &declaration(
                "file",
                r#""extension": "md",
                   "frontmatter": [ { "name": "name", "required": true, "value": "{@name}" } ],"#,
            ),
            "test",
        )
        .unwrap();
        let field = specs.get("rules").unwrap().frontmatter.as_ref().unwrap()[0].clone();
        assert_eq!(field.value.as_deref(), Some("{@name}"));
    }

    #[test]
    fn a_heading_declares_no_value() {
        let message = AssetSpecs::parse(
            r#"{"rules": {
                "kind": "file",
                "extension": "md",
                "headings": [{ "name": "Summary", "required": true, "value": "x" }]
            }}"#,
            "test",
        )
        .unwrap_err();
        assert!(
            message.contains("a heading declares no `value`"),
            "{message}"
        );
    }

    #[test]
    fn a_declared_value_must_be_a_valid_template() {
        for bad in ["{@when}", "{@name", "oops\\"] {
            // A backslash in the JSON text would escape the closing
            // quote, so embed it doubled.
            let embedded = bad.replace('\\', r"\\");
            let message = AssetSpecs::parse(
                &declaration(
                    "file",
                    &format!(
                        r#""extension": "md",
                            "frontmatter": [ {{ "name": "name", "value": "{embedded}" }} ],"#
                    ),
                ),
                "test",
            )
            .unwrap_err();
            assert!(
                message.contains("declares an invalid `value`"),
                "{bad:?}: {message}"
            );
        }
    }

    #[test]
    fn unknown_keys_are_rejected() {
        let message = AssetSpecs::parse(
            r#"{
                "rules": {
                    "kind": "file",
                    "extension": "md",
                    "sections": [{ "name": "Summary", "required": true }]
                }
            }"#,
            "test",
        )
        .unwrap_err();
        assert!(message.contains("unknown field"), "{message}");
    }

    #[test]
    fn embedded_declaration_matches_the_file_on_disk() {
        // Guards against shipping a binary built from a stale declaration.
        assert_eq!(ASSETS_SPEC_JSON, include_str!("../assets/spec.json"));
    }
}
