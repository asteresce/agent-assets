//! Render an asset to the bytes that belong on disk.
//!
//! The entry file's frontmatter is assembled by the planner — the asset's
//! own fields as the base layer, the engine's defaults and the consumer's
//! injections on top — and handed over as one map. Rendering is then a pure
//! function of the source body and that map: the body with any frontmatter
//! the source carried replaced by the assembled block.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::Value;

use crate::frontmatter;
use crate::registry::{Asset, DirAsset, FileAsset};
use crate::yaml_emit;

/// The source body with any frontmatter replaced by `frontmatter`.
///
/// An empty map emits no block at all: it still removes whatever the source
/// carried, because the assembled map is the whole story.
pub fn render_markdown(source: &str, frontmatter: &BTreeMap<String, Value>) -> String {
    let body = frontmatter::strip(source);
    if frontmatter.is_empty() {
        return body.to_string();
    }
    format!(
        "---\n{}---\n\n{}",
        yaml_emit::mapping_to_yaml(frontmatter),
        body
    )
}

/// The rendered contents of one asset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rendered {
    /// A file asset: the rendered bytes of the single file.
    File(Vec<u8>),
    /// A directory asset: `(path relative to the output directory, bytes)`
    /// for every file it holds, in the registry's sorted order.
    Dir(Vec<(PathBuf, Vec<u8>)>),
}

/// Render one asset: the entry file gets frontmatter, artifacts are copied
/// verbatim.
pub fn render_asset(
    asset: &Asset,
    frontmatter: &BTreeMap<String, Value>,
) -> Result<Rendered, String> {
    match asset {
        Asset::File(file) => Ok(Rendered::File(render_file(file, frontmatter)?)),
        Asset::Dir(dir) => Ok(Rendered::Dir(render_dir(dir, frontmatter)?)),
    }
}

fn render_file(
    asset: &FileAsset,
    frontmatter: &BTreeMap<String, Value>,
) -> Result<Vec<u8>, String> {
    Ok(render_markdown(text(&asset.bytes)?, frontmatter).into_bytes())
}

fn render_dir(
    asset: &DirAsset,
    frontmatter: &BTreeMap<String, Value>,
) -> Result<Vec<(PathBuf, Vec<u8>)>, String> {
    let mut out = Vec::with_capacity(asset.files.len());
    for (relative, bytes) in &asset.files {
        let bytes = if asset.is_entry(relative) {
            render_markdown(text(bytes)?, frontmatter).into_bytes()
        } else {
            bytes.clone()
        };
        out.push((relative.clone(), bytes));
    }
    Ok(out)
}

/// The entry file is Markdown, so it has to be text. Artifacts are never
/// passed through here: they are copied verbatim, whatever they hold.
fn text(bytes: &[u8]) -> Result<&str, String> {
    std::str::from_utf8(bytes).map_err(|e| format!("asset entry is not valid UTF-8: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn map(value: Value) -> BTreeMap<String, Value> {
        value.as_object().unwrap().clone().into_iter().collect()
    }

    // ------------------------------------------------------ render_markdown

    #[test]
    fn no_frontmatter_emits_the_body_alone() {
        assert_eq!(
            render_markdown("## Summary\n\nA.\n", &BTreeMap::new()),
            "## Summary\n\nA.\n"
        );
    }

    #[test]
    fn frontmatter_is_wrapped_and_sorted() {
        let rendered = render_markdown(
            "## Summary\n\nKeep secrets safe.\n",
            &map(json!({"team": "platform", "owner": "default"})),
        );
        assert_eq!(
            rendered,
            "---\nowner: default\nteam: platform\n---\n\n## Summary\n\nKeep secrets safe.\n"
        );
    }

    #[test]
    fn values_that_need_quoting_are_quoted() {
        let rendered = render_markdown("body\n", &map(json!({"description": "a: b"})));
        assert_eq!(rendered, "---\ndescription: 'a: b'\n---\n\nbody\n");
    }

    #[test]
    fn the_assembled_map_replaces_the_source_block_wholesale() {
        // Merging is the planner's job; by the time a map gets here it is
        // the whole story, source fields included.
        let rendered = render_markdown(
            "---\nsource: kept\n---\n\nbody\n",
            &map(json!({"owner": "default"})),
        );
        assert_eq!(rendered, "---\nowner: default\n---\n\nbody\n");
    }

    #[test]
    fn an_empty_map_still_strips_source_frontmatter() {
        assert_eq!(
            render_markdown("---\nsource: x\n---\n\nbody\n", &BTreeMap::new()),
            "body\n"
        );
    }

    /// A full render exercising every quoting rule at once.
    ///
    /// The contract is that these bytes are stable. The emitter is its own
    /// implementation, pinned here, so no dependency upgrade can move what a
    /// consumer sees.
    #[test]
    fn every_quoting_rule_at_once() {
        let frontmatter = map(json!({
            "team": "platform",
            "owner": "import-team",
            "description": "a: b",
            "flag": "-x",
            "count": 3,
            "enabled": true,
            "none": null,
            "empty-map": {},
            "empty-list": [],
            "nested": {"z": 1, "y": 2},
            "list": ["a", "b"],
            "multi": "a\nb"
        }));
        let rendered = render_markdown("## Summary\n\nKeep secrets safe.\n", &frontmatter);
        assert_eq!(
            rendered,
            r#"---
count: 3
description: 'a: b'
empty-list: []
empty-map: {}
enabled: true
flag: '-x'
list:
  - a
  - b
multi: "a\nb"
nested:
  'y': 2
  z: 1
none: null
owner: import-team
team: platform
---

## Summary

Keep secrets safe.
"#
        );
    }

    // ---------------------------------------------------------- render_asset

    #[test]
    fn a_file_asset_renders_its_one_file() {
        let asset = Asset::File(FileAsset {
            bytes: b"## Summary\n\nA.\n".to_vec(),
        });
        match render_asset(&asset, &map(json!({"owner": "x"}))).unwrap() {
            Rendered::File(bytes) => {
                assert_eq!(bytes, b"---\nowner: x\n---\n\n## Summary\n\nA.\n");
            }
            other => panic!("expected a file, got {other:?}"),
        }
    }

    #[test]
    fn a_directory_asset_styles_the_entry_and_copies_artifacts_verbatim() {
        let asset = Asset::Dir(DirAsset {
            entry: PathBuf::from("SKILL.md"),
            files: vec![
                (
                    PathBuf::from("SKILL.md"),
                    b"---\nold: 1\n---\n\n## Description\n".to_vec(),
                ),
                (PathBuf::from("checklist.md"), b"- plan\n".to_vec()),
                (PathBuf::from("raw.bin"), vec![0u8, 1, 2, 3]),
            ],
            dirs: Vec::new(),
        });

        match render_asset(&asset, &map(json!({"scope": "skills"}))).unwrap() {
            Rendered::Dir(files) => {
                assert_eq!(files.len(), 3);
                assert_eq!(files[0].0, PathBuf::from("SKILL.md"));
                assert_eq!(
                    files[0].1,
                    b"---\nscope: skills\n---\n\n## Description\n".to_vec()
                );
                assert_eq!(files[1].0, PathBuf::from("checklist.md"));
                assert_eq!(files[1].1, b"- plan\n".to_vec());
                assert_eq!(files[2].0, PathBuf::from("raw.bin"));
                assert_eq!(files[2].1, vec![0u8, 1, 2, 3]);
            }
            other => panic!("expected a directory, got {other:?}"),
        }
    }
}
