//! The `{@…}` macros a frontmatter value may carry.
//!
//! A consumer writing `description: "Review per {@name}"` gets the macro
//! replaced with an identity fact about the import being rendered. The
//! grammar is deliberately tiny and config-side: braces for every macro,
//! `\` escaping a character, three generators and nothing else. No clock,
//! no randomness, no environment — emitted bytes stay a function of the
//! pinned inputs.
//!
//! Parsing and expansion are split because they happen at different times:
//! a config's macros are validated when it loads (an unknown generator or
//! an unterminated brace is a load error, named with its JSON path), and
//! only the expansion waits for the import's facts.

/// The identity facts an expansion may draw on.
#[derive(Debug, Clone, Copy)]
pub struct Facts<'a> {
    /// The import's output name: `rename` when given, otherwise the asset's.
    pub name: &'a str,
    /// The emitted entry file's name: `<output>.md` for a file asset, the
    /// category's declared `entryFile` for a directory one.
    pub filename: &'a str,
    /// The category the import is under.
    pub category: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Literal(String),
    Name,
    Filename,
    Category,
}

/// One parsed value: literals and macros, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template(Vec<Part>);

/// Parse one value, refusing anything that could not be expanded later.
pub fn parse(raw: &str) -> Result<Template, String> {
    let mut parts = Vec::new();
    let mut literal = String::new();
    let mut chars = raw.chars();
    while let Some(character) = chars.next() {
        match character {
            '\\' => match chars.next() {
                Some(escaped) => literal.push(escaped),
                None => return Err("trailing `\\` in a frontmatter value".to_string()),
            },
            '{' => {
                let mut inner = String::new();
                let mut closed = false;
                for next in chars.by_ref() {
                    if next == '}' {
                        closed = true;
                        break;
                    }
                    inner.push(next);
                }
                if !closed {
                    return Err(format!("unterminated macro '{{{inner}'"));
                }
                if !literal.is_empty() {
                    parts.push(Part::Literal(std::mem::take(&mut literal)));
                }
                parts.push(match inner.as_str() {
                    "@name" => Part::Name,
                    "@filename" => Part::Filename,
                    "@category" => Part::Category,
                    other => {
                        if let Some(generator) = other.strip_prefix('@') {
                            return Err(format!("unknown macro generator {generator:?}"));
                        }
                        return Err(format!(
                            "invalid macro '{{{other}' (macros are {{@name}}, {{@filename}}, {{@category}})"
                        ));
                    }
                });
            }
            other => literal.push(other),
        }
    }
    if !literal.is_empty() {
        parts.push(Part::Literal(literal));
    }
    Ok(Template(parts))
}

/// Parse and expand in one step, for callers that hold the facts already.
pub fn expand(raw: &str, facts: &Facts<'_>) -> Result<String, String> {
    Ok(parse(raw)?.expand(facts))
}

/// Expand every string inside a JSON value, depth-first. Structures are
/// rebuilt; scalars other than strings pass through untouched.
pub fn expand_value(
    value: &serde_json::Value,
    facts: &Facts<'_>,
) -> Result<serde_json::Value, String> {
    use serde_json::Value;
    match value {
        Value::String(raw) => Ok(Value::String(expand(raw, facts)?)),
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (key, nested) in map {
                out.insert(key.clone(), expand_value(nested, facts)?);
            }
            Ok(Value::Object(out))
        }
        Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for nested in items {
                out.push(expand_value(nested, facts)?);
            }
            Ok(Value::Array(out))
        }
        other => Ok(other.clone()),
    }
}

impl Template {
    /// The value with every macro replaced by its fact.
    pub fn expand(&self, facts: &Facts<'_>) -> String {
        let mut out = String::new();
        for part in &self.0 {
            match part {
                Part::Literal(text) => out.push_str(text),
                Part::Name => out.push_str(facts.name),
                Part::Filename => out.push_str(facts.filename),
                Part::Category => out.push_str(facts.category),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts() -> Facts<'static> {
        Facts {
            name: "style",
            filename: "style.md",
            category: "rules",
        }
    }

    fn ok(raw: &str) -> String {
        expand(raw, &facts()).expect("should expand")
    }

    #[test]
    fn a_value_without_macros_is_itself() {
        assert_eq!(ok("plain text"), "plain text");
        assert_eq!(ok(""), "");
    }

    #[test]
    fn every_generator_expands() {
        assert_eq!(ok("{@name}"), "style");
        assert_eq!(ok("{@filename}"), "style.md");
        assert_eq!(ok("{@category}"), "rules");
    }

    #[test]
    fn macros_interleave_with_text() {
        assert_eq!(ok("Rule {@name} ({@category})"), "Rule style (rules)");
    }

    #[test]
    fn a_brace_escapes_to_a_literal() {
        assert_eq!(ok(r"literal \{brace\}"), "literal {brace}");
        assert_eq!(ok(r"backslash \\ here"), r"backslash \ here");
    }

    #[test]
    fn an_escape_does_not_start_a_macro() {
        assert_eq!(ok(r"\{@name}"), "{@name}");
    }

    #[test]
    fn an_unknown_generator_is_an_error() {
        let message = parse("{@when}").unwrap_err();
        assert!(message.contains("unknown macro generator"), "{message}");
    }

    #[test]
    fn an_unterminated_macro_is_an_error() {
        let message = parse("{@name").unwrap_err();
        assert!(message.contains("unterminated macro"), "{message}");
    }

    #[test]
    fn a_bare_brace_is_an_error() {
        let message = parse("{name}").unwrap_err();
        assert!(message.contains("invalid macro"), "{message}");
    }

    #[test]
    fn a_trailing_escape_is_an_error() {
        let message = parse("oops\\").unwrap_err();
        assert!(message.contains("trailing"), "{message}");
    }

    #[test]
    fn expansion_is_a_pure_function_of_the_inputs() {
        let raw = "{@category}/{@name} <{@filename}>";
        let first = ok(raw);
        for _ in 0..3 {
            assert_eq!(ok(raw), first);
        }
    }
}
