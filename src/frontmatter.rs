//! The leading `---` … `---` frontmatter block of an entry file.
//!
//! Two operations, one block grammar. [`strip`] drops the block and returns
//! the body — every render goes through it, so a source's own frontmatter
//! never lands in the body. [`split`] parses the block as well, so the
//! asset's authored fields can become the base layer the engine builds on.
//!
//! The grammar is the YAML subset the emitter itself writes, with the JSON
//! value model both sides share: scalars in the three styles (`plain`,
//! `'quoted'`, `"double"`), block mappings and sequences nested by
//! indentation, and inline `{}`/`[]` — Agent Skills `metadata` and friends
//! parse. Departures are refused by name rather than guessed at: anchors,
//! aliases, tags, block scalars and comments have no counterpart in the
//! value model, and a block whose values could not survive the round trip
//! through the emitter is a registry problem, not something to paper over.
//!
//! Absent or unterminated frontmatter is body content, not an error: a
//! complete block is stripped before rendering, and [`strip`] alone stays
//! usable when the block does not parse.

use std::collections::BTreeMap;

use serde_json::Value;

const OPEN: &str = "---\n";

/// How deeply frontmatter may nest before the parser refuses it. Real
/// frontmatter is a few levels deep; recursion without a limit would let a
/// pathological block take the process down instead of naming the problem.
const MAX_DEPTH: usize = 64;

/// The refusal a too-deeply-nested block earns.
const TOO_DEEP: &str = "frontmatter nests more deeply than the engine will parse";

/// Drop a leading `---` … `---` frontmatter block.
///
/// A block with no closing delimiter is not frontmatter and is passed
/// through unchanged. Blank lines between the block and the body are part
/// of the separator; everything else is returned byte for byte. Parsing is
/// not involved: a block that would not parse still strips, so rendering
/// works even with the default frontmatter layer off.
pub fn strip(text: &str) -> &str {
    split_raw(text).1
}

/// Parse the leading frontmatter block into a mapping, returning
/// `(frontmatter, body)`.
///
/// No block means an empty mapping and the text unchanged. An unterminated
/// block is not frontmatter either, for the same reason [`strip`] treats it
/// that way. A complete block that departs from the grammar is an error
/// naming the line and the offending text: the values could not survive
/// the round trip through the emitter, and rendering them would silently
/// change what the author wrote.
pub fn split(text: &str) -> Result<(BTreeMap<String, Value>, &str), String> {
    let (block, body) = match split_raw(text) {
        (Some(block), body) => (block, body),
        (None, body) => return Ok((BTreeMap::new(), body)),
    };
    Ok((parse(block)?, body))
}

/// `(block contents without its delimiters, body)` when a complete block
/// leads the text; `(None, text)` when there is none to be had.
fn split_raw(text: &str) -> (Option<&str>, &str) {
    let Some(after_open) = text.strip_prefix(OPEN) else {
        return (None, text);
    };

    let mut consumed = 0usize;
    for line in after_open.split_inclusive('\n') {
        let trimmed = line.strip_suffix('\n').unwrap_or(line);
        if trimmed == "---" {
            return (
                Some(&after_open[..consumed]),
                after_open[consumed + line.len()..].trim_start_matches('\n'),
            );
        }
        consumed += line.len();
    }
    (None, text)
}

// ---------------------------------------------------------------- parsing

/// One meaningful line of the block: its number (counting the block, from
/// 1), its indentation in spaces, and its content with trailing spaces
/// trimmed. Blank lines are dropped on the way in.
struct Line {
    number: usize,
    indent: usize,
    text: String,
}

/// The block as a cursor over meaningful lines.
struct Parser {
    lines: Vec<Line>,
    at: usize,
}

/// The block as one mapping. A block with no meaningful lines has no fields.
fn parse(block: &str) -> Result<BTreeMap<String, Value>, String> {
    let mut lines = Vec::new();
    for (index, raw) in block.lines().enumerate() {
        let number = index + 1;
        let fail = |detail: String| format!("invalid frontmatter at line {number}: {detail}");
        let indent = raw.len() - raw.trim_start_matches(' ').len();
        let text = raw[indent..].trim_end().to_string();
        if text.is_empty() {
            continue;
        }
        if text.starts_with('\t') {
            return Err(fail("a tab may not appear in indentation".to_string()));
        }
        if text.starts_with('#') {
            return Err(fail(
                "comments are not supported in frontmatter".to_string(),
            ));
        }
        lines.push(Line {
            number,
            indent,
            text,
        });
    }

    let mut parser = Parser { lines, at: 0 };
    let indent = match parser.lines.first() {
        None => return Ok(BTreeMap::new()),
        Some(line) => {
            if is_item(&line.text) {
                return Err(parser.error(
                    line.number,
                    "the frontmatter block is a mapping, not a sequence".to_string(),
                ));
            }
            if line.text.starts_with('[') || line.text.starts_with('{') {
                return Err(parser.error(
                    line.number,
                    "the frontmatter block is a mapping, not a flow collection".to_string(),
                ));
            }
            match entry(&line.text) {
                Ok(Some(_)) => {}
                Ok(None) => {
                    return Err(parser.error(line.number, format!("no `:` in {:?}", line.text)));
                }
                Err(detail) => return Err(parser.error(line.number, detail)),
            }
            line.indent
        }
    };
    let map = parser.mapping(indent, 0)?;
    if let Some(left) = parser.lines.get(parser.at) {
        return Err(parser.error(left.number, "inconsistent indentation".to_string()));
    }
    Ok(map)
}

/// True when `text` opens a block sequence item.
fn is_item(text: &str) -> bool {
    text == "-" || text.starts_with("- ")
}

impl Parser {
    fn error(&self, number: usize, detail: String) -> String {
        format!("invalid frontmatter at line {number}: {detail}")
    }

    /// The next line still unread, if any.
    fn peek(&self) -> Option<&Line> {
        self.lines.get(self.at)
    }

    /// A block mapping whose entries sit at `indent`, nested `depth` levels
    /// below the block. Stops at the first line that is not one of its
    /// entries: a shallower line belongs to the caller, a deeper one is a
    /// refusal — a plain value never continues onto the next line here.
    fn mapping(&mut self, indent: usize, depth: usize) -> Result<BTreeMap<String, Value>, String> {
        if depth > MAX_DEPTH {
            let number = self.lines[self.at].number;
            return Err(self.error(number, TOO_DEEP.to_string()));
        }
        let mut map = BTreeMap::new();
        while let Some(line) = self.peek() {
            if line.indent < indent {
                break;
            }
            if line.indent > indent {
                return Err(self.error(
                    line.number,
                    format!("unexpected indentation: {:?}", excerpt(&line.text)),
                ));
            }
            if is_item(&line.text) {
                return Err(self.error(
                    line.number,
                    "a sequence item is not a mapping entry".to_string(),
                ));
            }
            let number = line.number;
            let Some((key, rest)) = (match entry(&line.text) {
                Ok(found) => found,
                Err(detail) => return Err(self.error(number, detail)),
            }) else {
                return Err(self.error(number, format!("no `:` in {:?}", line.text)));
            };
            self.at += 1;
            let value = self.value_after(&rest, number, indent, depth)?;
            let reported = key.clone();
            if map.insert(key, value).is_some() {
                return Err(self.error(number, format!("duplicate key {reported:?}")));
            }
        }
        Ok(map)
    }

    /// The value of a `key:` whose line carries nothing after the colon: a
    /// block on the deeper lines below, a sequence at the key's own indent,
    /// or nothing — an empty value is YAML's null.
    fn value_below(&mut self, indent: usize, depth: usize) -> Result<Value, String> {
        match self.peek() {
            None => Ok(Value::Null),
            Some(next) if next.indent > indent => self.block(next.indent, depth + 1),
            Some(next) if next.indent == indent && is_item(&next.text) => {
                Ok(Value::Array(self.sequence(indent, depth + 1)?))
            }
            Some(_) => Ok(Value::Null),
        }
    }

    /// The value that begins at the next line, which sits deeper than the
    /// construct that owns it: a mapping or a sequence, one level down.
    fn block(&mut self, indent: usize, depth: usize) -> Result<Value, String> {
        if self.peek().is_some_and(|line| is_item(&line.text)) {
            Ok(Value::Array(self.sequence(indent, depth)?))
        } else {
            let map = self.mapping(indent, depth)?;
            Ok(Value::Object(map.into_iter().collect()))
        }
    }

    /// A block sequence whose items sit at `indent`, nested `depth` levels
    /// below the block. Each opens with `- `; an item's value may share its
    /// line (`- key: value`, `- - x`, `- {…}`) or sit on the lines below.
    fn sequence(&mut self, indent: usize, depth: usize) -> Result<Vec<Value>, String> {
        if depth > MAX_DEPTH {
            let number = self.lines[self.at].number;
            return Err(self.error(number, TOO_DEEP.to_string()));
        }
        let mut items = Vec::new();
        while let Some(line) = self.peek() {
            if line.indent < indent || !is_item(&line.text) {
                break;
            }
            if line.indent > indent {
                return Err(self.error(
                    line.number,
                    format!("unexpected indentation: {:?}", excerpt(&line.text)),
                ));
            }
            let number = line.number;
            let after = line.text[1..].to_string();
            let skip = after.len() - after.trim_start_matches(' ').len();
            let text = after.trim_start_matches(' ').to_string();
            if text.is_empty() {
                // A bare `-`: its value, if any, is the block below it.
                self.at += 1;
                let item = match self.peek() {
                    Some(next) if next.indent > indent => self.block(next.indent, depth + 1)?,
                    _ => Value::Null,
                };
                items.push(item);
                continue;
            }
            let column = indent + 1 + skip;
            if text.starts_with('{') || text.starts_with('[') {
                // A flow collection is the whole item, not a mapping entry
                // that happens to open with a brace.
                self.at += 1;
                items.push(self.value(&text, number, depth)?);
                continue;
            }
            let is_entry = match entry(&text) {
                Ok(found) => found.is_some(),
                Err(detail) => return Err(self.error(number, detail)),
            };
            if is_entry {
                // A mapping whose first entry shares the item's line; the
                // rest of it follows at the entry's column.
                self.lines[self.at] = Line {
                    number,
                    indent: column,
                    text,
                };
                let map = self.mapping(column, depth + 1)?;
                items.push(Value::Object(map.into_iter().collect()));
            } else if is_item(&text) {
                self.lines[self.at] = Line {
                    number,
                    indent: column,
                    text,
                };
                items.push(Value::Array(self.sequence(column, depth + 1)?));
            } else {
                self.at += 1;
                items.push(self.value(&text, number, depth)?);
            }
        }
        Ok(items)
    }

    /// The value written after `key:` on the same line: a scalar or a flow
    /// collection, and nothing else may follow it.
    fn value_after(
        &mut self,
        rest: &str,
        number: usize,
        indent: usize,
        depth: usize,
    ) -> Result<Value, String> {
        let rest = rest.trim();
        if rest.is_empty() {
            self.value_below(indent, depth)
        } else if is_item(rest) {
            Err(self.error(
                number,
                "a sequence may not start on its key's line — put it on the next one".to_string(),
            ))
        } else {
            self.value(rest, number, depth)
        }
    }

    /// One scalar or flow value occupying all of `text`.
    fn value(&self, text: &str, number: usize, depth: usize) -> Result<Value, String> {
        let fail = |detail: String| self.error(number, detail);
        if let Some(what) = unsupported(text) {
            return Err(fail(what));
        }
        let (value, rest) = match text.as_bytes()[0] {
            b'\'' => single_quoted(text)
                .map_err(fail)
                .map(|(value, rest)| (Value::String(value), rest))?,
            b'"' => double_quoted(text)
                .map_err(fail)
                .map(|(value, rest)| (Value::String(value), rest))?,
            b'{' | b'[' => flow_collection(text, depth).map_err(fail)?,
            _ => return plain_value(text).map_err(fail),
        };
        if !rest.trim_start().is_empty() {
            return Err(fail(format!("nothing may follow the value: {rest:?}")));
        }
        Ok(value)
    }
}

/// The key half of a block mapping entry: a scalar followed by `: ` or a
/// line-ending `:`. `Ok(None)` when the line is not an entry at all; an
/// error when it starts to be one and fails, such as an unterminated quote.
fn entry(text: &str) -> Result<Option<(String, String)>, String> {
    if let Some(what) = unsupported(text) {
        return Err(what);
    }
    if text.starts_with('\'') || text.starts_with('"') {
        let (key, rest) = if text.starts_with('\'') {
            single_quoted(text)?
        } else {
            double_quoted(text)?
        };
        let rest = rest.trim_start();
        let Some(after) = rest.strip_prefix(':') else {
            // A quoted scalar with no key colon is not an entry.
            return Ok(None);
        };
        if !(after.is_empty() || after.starts_with(' ')) {
            return Ok(None);
        }
        return Ok(Some((key, after.to_string())));
    }
    // A plain key runs to the first `: ` or line-ending `:`.
    let colon = text.char_indices().find_map(|(at, character)| {
        (character == ':')
            .then(|| &text[at + 1..])
            .filter(|after| after.is_empty() || after.starts_with(' '))
            .map(|_| at)
    });
    let Some(colon) = colon else {
        return Ok(None);
    };
    let key = text[..colon].trim_end();
    if key.is_empty() {
        return Err("empty key".to_string());
    }
    if key.starts_with('[') || key.starts_with('{') {
        return Err("a complex key is not supported in frontmatter".to_string());
    }
    Ok(Some((key.to_string(), text[colon + 1..].to_string())))
}

/// The YAML constructs the value model has no counterpart for, refused by
/// name — and with the offending text named beside it.
fn unsupported(text: &str) -> Option<String> {
    let what = match text.chars().next()? {
        '&' => "an anchor",
        '*' => "an alias",
        '!' => "a tag",
        '?' => "a complex key",
        '|' | '>' => "a block scalar",
        _ => return None,
    };
    Some(format!(
        "{what} is not supported in frontmatter: {:?}",
        excerpt(text)
    ))
}

/// The first few characters of an offending value, so an error names its
/// input without dumping a whole pathological line into the message.
fn excerpt(text: &str) -> String {
    let mut out: String = text.chars().take(32).collect();
    if out.chars().count() < text.chars().count() {
        out.push('…');
    }
    out
}

/// One plain scalar, occupying the rest of its line. The type rules are the
/// YAML 1.2 core set the emitter writes back.
fn plain_value(text: &str) -> Result<Value, String> {
    if text.starts_with('#') || text.contains(" #") {
        return Err("comments are not supported in frontmatter".to_string());
    }
    if text.contains(": ") {
        return Err(format!(
            "a plain value may not contain ': ' — quote it: {text:?}"
        ));
    }
    if text.ends_with(':') {
        return Err(format!(
            "a plain value may not end with ':' — quote it: {text:?}"
        ));
    }
    Ok(plain(text))
}

/// The YAML 1.2 core types a plain scalar can be; anything else is a
/// string.
fn plain(raw: &str) -> Value {
    match raw {
        "null" | "~" => Value::Null,
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => {
            if let Ok(number) = raw.parse::<u64>() {
                Value::Number(number.into())
            } else if let Ok(number) = raw.parse::<i64>() {
                Value::Number(number.into())
            } else if let Ok(number) = raw.parse::<f64>() {
                serde_json::Number::from_f64(number)
                    .map(Value::Number)
                    .unwrap_or_else(|| Value::String(raw.to_string()))
            } else {
                Value::String(raw.to_string())
            }
        }
    }
}

/// One single-quoted scalar from the start of `text`: its value and the
/// text after the closing quote, with `''` as the escaped quote.
fn single_quoted(text: &str) -> Result<(String, &str), String> {
    let mut value = String::new();
    let mut rest = &text[1..];
    loop {
        let Some(at) = rest.find('\'') else {
            return Err(format!("unterminated single-quoted value {text:?}"));
        };
        if rest[at + 1..].starts_with('\'') {
            value.push_str(&rest[..at]);
            value.push('\'');
            rest = &rest[at + 2..];
        } else {
            value.push_str(&rest[..at]);
            return Ok((value, &rest[at + 1..]));
        }
    }
}

/// One double-quoted scalar from the start of `text`, in the escape set
/// the emitter writes.
fn double_quoted(text: &str) -> Result<(String, &str), String> {
    let mut value = String::new();
    let mut rest = &text[1..];
    loop {
        let Some(at) = rest.find(['\\', '"']) else {
            return Err(format!("unterminated double-quoted value {text:?}"));
        };
        value.push_str(&rest[..at]);
        if rest[at..].starts_with('"') {
            return Ok((value, &rest[at + 1..]));
        }
        let Some(escaped) = rest[at + 1..].chars().next() else {
            return Err(format!("unterminated double-quoted value {text:?}"));
        };
        match escaped {
            '\\' => value.push('\\'),
            '"' => value.push('"'),
            'n' => value.push('\n'),
            'r' => value.push('\r'),
            't' => value.push('\t'),
            'x' => {
                let hex: String = rest[at + 2..].chars().take(2).collect();
                let code = u32::from_str_radix(&hex, 16)
                    .map_err(|_| format!("bad escape `\\x{hex}` in a double-quoted value"))?;
                let character = char::from_u32(code)
                    .ok_or_else(|| format!("bad escape `\\x{hex}` in a double-quoted value"))?;
                value.push(character);
                rest = &rest[at + 2 + hex.len()..];
                continue;
            }
            other => {
                return Err(format!(
                    "unsupported escape `\\{other}` in a double-quoted value"
                ));
            }
        }
        rest = &rest[at + 1 + escaped.len_utf8()..];
    }
}

/// One flow collection — `{…}` or `[…]` — from the start of `text`, on a
/// single line, nested `depth` levels down: its value and the text after
/// the closing delimiter. A collection that does not close is refused, and
/// so is one nested past [`MAX_DEPTH`].
fn flow_collection(text: &str, depth: usize) -> Result<(Value, &str), String> {
    if depth > MAX_DEPTH {
        return Err(TOO_DEEP.to_string());
    }
    let (close, mapping) = match text.as_bytes()[0] {
        b'{' => ('}', true),
        b'[' => (']', false),
        _ => unreachable!("flow_collection starts at a flow delimiter"),
    };
    let mut rest = text[1..].trim_start();
    let mut entries = serde_json::Map::new();
    let mut items = Vec::new();
    loop {
        if rest.is_empty() {
            return Err(format!("unterminated flow collection: {:?}", excerpt(text)));
        }
        if let Some(after) = rest.strip_prefix(close) {
            let value = if mapping {
                Value::Object(entries)
            } else {
                Value::Array(items)
            };
            return Ok((value, after));
        }
        if mapping {
            let (key, after_key) = flow_key(rest)?;
            let after_key = after_key.trim_start();
            let Some(after_colon) = after_key.strip_prefix(':') else {
                return Err(format!("a flow entry needs `key: value`, got {rest:?}"));
            };
            let (value, after_value) = flow_value(after_colon.trim_start(), depth + 1)?;
            if entries.insert(key, value).is_some() {
                return Err("duplicate key in a flow collection".to_string());
            }
            rest = after_value.trim_start();
        } else {
            let (value, after_value) = flow_value(rest, depth + 1)?;
            items.push(value);
            rest = after_value.trim_start();
        }
        if let Some(after) = rest.strip_prefix(',') {
            rest = after.trim_start();
        } else if !rest.is_empty() && !rest.starts_with(close) {
            return Err(format!("expected `,` or `{close}` in a flow collection"));
        }
    }
}

/// One key inside a flow mapping: a quoted or plain scalar ending at `:`.
fn flow_key(text: &str) -> Result<(String, &str), String> {
    match text.as_bytes()[0] {
        b'\'' => single_quoted(text),
        b'"' => double_quoted(text),
        _ => {
            let end = text.find(':').ok_or("a flow entry needs `key: value`")?;
            let key = text[..end].trim_end();
            if key.is_empty() {
                return Err("empty key in a flow collection".to_string());
            }
            Ok((key.to_string(), &text[end..]))
        }
    }
}

/// One value inside a flow collection, nested `depth` levels down: a nested
/// collection, a quoted or plain scalar, or nothing at all when a
/// delimiter comes first. A plain scalar meets the same rules as one in
/// block position, comments included.
fn flow_value(text: &str, depth: usize) -> Result<(Value, &str), String> {
    let text = text.trim_start();
    if let Some(what) = unsupported(text) {
        return Err(what);
    }
    if text.is_empty() {
        return Err("a value is missing in the flow collection".to_string());
    }
    if text.starts_with(',') || text.starts_with('}') || text.starts_with(']') {
        return Ok((Value::Null, text));
    }
    match text.as_bytes()[0] {
        b'{' | b'[' => flow_collection(text, depth + 1),
        b'\'' => single_quoted(text).map(|(value, rest)| (Value::String(value), rest)),
        b'"' => double_quoted(text).map(|(value, rest)| (Value::String(value), rest)),
        _ => {
            let end = text.find([',', '}', ']']).unwrap_or(text.len());
            let raw = text[..end].trim_end();
            if raw.is_empty() {
                return Err("a value is missing in the flow collection".to_string());
            }
            let value = plain_value(raw)?;
            Ok((value, &text[end..]))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // -------------------------------------------------------------- strip

    #[test]
    fn a_file_without_frontmatter_is_untouched() {
        assert_eq!(strip("## Summary\n\nBody.\n"), "## Summary\n\nBody.\n");
    }

    #[test]
    fn a_leading_block_is_dropped() {
        assert_eq!(strip("---\na: 1\n---\n\nbody\n"), "body\n");
    }

    #[test]
    fn blank_lines_after_the_block_are_separator() {
        assert_eq!(strip("---\na: 1\n---\n\n\nbody\n"), "body\n");
    }

    #[test]
    fn a_body_that_leads_with_a_blank_line_keeps_it_when_theres_no_block() {
        assert_eq!(strip("\nbody\n"), "\nbody\n");
    }

    #[test]
    fn an_unterminated_block_is_not_frontmatter() {
        let text = "---\na: 1\nbody\n";
        assert_eq!(strip(text), text);
    }

    #[test]
    fn an_empty_block_strips_to_nothing() {
        assert_eq!(strip("---\n---\n\n"), "");
    }

    #[test]
    fn the_closing_fence_must_stand_alone() {
        let text = "---\na: 1\n--- extra\nbody\n";
        assert_eq!(strip(text), text);
    }

    #[test]
    fn content_is_byte_preserved() {
        assert_eq!(strip("a\nb"), "a\nb");
        assert_eq!(strip("a\nb\n"), "a\nb\n");
    }

    /// A block that would not parse still strips: rendering works with the
    /// default frontmatter layer off whatever the source carries.
    #[test]
    fn a_block_that_does_not_parse_still_strips() {
        let text = "---\n- not\n  a mapping\n---\n\nbody\n";
        assert_eq!(strip(text), "body\n");
        assert!(split(text).is_err());
    }

    // -------------------------------------------------------------- split

    #[test]
    fn no_block_means_no_fields() {
        let (map, body) = split("## Summary\n").unwrap();
        assert!(map.is_empty());
        assert_eq!(body, "## Summary\n");
    }

    #[test]
    fn fields_and_body_come_back_separately() {
        let (map, body) = split("---\ndescription: Keep safe.\n---\n\n## Summary\n").unwrap();
        assert_eq!(
            map.get("description"),
            Some(&Value::String("Keep safe.".into()))
        );
        assert_eq!(body, "## Summary\n");
    }

    #[test]
    fn core_scalars_keep_their_types() {
        let (map, _) = split("---\nn: 3\nf: 1.5\nb: true\nz: null\ns: text\n---\n").unwrap();
        assert_eq!(map.get("n"), Some(&json!(3)));
        assert_eq!(map.get("f"), Some(&json!(1.5)));
        assert_eq!(map.get("b"), Some(&json!(true)));
        assert_eq!(map.get("z"), Some(&json!(null)));
        assert_eq!(map.get("s"), Some(&json!("text")));
    }

    #[test]
    fn quoted_scalars_round_trip_their_escapes() {
        let (map, _) = split("---\na: 'it''s'\nb: \"a\\nb\"\n---\n").unwrap();
        assert_eq!(map.get("a"), Some(&json!("it's")));
        assert_eq!(map.get("b"), Some(&json!("a\nb")));
    }

    #[test]
    fn a_colon_inside_a_value_is_not_a_separator() {
        let (map, _) = split("---\ndescription: 'a: b'\n---\n").unwrap();
        assert_eq!(map.get("description"), Some(&json!("a: b")));
    }

    #[test]
    fn a_colon_inside_a_plain_url_is_no_ones_separator() {
        let (map, _) = split("---\nurl: https://example.com/x\n---\n").unwrap();
        assert_eq!(map.get("url"), Some(&json!("https://example.com/x")));
    }

    #[test]
    fn keys_that_need_quoting_parse() {
        let (map, _) = split("---\n'true': 1\n---\n").unwrap();
        assert_eq!(map.get("true"), Some(&json!(1)));
    }

    #[test]
    fn an_empty_value_is_null() {
        let (map, _) = split("---\na:\nb: c\n---\n").unwrap();
        assert_eq!(map.get("a"), Some(&json!(null)));
        assert_eq!(map.get("b"), Some(&json!("c")));
    }

    // ----------------------------------------------------- nested values

    #[test]
    fn nested_mappings_parse() {
        let (map, _) = split("---\na:\n  b: 1\n  c: two\n---\n").unwrap();
        assert_eq!(map.get("a"), Some(&json!({"b": 1, "c": "two"})));
    }

    /// The Agent Skills shape: `metadata` as a nested mapping with a
    /// sequence inside it.
    #[test]
    fn agent_skills_metadata_parses() {
        let (map, _) = split(
            "---\nname: tdd\ndescription: Test first.\nmetadata:\n  license: MIT\n  tags:\n    - testing\n    - refactor\n---\n",
        )
        .unwrap();
        assert_eq!(map.get("name"), Some(&json!("tdd")));
        assert_eq!(
            map.get("metadata"),
            Some(&json!({"license": "MIT", "tags": ["testing", "refactor"]}))
        );
    }

    #[test]
    fn sequences_may_sit_at_their_keys_indent() {
        let (map, _) = split("---\ntags:\n- a\n- b\nnext: 1\n---\n").unwrap();
        assert_eq!(map.get("tags"), Some(&json!(["a", "b"])));
        assert_eq!(map.get("next"), Some(&json!(1)));
    }

    #[test]
    fn inline_mappings_and_sequences_parse() {
        let (map, _) = split("---\nempty: {}\nlist: [a, b]\nmap: {k: v}\nnone: []\n---\n").unwrap();
        assert_eq!(map.get("empty"), Some(&json!({})));
        assert_eq!(map.get("list"), Some(&json!(["a", "b"])));
        assert_eq!(map.get("map"), Some(&json!({"k": "v"})));
        assert_eq!(map.get("none"), Some(&json!([])));
    }

    #[test]
    fn a_mapping_may_start_on_a_sequence_item_line() {
        let (map, _) = split("---\nlist:\n  - a: 1\n  - b: 2\n---\n").unwrap();
        assert_eq!(map.get("list"), Some(&json!([{"a": 1}, {"b": 2}])));
    }

    #[test]
    fn a_flow_collection_may_be_a_whole_sequence_item() {
        let (map, _) = split("---\nlist:\n  - {a: 1}\n  - [x, y]\n---\n").unwrap();
        assert_eq!(map.get("list"), Some(&json!([{"a": 1}, ["x", "y"]])));
    }

    #[test]
    fn sequences_nest_inside_items() {
        let (map, _) = split("---\nmatrix:\n  - - 1\n    - 2\n---\n").unwrap();
        assert_eq!(map.get("matrix"), Some(&json!([[1, 2]])));
    }

    #[test]
    fn scalar_items_and_null_items_parse() {
        let (map, _) = split("---\nlist:\n  - plain\n  -\n  - 'quoted'\n---\n").unwrap();
        assert_eq!(map.get("list"), Some(&json!(["plain", null, "quoted"])));
    }

    /// The whole point: what parses also re-emits, so the values survive
    /// the round trip through the engine's own emitter.
    #[test]
    fn a_nested_block_round_trips_through_the_emitter() {
        let block = "---\ndescription: Test first.\nmetadata:\n  license: MIT\n  tags:\n    - testing\nname: tdd\n---\n";
        let text = format!("{block}\nbody\n");
        let (map, body) = split(&text).unwrap();
        let emitted = crate::yaml_emit::mapping_to_yaml(&map);
        assert_eq!(
            format!("---\n{emitted}---\n\n{body}"),
            "---\ndescription: Test first.\nmetadata:\n  license: MIT\n  tags:\n    - testing\nname: tdd\n---\n\nbody\n"
        );
    }

    // ------------------------------------------------------------ refusals

    #[test]
    fn duplicate_keys_are_refused() {
        let message = split("---\na: 1\na: 2\n---\n").unwrap_err();
        assert!(message.contains("duplicate key"), "{message}");
        assert!(message.contains("line 2"), "{message}");
    }

    #[test]
    fn duplicate_keys_in_a_nested_mapping_are_refused() {
        let message = split("---\na:\n  b: 1\n  b: 2\n---\n").unwrap_err();
        assert!(message.contains("duplicate key"), "{message}");
        assert!(message.contains("line 3"), "{message}");
    }

    #[test]
    fn a_line_without_a_colon_is_refused() {
        let message = split("---\njust words\n---\n").unwrap_err();
        assert!(message.contains("no `:`"), "{message}");
        assert!(message.contains("line 1"), "{message}");
    }

    #[test]
    fn an_unterminated_quote_is_refused() {
        let message = split("---\na: 'oops\n---\n").unwrap_err();
        assert!(message.contains("unterminated"), "{message}");
    }

    #[test]
    fn indentation_after_a_scalar_is_refused() {
        // A plain value never continues onto the next line here.
        let message = split("---\na: 1\n  b: 2\n---\n").unwrap_err();
        assert!(message.contains("unexpected indentation"), "{message}");
        assert!(message.contains("line 2"), "{message}");
    }

    #[test]
    fn a_top_level_sequence_is_refused() {
        let message = split("---\n- a\n- b\n---\n").unwrap_err();
        assert!(message.contains("is a mapping"), "{message}");
    }

    #[test]
    fn a_top_level_flow_collection_is_refused() {
        let message = split("---\n[a, b]\n---\n").unwrap_err();
        assert!(message.contains("is a mapping"), "{message}");
    }

    #[test]
    fn an_unterminated_flow_collection_is_refused() {
        let message = split("---\na: [1, 2\n---\n").unwrap_err();
        assert!(
            message.contains("unterminated flow collection"),
            "{message}"
        );
    }

    #[test]
    fn unsupported_values_are_refused_by_name() {
        for (text, needle, offending) in [
            ("a: &anchor x", "an anchor", "&anchor x"),
            ("a: *alias", "an alias", "*alias"),
            ("a: !!str x", "a tag", "!!str x"),
            ("a: |", "a block scalar", "|"),
            ("a: >", "a block scalar", ">"),
        ] {
            let message = split(&format!("---\n{text}\n---\n")).unwrap_err();
            assert!(message.contains(needle), "{text}: {message}");
            // The offending text is named beside the construct.
            assert!(message.contains(offending), "{text}: {message}");
        }
    }

    #[test]
    fn comments_are_refused_wherever_they_appear() {
        for text in [
            "# a comment",
            "a: 1 # trailing",
            "a: b #c",
            "a: # the value is a comment",
            "a: [x # comment]",
            "a: {k: v # comment}",
        ] {
            let message = split(&format!("---\n{text}\n---\n")).unwrap_err();
            assert!(message.contains("comment"), "{text}: {message}");
        }
    }

    /// Nesting past the limit is a named refusal, not a crash: a
    /// pathological block cannot take the process down.
    #[test]
    fn pathologically_deep_nesting_is_refused_not_crashed() {
        let deep_flow = format!(
            "---\na: {}{}\n---\n",
            "[".repeat(MAX_DEPTH * 2),
            "]".repeat(MAX_DEPTH * 2)
        );
        let message = split(&deep_flow).unwrap_err();
        assert!(message.contains(TOO_DEEP), "{message}");
        assert!(message.contains("line 1"), "{message}");

        let mut deep_block = String::from("---\na:\n");
        for level in 0..MAX_DEPTH * 2 {
            deep_block.push_str(&"  ".repeat(level + 1));
            deep_block.push_str("k:\n");
        }
        deep_block.push_str("---\n");
        let message = split(&deep_block).unwrap_err();
        assert!(message.contains(TOO_DEEP), "{message}");
    }

    #[test]
    fn a_tab_in_indentation_is_refused() {
        let message = split("---\na:\n\tb: 1\n---\n").unwrap_err();
        assert!(message.contains("tab"), "{message}");
    }

    #[test]
    fn a_sequence_may_not_share_its_keys_line() {
        let message = split("---\na: - x\n---\n").unwrap_err();
        assert!(
            message.contains("may not start on its key's line"),
            "{message}"
        );
    }

    #[test]
    fn an_inconsistently_indented_block_is_refused() {
        let message = split("---\n  a: 1\nb: 2\n---\n").unwrap_err();
        assert!(message.contains("inconsistent indentation"), "{message}");
    }

    #[test]
    fn an_unterminated_block_is_body_not_an_error() {
        let (map, body) = split("---\na: 1\nbody\n").unwrap();
        assert!(map.is_empty());
        assert_eq!(body, "---\na: 1\nbody\n");
    }
}
