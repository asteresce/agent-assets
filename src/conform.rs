//! Does one asset conform to its category's declaration?
//!
//! Three questions, one answer per asset, every message naming it:
//!
//! - its `##` sections follow the declared schema ([`crate::sections`]);
//! - its entry file carries the frontmatter the declaration requires — the
//!   firewall that makes an import work with nothing but its `import` key;
//! - its files live under the declared `dirs` whitelist, every directory
//!   it holds is declared, and every `required` directory exists.
//!
//! `validate` and `tests/registry.rs` both run this; a consumer's `check`
//! deliberately does not, because a malformed asset is a quality problem in
//! the registry rather than in the project's config.

use std::path::Path;

use crate::frontmatter;
use crate::registry::Asset;
use crate::sections;
use crate::spec::AssetSpec;

/// Every way `asset` departs from `spec`; empty when it conforms. Messages
/// are prefixed `category/name: ` so a report stands alone.
pub fn problems(category: &str, name: &str, asset: &Asset, spec: &AssetSpec) -> Vec<String> {
    let mut found = Vec::new();
    let text = String::from_utf8_lossy(asset.entry_bytes());
    for problem in sections::problems(&text, &spec.headings) {
        found.push(format!("{category}/{name}: {problem}"));
    }
    found.extend(frontmatter_problems(category, name, &text, spec));
    found.extend(layout_problems(category, name, asset, spec));
    found
}

/// The declaration's required frontmatter fields, present in the entry
/// file's source. A field the declaration gives a `value` is exempt: the
/// engine fills it at emission, so a source never has to carry it.
fn frontmatter_problems(category: &str, name: &str, text: &str, spec: &AssetSpec) -> Vec<String> {
    let Some(schema) = &spec.frontmatter else {
        return Vec::new();
    };
    let (authored, _) = match frontmatter::split(text) {
        Ok(split) => split,
        Err(e) => return vec![format!("{category}/{name}: {e}")],
    };
    let mut found = Vec::new();
    for field in schema.iter().filter(|f| f.required && f.value.is_none()) {
        if !authored.contains_key(&field.name) {
            found.push(format!(
                "{category}/{name}: missing required frontmatter field '{}'",
                field.name
            ));
        }
    }
    found
}

/// The declared `dirs` whitelist. Three rules, each about existence rather
/// than bytes: every artifact is a strict descendant of a declared
/// directory — a root file named like one is not inside it; every
/// directory the asset holds is declared, an empty one included; and every
/// `required` directory is present, which an empty one satisfies and a
/// same-named file does not. No declaration means free-form artifacts —
/// today's behaviour, kept.
fn layout_problems(category: &str, name: &str, asset: &Asset, spec: &AssetSpec) -> Vec<String> {
    let (Asset::Dir(dir), Some(declared)) = (asset, spec.dirs.as_ref()) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (relative, _) in &dir.files {
        if relative == &dir.entry {
            continue;
        }
        let under = declared.iter().any(|decl| {
            let path = Path::new(&decl.path);
            relative.starts_with(path) && relative != path
        });
        if !under {
            found.push(format!(
                "{category}/{name}: '{}' is not under a declared directory",
                relative.display()
            ));
        }
    }
    for present in &dir.dirs {
        // A directory under a declared one is reached through it, and a
        // directory above a nested declared path is on the way there.
        let inside = declared.iter().any(|decl| {
            let path = Path::new(&decl.path);
            present.starts_with(path) || path.starts_with(present)
        });
        if !inside {
            found.push(format!(
                "{category}/{name}: directory '{}' is not declared",
                present.display()
            ));
        }
    }
    for decl in declared.iter().filter(|decl| decl.required) {
        let present = dir
            .dirs
            .iter()
            .any(|present| present.as_path() == Path::new(&decl.path));
        if !present {
            found.push(format!(
                "{category}/{name}: missing required directory '{}'",
                decl.path
            ));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::{DirAsset, FileAsset};
    use crate::spec::AssetSpecs;
    use std::path::PathBuf;

    const DIR_SPEC: &str = r#"{
        "skills": {
            "kind": "dir",
            "entryFile": "SKILL.md",
            "dirs": [
                { "path": "scripts" },
                { "path": "references", "required": true }
            ],
            "headings": [{ "name": "Description", "required": true }],
            "frontmatter": [
                { "name": "name", "required": true, "value": "{@name}" },
                { "name": "description", "required": true }
            ]
        }
    }"#;

    const FREE_SPEC: &str = r#"{
        "skills": {
            "kind": "dir",
            "entryFile": "SKILL.md",
            "headings": [{ "name": "Description", "required": true }]
        }
    }"#;

    fn spec(declaration: &str) -> AssetSpec {
        AssetSpecs::parse(declaration, "test").unwrap().0["skills"].clone()
    }

    fn dir(files: &[(&str, &str)], dirs: &[&str]) -> Asset {
        Asset::Dir(DirAsset {
            entry: PathBuf::from("SKILL.md"),
            files: files
                .iter()
                .map(|(path, body)| (PathBuf::from(path), body.as_bytes().to_vec()))
                .collect(),
            dirs: dirs.iter().map(PathBuf::from).collect(),
        })
    }

    fn problems_of(spec_text: &str, files: &[(&str, &str)], dirs: &[&str]) -> Vec<String> {
        let spec = spec(spec_text);
        problems("skills", "tdd", &dir(files, dirs), &spec)
    }

    const ENTRY: &str = "---\nname: tdd\ndescription: D.\n---\n\n## Description\n\nD.\n";
    const WITH_REFS: &[(&str, &str)] = &[("SKILL.md", ENTRY), ("references/checklist.md", "- a\n")];
    const REFS: &[&str] = &["references"];

    #[test]
    fn a_conforming_asset_says_nothing() {
        assert_eq!(
            problems_of(
                DIR_SPEC,
                &[
                    ("SKILL.md", ENTRY),
                    ("references/checklist.md", "- a\n"),
                    ("scripts/run.sh", "#!/bin/sh\n"),
                ],
                &["references", "scripts"],
            ),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_loose_root_file_is_reported() {
        let mut files = WITH_REFS.to_vec();
        files.push(("checklist.md", "- a\n"));
        let found = problems_of(DIR_SPEC, &files, REFS);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("'checklist.md' is not under a declared directory"),
            "{found:?}"
        );
    }

    /// A file whose name equals a declared directory is not inside it, and
    /// it cannot satisfy the `required` declaration either: existence is
    /// the requirement, and a file is not a directory.
    #[test]
    fn a_root_file_named_like_a_declared_directory_is_reported_and_does_not_satisfy_it() {
        let found = problems_of(
            DIR_SPEC,
            &[("SKILL.md", ENTRY), ("references", "not a directory\n")],
            &[],
        );
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(
            found[0].contains("'references' is not under a declared directory"),
            "{found:?}"
        );
        assert!(
            found[1].contains("missing required directory 'references'"),
            "{found:?}"
        );
    }

    #[test]
    fn a_file_inside_an_undeclared_directory_is_reported_with_the_directory() {
        let mut files = WITH_REFS.to_vec();
        files.push(("extras/notes.md", "n\n"));
        let found = problems_of(DIR_SPEC, &files, &["extras", "references"]);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(
            found
                .iter()
                .any(|p| p.contains("'extras/notes.md' is not under")),
            "{found:?}"
        );
        assert!(
            found
                .iter()
                .any(|p| p.contains("directory 'extras' is not declared")),
            "{found:?}"
        );
    }

    /// An undeclared directory is a problem even when it is empty:
    /// presence is retained, so there is no hiding behind having no files.
    #[test]
    fn an_undeclared_empty_directory_is_reported() {
        let found = problems_of(DIR_SPEC, WITH_REFS, &["extras", "references"]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("directory 'extras' is not declared"),
            "{found:?}"
        );
    }

    #[test]
    fn nesting_under_a_declared_directory_is_fine() {
        assert_eq!(
            problems_of(
                DIR_SPEC,
                &[("SKILL.md", ENTRY), ("references/deep/note.md", "n\n"),],
                &["references", "references/deep"],
            ),
            Vec::<String>::new()
        );
    }

    /// A declaration may name a nested path; the directory above it is on
    /// the way there, not an undeclared stranger.
    #[test]
    fn a_directory_above_a_nested_declared_path_is_fine() {
        let spec = AssetSpecs::parse(
            r#"{ "skills": { "kind": "dir", "entryFile": "SKILL.md",
                 "dirs": [ { "path": "references/old" } ],
                 "headings": [{ "name": "Description", "required": true }] } }"#,
            "test",
        )
        .unwrap();
        let asset = dir(
            &[("SKILL.md", ENTRY), ("references/old/note.md", "n\n")],
            &["references", "references/old"],
        );
        assert_eq!(
            problems("skills", "tdd", &asset, &spec.0["skills"]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_missing_required_directory_is_reported() {
        let found = problems_of(
            DIR_SPEC,
            &[("SKILL.md", ENTRY), ("scripts/run.sh", "#!/bin/sh\n")],
            &["scripts"],
        );
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("missing required directory 'references'"),
            "{found:?}"
        );
    }

    /// `required` asks whether the directory exists, not whether it holds a
    /// file: an empty one satisfies it.
    #[test]
    fn an_empty_required_directory_satisfies_the_requirement() {
        assert_eq!(
            problems_of(DIR_SPEC, &[("SKILL.md", ENTRY)], REFS),
            Vec::<String>::new()
        );
    }

    #[test]
    fn an_absent_optional_directory_is_fine() {
        assert_eq!(
            problems_of(
                DIR_SPEC,
                &[("SKILL.md", ENTRY), ("references/a.md", "a\n")],
                REFS
            ),
            Vec::<String>::new()
        );
    }

    #[test]
    fn without_a_dirs_declaration_artifacts_are_free_form() {
        assert_eq!(
            problems_of(
                FREE_SPEC,
                &[
                    ("SKILL.md", "## Description\n\nD.\n"),
                    ("anything.md", "x\n")
                ],
                &["nested"],
            ),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_missing_required_frontmatter_field_names_the_asset() {
        let found = problems_of(
            DIR_SPEC,
            &[
                ("SKILL.md", "## Description\n\nD.\n"),
                ("references/a.md", "a\n"),
            ],
            REFS,
        );
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("skills/tdd: missing required frontmatter field 'description'"),
            "{found:?}"
        );
    }

    #[test]
    fn a_declared_value_is_the_engines_to_fill() {
        // `name` is required in the declaration but exempt here: the
        // declaration gives it a `value`, and emission fills it from that.
        assert_eq!(
            problems_of(
                DIR_SPEC,
                &[
                    (
                        "SKILL.md",
                        "---\ndescription: D.\n---\n\n## Description\n\nD.\n"
                    ),
                    ("references/a.md", "a\n"),
                ],
                REFS,
            ),
            Vec::<String>::new()
        );
    }

    /// No field name is magical: only a declared `value` excuses a source
    /// from a required field. A required `name` without one must be
    /// authored like any other field.
    #[test]
    fn a_required_field_is_excused_only_by_a_declared_value() {
        let spec = DIR_SPEC.replace(
            r##""required": true, "value": "{@name}""##,
            r##""required": true"##,
        );
        let found = problems_of(
            &spec,
            &[(
                "SKILL.md",
                "---\ndescription: D.\n---\n\n## Description\n\nD.\n",
            )],
            REFS,
        );
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("skills/tdd: missing required frontmatter field 'name'"),
            "{found:?}"
        );
    }

    #[test]
    fn a_source_without_a_declaration_is_not_asked_for_frontmatter() {
        assert_eq!(
            problems_of(FREE_SPEC, &[("SKILL.md", "## Description\n\nD.\n")], &[]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn an_undeclared_category_declares_nothing() {
        let spec = AssetSpecs::parse(
            r#"{"rules": {"kind": "file", "extension": "md",
                 "headings": [{"name": "Summary", "required": true}]}}"#,
            "test",
        )
        .unwrap();
        let asset = Asset::File(FileAsset {
            bytes: b"## Summary\n\nA.\n".to_vec(),
        });
        assert_eq!(
            problems("rules", "security", &asset, &spec.0["rules"]),
            Vec::<String>::new()
        );
    }
}
