//! Editing the acceptance criteria of one issue in `feature_list.json`.
//!
//! The editable form is a small document, one group per checklist task:
//!
//! ```text
//! ## Move the cursor
//! - Arrows move it.
//!
//! ## General
//! - Tests pass.
//! ```
//!
//! Only the edited entry is rewritten; the rest of the file keeps its bytes.
use std::fs::OpenOptions;
use std::io::Write;
use std::ops::Range;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{anyhow, bail, Context, Result};
use serde::de::IgnoredAny;
use serde_json::{json, Value};

const FILE: &str = "feature_list.json";
const GENERAL: &str = "General";

/// Checklist texts of an issue body, as written.
fn tasks(body: &str) -> Vec<String> {
    body.lines()
        .filter_map(|line| {
            let rest = line.trim_start().strip_prefix("- [")?;
            let mut chars = rest.chars();
            matches!(chars.next()?, ' ' | 'x' | 'X').then_some(())?;
            Some(chars.as_str().strip_prefix(']')?.trim().to_string())
        })
        // A bare box names no group.
        .filter(|task| !task.is_empty())
        .collect()
}

fn same_task(a: &str, b: &str) -> bool {
    a.replace('`', "").trim() == b.replace('`', "").trim()
}

fn read(dir: &Path) -> Result<Option<String>> {
    match std::fs::read_to_string(dir.join(FILE)) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).context(FILE),
    }
}

/// Parsed file and the position of the entry of `number` in `features`.
fn find(text: &str, number: u64) -> Result<(Value, Option<usize>)> {
    let json: Value = serde_json::from_str(text).context(FILE)?;
    let features = json["features"]
        .as_array()
        .ok_or_else(|| anyhow!("{FILE}: no \"features\" list"))?;
    let found: Vec<usize> = (0..features.len())
        .filter(|i| features[*i]["issue"].as_u64() == Some(number))
        .collect();
    if found.len() > 1 {
        bail!("{FILE}: several entries for issue #{number}");
    }
    let at = found.first().copied();
    Ok((json, at))
}

/// The document for issue `number`, whose body is `body`.
pub fn document(dir: &Path, number: u64, body: &str) -> Result<String> {
    let mut entry = Value::Null;
    if let Some(text) = read(dir)? {
        let (json, at) = find(&text, number)?;
        if let Some(i) = at {
            entry = json["features"][i].clone();
        }
    }
    let mut all: Vec<String> = vec![];
    for criterion in entry["acceptance"].as_array().into_iter().flatten() {
        // Skipping one would shift the positions and delete it on save.
        let Some(criterion) = criterion.as_str() else {
            bail!("{FILE}: a criterion of issue #{number} is not text");
        };
        // One criterion per line.
        all.push(criterion.replace(['\r', '\n'], " "));
    }
    let mut groups: Vec<(String, Vec<usize>)> =
        tasks(body).into_iter().map(|t| (t, vec![])).collect();
    for (task, positions) in entry["task_acceptance"].as_object().into_iter().flatten() {
        let tied = positions
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|n| n.as_u64()?.checked_sub(1).map(|i| i as usize))
            .filter(|i| *i < all.len());
        match groups.iter_mut().find(|(t, _)| same_task(t, task)) {
            Some(group) => group.1.extend(tied),
            // Kept, although the checklist no longer has it.
            None => groups.push((task.clone(), tied.collect())),
        }
    }
    let general = (0..all.len())
        .filter(|i| !groups.iter().any(|(_, tied)| tied.contains(i)))
        .collect();
    groups.push((GENERAL.to_string(), general));
    let blocks: Vec<String> = groups
        .iter()
        .map(|(task, tied)| {
            let mut block = format!("## {task}\n");
            for i in tied {
                block.push_str(&format!("- {}\n", all[*i]));
            }
            block
        })
        .collect();
    Ok(blocks.join("\n"))
}

struct Parsed {
    acceptance: Vec<String>,
    /// `(task, positions)`, positions starting at 1.
    by_task: Vec<(String, Vec<usize>)>,
}

fn parse(document: &str) -> Result<Parsed> {
    let mut out = Parsed {
        acceptance: vec![],
        by_task: vec![],
    };
    let mut task: Option<String> = None;
    for (number, line) in document.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(header) = line.strip_prefix("## ") {
            let header = header.trim();
            task = (header != GENERAL).then(|| header.to_string());
            continue;
        }
        let Some(criterion) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) else {
            bail!("line {}: expected `## task` or `- criterion`", number + 1);
        };
        let criterion = criterion.trim().to_string();
        let position = match out.acceptance.iter().position(|c| *c == criterion) {
            Some(i) => i + 1,
            None => {
                out.acceptance.push(criterion);
                out.acceptance.len()
            }
        };
        if let Some(task) = &task {
            match out.by_task.iter_mut().find(|(t, _)| t == task) {
                Some((_, tied)) => tied.push(position),
                None => out.by_task.push((task.clone(), vec![position])),
            }
        }
    }
    Ok(out)
}

/// The issue whose criteria are being saved; `title` and `status` are used
/// only when it has no entry yet.
pub struct Target<'a> {
    pub number: u64,
    pub body: &'a str,
    pub title: &'a str,
    pub status: &'a str,
}

/// Saves `edited` over the document as it was `opened`. Refuses when the file
/// changed in between.
pub fn save(dir: &Path, target: &Target, opened: &str, edited: &str) -> Result<()> {
    let &Target {
        number,
        body,
        title,
        status,
    } = target;
    let parsed = parse(edited)?;
    // An untouched document must not reorder or reformat anything.
    if edited.trim() == opened.trim() {
        return Ok(());
    }
    if document(dir, number, body)?.trim() != opened.trim() {
        bail!("{FILE} changed since you opened it: Esc, then open the criteria again");
    }
    let text = match read(dir)? {
        Some(text) => text,
        None => {
            let project = dir.file_name().unwrap_or_default().to_string_lossy();
            format!(
                "{{\n  \"project\": {},\n  \"rules\": {{ \"one_feature_at_a_time\": true }},\n  \"features\": []\n}}\n",
                json!(project)
            )
        }
    };
    let (json, at) = find(&text, number)?;
    let root = members(&text, skip(&text, 0))?;
    let features = &root
        .iter()
        .find(|m| m.key == "features")
        .context("features")?
        .value;
    let entries = items(&text, features.start)?;
    let new = match at {
        Some(i) => update(&text, &entries[i], &parsed)?,
        None => {
            let id = json["features"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|f| f["id"].as_u64())
                .max()
                .unwrap_or(0)
                + 1;
            let entry = format!(
                "    {{\n      \"id\": {id},\n      \"title\": {},\n      \"issue\": {number},\n      \"acceptance\": {},{}\n      \"status\": {}\n    }}",
                json!(title),
                list(&parsed.acceptance, "      "),
                match map(&parsed.by_task, "      ") {
                    Some(m) => format!("\n      \"task_acceptance\": {m},"),
                    None => String::new(),
                },
                json!(status)
            );
            let (at, lead) = match entries.last() {
                Some(last) => (last.end, ",\n"),
                None => (features.start + 1, "\n"),
            };
            let tail = if entries.is_empty() { "\n  " } else { "" };
            format!("{}{lead}{entry}{tail}{}", &text[..at], &text[at..])
        }
    };
    serde_json::from_str::<IgnoredAny>(&new).context("refusing to write broken JSON")?;
    replace(dir, &new)
}

/// Writes aside and renames, so a failure never leaves half a file. The aside
/// file is always new: a link planted in the repository is not followed.
fn replace(dir: &Path, text: &str) -> Result<()> {
    let file = dir.join(FILE);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let aside = dir.join(format!(".{FILE}.{}.{stamp}", std::process::id()));
    let mut out = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&aside)
        .context(FILE)?;
    let written = out.write_all(text.as_bytes()).and_then(|()| {
        if let Ok(meta) = std::fs::metadata(&file) {
            out.set_permissions(meta.permissions())?;
        }
        std::fs::rename(&aside, &file)
    });
    if written.is_err() {
        let _ = std::fs::remove_file(&aside);
    }
    written.context(FILE)
}

/// `text` with the criteria of the entry at `entry` replaced.
fn update(text: &str, entry: &Range<usize>, parsed: &Parsed) -> Result<String> {
    let fields = members(text, entry.start)?;
    let find = |key: &str| fields.iter().position(|m| m.key == key);
    let anchor = find("acceptance").unwrap_or(fields.len().checked_sub(1).context("empty entry")?);
    let line = text[..fields[anchor].key_at]
        .rfind('\n')
        .map_or(0, |i| i + 1);
    let indent: String = text[line..]
        .chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .collect();
    let acceptance = list(&parsed.acceptance, &indent);
    let by_task = map(&parsed.by_task, &indent);
    let mut edits: Vec<(Range<usize>, String)> = vec![];
    let mut appended = String::new();
    match find("acceptance") {
        Some(i) => edits.push((fields[i].value.clone(), acceptance)),
        None => appended.push_str(&format!(",\n{indent}\"acceptance\": {acceptance}")),
    }
    match (find("task_acceptance"), by_task) {
        (Some(i), Some(by_task)) => edits.push((fields[i].value.clone(), by_task)),
        // Drop the member together with its comma.
        (Some(i), None) if i > 0 => {
            edits.push((fields[i - 1].value.end..fields[i].value.end, String::new()))
        }
        (Some(i), None) => {
            let next = fields.get(i + 1).map_or(fields[i].value.end, |m| m.key_at);
            edits.push((fields[i].key_at..next, String::new()));
        }
        (None, Some(by_task)) => {
            appended.push_str(&format!(",\n{indent}\"task_acceptance\": {by_task}"))
        }
        (None, None) => {}
    }
    if !appended.is_empty() {
        let at = fields[anchor].value.end;
        edits.push((at..at, appended));
    }
    edits.sort_by_key(|(r, _)| (r.start, r.end));
    let mut out = text.to_string();
    for (range, new) in edits.into_iter().rev() {
        out.replace_range(range, &new);
    }
    Ok(out)
}

fn list(items: &[String], indent: &str) -> String {
    if items.is_empty() {
        return "[]".into();
    }
    let lines: Vec<String> = items
        .iter()
        .map(|c| format!("{indent}  {}", json!(c)))
        .collect();
    format!("[\n{}\n{indent}]", lines.join(",\n"))
}

fn map(by_task: &[(String, Vec<usize>)], indent: &str) -> Option<String> {
    if by_task.is_empty() {
        return None;
    }
    let lines: Vec<String> = by_task
        .iter()
        .map(|(task, tied)| {
            let tied: Vec<String> = tied.iter().map(ToString::to_string).collect();
            format!("{indent}  {}: [{}]", json!(task), tied.join(", "))
        })
        .collect();
    Some(format!("{{\n{}\n{indent}}}", lines.join(",\n")))
}

struct Member {
    key: String,
    key_at: usize,
    value: Range<usize>,
}

/// First position at or after `at` that is not blank or a separator.
fn skip(text: &str, at: usize) -> usize {
    text[at..]
        .find(|c: char| !c.is_whitespace() && c != ',' && c != ':')
        .map_or(text.len(), |i| at + i)
}

/// End of the JSON value that starts at `at`.
fn value_end(text: &str, at: usize) -> Result<usize> {
    let mut stream = serde_json::Deserializer::from_str(&text[at..]).into_iter::<IgnoredAny>();
    stream.next().context("missing value")??;
    Ok(at + stream.byte_offset())
}

/// Members of the object whose `{` is at `at`.
fn members(text: &str, at: usize) -> Result<Vec<Member>> {
    let mut out = vec![];
    let mut pos = skip(text, at + 1);
    while !text[pos..].starts_with('}') {
        let key_end = value_end(text, pos)?;
        let key = serde_json::from_str(&text[pos..key_end])?;
        let start = skip(text, key_end);
        let end = value_end(text, start)?;
        out.push(Member {
            key,
            key_at: pos,
            value: start..end,
        });
        pos = skip(text, end);
    }
    Ok(out)
}

/// Spans of the items of the array whose `[` is at `at`.
fn items(text: &str, at: usize) -> Result<Vec<Range<usize>>> {
    let mut out = vec![];
    let mut pos = skip(text, at + 1);
    while !text[pos..].starts_with(']') {
        let end = value_end(text, pos)?;
        out.push(pos..end);
        pos = skip(text, end);
    }
    Ok(out)
}
