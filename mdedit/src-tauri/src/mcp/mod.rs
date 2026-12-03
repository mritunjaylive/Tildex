use ignore::WalkBuilder;
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::fs as stdfs;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::fs::atomic_write;
use crate::fs::commands::ApprovedPaths;
use crate::search::commands::{build_workspace_index_sync, find_in_folder_sync};

const MCP_PROTOCOL_VERSION: &str = "2024-11-05";

#[derive(Debug, Deserialize)]
struct JsonRpcRequest {
    #[allow(dead_code)]
    jsonrpc: Option<String>,
    #[serde(default)]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

#[derive(Debug, Serialize)]
struct OutlineHeading {
    level: u8,
    line: usize,
    text: String,
}

/// Context for handling Model Context Protocol requests scoped strictly to one workspace.
pub struct McpServer {
    workspace_root: PathBuf,
    approved: ApprovedPaths,
    readonly: bool,
}

impl McpServer {
    /// Initialize a new MCP server bound strictly to `workspace_path`.
    pub fn new(workspace_path: &str, readonly: bool) -> Result<Self, String> {
        let approved = ApprovedPaths::for_workspace_only(workspace_path)?;
        let workspace_root = approved
            .workspace_root()
            .ok_or_else(|| "Workspace root failed to resolve.".to_string())?;
        Ok(Self {
            workspace_root,
            approved,
            readonly,
        })
    }

    /// Resolve a user-supplied relative or absolute path strictly within `workspace_root`.
    fn resolve_and_validate(&self, raw: &str, allow_new_leaf: bool) -> Result<PathBuf, String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.contains('\0') {
            return Err("Path cannot be empty or contain NUL bytes.".to_string());
        }
        let candidate = Path::new(trimmed);
        if candidate
            .components()
            .any(|c| matches!(c, Component::ParentDir))
        {
            return Err("Path traversal ('..') is not allowed.".to_string());
        }
        let full = if candidate.is_absolute() {
            candidate.to_path_buf()
        } else {
            self.workspace_root.join(candidate)
        };
        self.approved
            .validate(&full.to_string_lossy(), allow_new_leaf)
    }

    fn to_relative_slash(&self, path: &Path) -> String {
        path.strip_prefix(&self.workspace_root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/")
    }

    /// Handle one JSON-RPC 2.0 message line. Returns `Ok(Some(json_line))` for requests,
    /// `Ok(None)` for notifications, or a JSON-RPC error response for invalid JSON.
    pub fn handle_line(&self, line: &str) -> Option<String> {
        let req: JsonRpcRequest = match serde_json::from_str(line) {
            Ok(r) => r,
            Err(e) => {
                let err = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": {
                        "code": -32700,
                        "message": format!("Parse error: {e}")
                    }
                });
                return serde_json::to_string(&err).ok();
            }
        };

        // Notifications have no id (or are `notifications/*` without id)
        if req.id.is_none() || req.method.starts_with("notifications/") {
            return None;
        }
        let id = req.id.unwrap_or(Value::Null);

        let response = match req.method.as_str() {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": MCP_PROTOCOL_VERSION,
                    "capabilities": {
                        "tools": {}
                    },
                    "serverInfo": {
                        "name": "tildex-mcp",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            }),
            "ping" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {}
            }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "tools": tool_definitions()
                }
            }),
            "tools/call" => {
                let tool_name = req
                    .params
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let args = req
                    .params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));

                match self.call_tool(tool_name, &args) {
                    Ok(text) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{ "type": "text", "text": text }],
                            "isError": false
                        }
                    }),
                    Err(msg) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{ "type": "text", "text": msg }],
                            "isError": true
                        }
                    }),
                }
            }
            other => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {
                    "code": -32601,
                    "message": format!("Method not found: {other}")
                }
            }),
        };

        serde_json::to_string(&response).ok()
    }

    fn call_tool(&self, name: &str, args: &Value) -> Result<String, String> {
        match name {
            "list_notes" => self.tool_list_notes(args),
            "read_note" => self.tool_read_note(args),
            "read_outline" => self.tool_read_outline(args),
            "search_notes" => self.tool_search_notes(args),
            "get_workspace_graph" => self.tool_get_workspace_graph(),
            "write_note" => {
                if self.readonly {
                    return Err("Refused: Tildex MCP server is running with --mcp-readonly.".to_string());
                }
                self.tool_write_note(args)
            }
            "append_to_daily_note" => {
                if self.readonly {
                    return Err("Refused: Tildex MCP server is running with --mcp-readonly.".to_string());
                }
                self.tool_append_to_daily_note(args)
            }
            _ => Err(format!("Unknown MCP tool: {name}")),
        }
    }

    fn tool_list_notes(&self, args: &Value) -> Result<String, String> {
        let folder_arg = args.get("folder").and_then(|v| v.as_str()).unwrap_or("");
        let target_dir = if folder_arg.trim().is_empty() {
            self.workspace_root.clone()
        } else {
            let dir = self.resolve_and_validate(folder_arg, false)?;
            if !dir.is_dir() {
                return Err(format!("Target folder is not a directory: {folder_arg}"));
            }
            dir
        };

        let mut notes: Vec<String> = Vec::new();
        let walker = WalkBuilder::new(&target_dir)
            .hidden(true)
            .ignore(true)
            .git_ignore(true)
            .build();

        for entry in walker.flatten() {
            let p = entry.path();
            if p.is_dir() {
                continue;
            }
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            if matches!(ext.as_str(), "md" | "markdown" | "mdown" | "txt") {
                notes.push(self.to_relative_slash(p));
                if notes.len() >= 5000 {
                    break;
                }
            }
        }
        notes.sort();

        serde_json::to_string_pretty(&json!({
            "workspace": self.workspace_root.to_string_lossy(),
            "count": notes.len(),
            "notes": notes
        }))
        .map_err(|e| e.to_string())
    }

    fn tool_read_note(&self, args: &Value) -> Result<String, String> {
        let path_str = args
            .get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Missing required argument: 'path'.".to_string())?;
        let canon = self.resolve_and_validate(path_str, false)?;
        stdfs::read_to_string(&canon).map_err(|e| format!("Failed to read '{}': {e}", path_str))
    }

    fn tool_read_outline(&self, args: &Value) -> Result<String, String> {
        let path_str = args
            .get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Missing required argument: 'path'.".to_string())?;
        let canon = self.resolve_and_validate(path_str, false)?;
        let content =
            stdfs::read_to_string(&canon).map_err(|e| format!("Failed to read '{}': {e}", path_str))?;

        let headings = extract_headings(&content);
        serde_json::to_string_pretty(&json!({
            "path": self.to_relative_slash(&canon),
            "headings": headings
        }))
        .map_err(|e| e.to_string())
    }

    fn tool_search_notes(&self, args: &Value) -> Result<String, String> {
        let query = args
            .get("query")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Missing required argument: 'query'.".to_string())?;
        let case_sensitive = args
            .get("case_sensitive")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let use_regex = args
            .get("use_regex")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let ws_str = self.workspace_root.to_string_lossy().into_owned();
        let raw_results = find_in_folder_sync(&ws_str, query, case_sensitive, use_regex)?;
        let matches: Vec<Value> = raw_results
            .into_iter()
            .map(|r| {
                let rel = self.to_relative_slash(Path::new(&r.file));
                json!({
                    "file": rel,
                    "line": r.line_number,
                    "text": r.line_text
                })
            })
            .collect();

        serde_json::to_string_pretty(&json!({
            "query": query,
            "count": matches.len(),
            "matches": matches
        }))
        .map_err(|e| e.to_string())
    }

    fn tool_get_workspace_graph(&self) -> Result<String, String> {
        let ws_str = self.workspace_root.to_string_lossy().into_owned();
        let idx = build_workspace_index_sync(&ws_str)?;

        let mut stem_map: BTreeMap<String, String> = BTreeMap::new();
        for note in &idx.notes {
            let rel = note.relative_path.replace('\\', "/");
            stem_map.insert(note.name.to_lowercase(), rel);
        }

        let mut nodes: Vec<Value> = Vec::with_capacity(idx.notes.len());
        let mut edges: Vec<Value> = Vec::new();
        let mut seen_edges: HashSet<(String, String)> = HashSet::new();

        for note in &idx.notes {
            let from_rel = note.relative_path.replace('\\', "/");
            nodes.push(json!({
                "id": from_rel,
                "name": note.name,
                "tags": note.tags,
            }));
            for link in &note.wiki_links {
                let norm_target = link.target.trim().trim_end_matches(".md").to_lowercase();
                let to_rel = stem_map
                    .get(&norm_target)
                    .cloned()
                    .unwrap_or_else(|| format!("unresolved:{}", link.target));
                if seen_edges.insert((from_rel.clone(), to_rel.clone())) {
                    edges.push(json!({
                        "source": from_rel,
                        "target": to_rel,
                        "line": link.line_number + 1
                    }));
                }
            }
        }

        serde_json::to_string_pretty(&json!({
            "node_count": nodes.len(),
            "edge_count": edges.len(),
            "nodes": nodes,
            "edges": edges
        }))
        .map_err(|e| e.to_string())
    }

    fn tool_write_note(&self, args: &Value) -> Result<String, String> {
        let path_str = args
            .get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Missing required argument: 'path'.".to_string())?;
        let content = args
            .get("content")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Missing required argument: 'content'.".to_string())?;

        let canon = self.resolve_and_validate(path_str, true)?;
        if let Some(parent) = canon.parent() {
            if !parent.exists() {
                stdfs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create parent directories: {e}"))?;
            }
        }
        atomic_write(&canon, content)
            .map_err(|e| format!("Failed to write '{}': {e}", path_str))?;

        Ok(format!(
            "Wrote {} ({} bytes).",
            self.to_relative_slash(&canon),
            content.len()
        ))
    }

    fn tool_append_to_daily_note(&self, args: &Value) -> Result<String, String> {
        let entry = args
            .get("entry")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "Missing required argument: 'entry'.".to_string())?;
        let heading = args
            .get("heading")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty());

        let date_str = if let Some(d) = args.get("date").and_then(|v| v.as_str()) {
            let trimmed = d.trim();
            if !is_valid_iso_date(trimmed) {
                return Err("Invalid 'date': expected YYYY-MM-DD.".to_string());
            }
            trimmed.to_string()
        } else {
            today_iso_utc()
        };

        let rel_path = format!("Daily/{date_str}.md");
        let canon = self.resolve_and_validate(&rel_path, true)?;
        if let Some(parent) = canon.parent() {
            if !parent.exists() {
                stdfs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create Daily directory: {e}"))?;
            }
        }

        let existing = if canon.exists() {
            stdfs::read_to_string(&canon).map_err(|e| format!("Failed to read daily note: {e}"))?
        } else {
            format!("# {date_str}\n\n")
        };

        let next_content = append_entry_under_heading(&existing, entry, heading);
        atomic_write(&canon, &next_content)
            .map_err(|e| format!("Failed to update daily note: {e}"))?;

        Ok(format!("Appended entry to {rel_path}."))
    }
}

/// Run the blocking stdio MCP JSON-RPC 2.0 loop until EOF.
pub fn run_stdio_server(workspace_path: &str, readonly: bool) -> Result<(), String> {
    let server = McpServer::new(workspace_path, readonly)?;
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let reader = BufReader::new(stdin.lock());
    let mut writer = BufWriter::new(stdout.lock());

    for line_res in reader.lines() {
        let line = match line_res {
            Ok(l) => l,
            Err(e) => return Err(format!("Failed reading stdin: {e}")),
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(reply) = server.handle_line(trimmed) {
            if let Err(e) = writeln!(writer, "{reply}").and_then(|_| writer.flush()) {
                return Err(format!("Failed writing stdout: {e}"));
            }
        }
    }
    Ok(())
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "list_notes",
            "description": "List Markdown and plain-text notes in the workspace (or an optional subfolder).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "folder": {
                        "type": "string",
                        "description": "Optional subfolder relative to the workspace root."
                    }
                }
            }
        },
        {
            "name": "read_note",
            "description": "Read the full UTF-8 contents of a note within the workspace.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "Workspace-relative (or workspace-contained) file path."
                    }
                },
                "required": ["path"]
            }
        },
        {
            "name": "read_outline",
            "description": "Extract all Markdown headings (level, 1-based line number, text) from a note.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "Workspace-relative (or workspace-contained) file path."
                    }
                },
                "required": ["path"]
            }
        },
        {
            "name": "search_notes",
            "description": "Full-text or regex search across all Markdown and plain-text notes in the workspace.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Search text or regex pattern." },
                    "case_sensitive": { "type": "boolean", "description": "Case-sensitive search (default false)." },
                    "use_regex": { "type": "boolean", "description": "Treat query as regular expression (default false)." }
                },
                "required": ["query"]
            }
        },
        {
            "name": "get_workspace_graph",
            "description": "Return all workspace notes (nodes + tags) and [[wiki-link]] connections (edges).",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "write_note",
            "description": "Create or overwrite a note inside the workspace using atomic writes (disabled with --mcp-readonly).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Workspace-relative path of the note to write." },
                    "content": { "type": "string", "description": "Full Markdown or text content." }
                },
                "required": ["path", "content"]
            }
        },
        {
            "name": "append_to_daily_note",
            "description": "Append text to Daily/YYYY-MM-DD.md (optional heading section and ISO date; disabled with --mcp-readonly).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "entry": { "type": "string", "description": "Text or list item to append." },
                    "heading": { "type": "string", "description": "Optional Markdown section heading (e.g. '## Notes')." },
                    "date": { "type": "string", "description": "Optional YYYY-MM-DD date (defaults to today UTC)." }
                },
                "required": ["entry"]
            }
        }
    ])
}

fn extract_headings(markdown: &str) -> Vec<OutlineHeading> {
    let mut headings = Vec::new();
    let mut cur_level: Option<u8> = None;
    let mut cur_line: usize = 1;
    let mut cur_text = String::new();

    // Compute line start byte offsets so each heading gets its accurate 1-based line number.
    let mut line_starts: Vec<usize> = vec![0];
    for (idx, b) in markdown.bytes().enumerate() {
        if b == b'\n' {
            line_starts.push(idx + 1);
        }
    }
    let byte_to_line = |offset: usize| -> usize {
        match line_starts.binary_search(&offset) {
            Ok(i) => i + 1,
            Err(i) => i,
        }
    };

    for (event, range) in Parser::new(markdown).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                cur_level = Some(match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6,
                });
                cur_line = byte_to_line(range.start);
                cur_text.clear();
            }
            Event::Text(t) | Event::Code(t) if cur_level.is_some() => {
                cur_text.push_str(&t);
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(level) = cur_level.take() {
                    let trimmed = cur_text.trim().to_string();
                    if !trimmed.is_empty() {
                        headings.push(OutlineHeading {
                            level,
                            line: cur_line,
                            text: trimmed,
                        });
                    }
                    cur_text.clear();
                }
            }
            _ => {}
        }
    }
    headings
}

fn is_valid_iso_date(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
}

fn today_iso_utc() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    // Howard Hinnant civil_from_days algorithm (epoch 1970-01-01)
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    format!("{year:04}-{m:02}-{d:02}")
}

fn append_entry_under_heading(existing: &str, entry: &str, heading: Option<&str>) -> String {
    let entry_clean = entry.trim_end();
    if let Some(h) = heading {
        let lines: Vec<&str> = existing.lines().collect();
        let target_norm = h.trim_start_matches('#').trim().to_lowercase();
        let mut insert_at: Option<usize> = None;

        for (i, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            let matches_heading = trimmed == h
                || (trimmed.starts_with('#')
                    && trimmed.trim_start_matches('#').trim().to_lowercase() == target_norm);
            if matches_heading {
                let target_level = trimmed.chars().take_while(|&c| c == '#').count().max(1);
                insert_at = Some(lines.len());
                for (j, next) in lines.iter().enumerate().skip(i + 1) {
                    let nt = next.trim();
                    if nt.starts_with('#') {
                        let lvl = nt.chars().take_while(|&c| c == '#').count();
                        if lvl <= target_level {
                            insert_at = Some(j);
                            break;
                        }
                    }
                }
                break;
            }
        }

        if let Some(pos) = insert_at {
            let mut out: Vec<String> = lines.iter().map(|s| s.to_string()).collect();
            let mut insert_idx = pos;
            while insert_idx > 0 && out[insert_idx - 1].trim().is_empty() {
                insert_idx -= 1;
            }
            out.insert(insert_idx, entry_clean.to_string());
            let mut joined = out.join("\n");
            if !joined.ends_with('\n') {
                joined.push('\n');
            }
            return joined;
        }

        let heading_line = if h.starts_with('#') {
            h.to_string()
        } else {
            format!("## {h}")
        };
        let mut out = existing.trim_end().to_string();
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        out.push_str(&heading_line);
        out.push('\n');
        out.push_str(entry_clean);
        out.push('\n');
        return out;
    }

    let mut out = existing.trim_end().to_string();
    if !out.is_empty() {
        out.push('\n');
    }
    out.push_str(entry_clean);
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_ws(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "tildex_mcp_test_{name}_{}_{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = stdfs::remove_dir_all(&dir);
        stdfs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_mcp_initialize_and_tools_list() {
        let ws = temp_ws("init");
        let server = McpServer::new(&ws.to_string_lossy(), false).unwrap();

        let init_reply = server
            .handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#)
            .unwrap();
        let init_val: Value = serde_json::from_str(&init_reply).unwrap();
        assert_eq!(init_val["result"]["protocolVersion"], MCP_PROTOCOL_VERSION);
        assert_eq!(init_val["result"]["serverInfo"]["name"], "tildex-mcp");

        // Notification produces no reply
        assert!(server
            .handle_line(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
            .is_none());

        let list_reply = server
            .handle_line(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)
            .unwrap();
        let list_val: Value = serde_json::from_str(&list_reply).unwrap();
        let tools = list_val["result"]["tools"].as_array().unwrap();
        let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
        for expected in [
            "list_notes",
            "read_note",
            "read_outline",
            "search_notes",
            "get_workspace_graph",
            "write_note",
            "append_to_daily_note",
        ] {
            assert!(names.contains(&expected), "Missing tool {expected}");
        }

        let _ = stdfs::remove_dir_all(&ws);
    }

    #[test]
    fn test_mcp_tools_read_write_search_graph_and_security() {
        let ws = temp_ws("ops");
        stdfs::write(
            ws.join("alpha.md"),
            "# Alpha\n\nHello [[beta]] #project\n\n## Details\nSome unique_mcp_token here.\n",
        )
        .unwrap();
        stdfs::write(ws.join("beta.md"), "# Beta\n\nBack to [[alpha]].\n").unwrap();

        let outside = temp_ws("outside");
        let outside_file = outside.join("secret.md");
        stdfs::write(&outside_file, "TOP SECRET").unwrap();

        let server = McpServer::new(&ws.to_string_lossy(), false).unwrap();

        // read_note + read_outline
        let read_res = server
            .handle_line(r#"{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"read_note","arguments":{"path":"alpha.md"}}}"#)
            .unwrap();
        let read_val: Value = serde_json::from_str(&read_res).unwrap();
        assert_eq!(read_val["result"]["isError"], false);
        assert!(read_val["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("unique_mcp_token"));

        let outline_res = server
            .handle_line(r#"{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"read_outline","arguments":{"path":"alpha.md"}}}"#)
            .unwrap();
        let outline_val: Value = serde_json::from_str(&outline_res).unwrap();
        assert!(outline_val["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("\"Details\""));

        // search_notes
        let search_res = server
            .handle_line(r#"{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"search_notes","arguments":{"query":"unique_mcp_token"}}}"#)
            .unwrap();
        let search_val: Value = serde_json::from_str(&search_res).unwrap();
        assert!(search_val["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("alpha.md"));

        // get_workspace_graph
        let graph_res = server
            .handle_line(r#"{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"get_workspace_graph","arguments":{}}}"#)
            .unwrap();
        let graph_val: Value = serde_json::from_str(&graph_res).unwrap();
        let graph_text = graph_val["result"]["content"][0]["text"].as_str().unwrap();
        assert!(graph_text.contains("beta.md"));

        // Path traversal & outside-workspace rejection
        let trav_res = server
            .handle_line(r#"{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"read_note","arguments":{"path":"../secret.md"}}}"#)
            .unwrap();
        let trav_val: Value = serde_json::from_str(&trav_res).unwrap();
        assert_eq!(trav_val["result"]["isError"], true);

        let outside_req = json!({
            "jsonrpc": "2.0",
            "id": 15,
            "method": "tools/call",
            "params": {
                "name": "read_note",
                "arguments": { "path": outside_file.to_string_lossy() }
            }
        });
        let out_res = server.handle_line(&outside_req.to_string()).unwrap();
        let out_val: Value = serde_json::from_str(&out_res).unwrap();
        assert_eq!(out_val["result"]["isError"], true);

        // write_note + append_to_daily_note
        let write_res = server
            .handle_line(r##"{"jsonrpc":"2.0","id":16,"method":"tools/call","params":{"name":"write_note","arguments":{"path":"sub/created.md","content":"# Created"}}}"##)
            .unwrap();
        let write_val: Value = serde_json::from_str(&write_res).unwrap();
        assert_eq!(write_val["result"]["isError"], false);
        assert_eq!(stdfs::read_to_string(ws.join("sub/created.md")).unwrap(), "# Created");

        let daily_res = server
            .handle_line(r###"{"jsonrpc":"2.0","id":17,"method":"tools/call","params":{"name":"append_to_daily_note","arguments":{"entry":"- Shipped MCP","heading":"## Log","date":"2026-12-03"}}}"###)
            .unwrap();
        let daily_val: Value = serde_json::from_str(&daily_res).unwrap();
        assert_eq!(daily_val["result"]["isError"], false);
        let daily_txt = stdfs::read_to_string(ws.join("Daily/2026-12-03.md")).unwrap();
        assert!(daily_txt.contains("## Log"));
        assert!(daily_txt.contains("- Shipped MCP"));

        // Readonly mode rejects writes cleanly
        let ro_server = McpServer::new(&ws.to_string_lossy(), true).unwrap();
        let ro_write = ro_server
            .handle_line(r#"{"jsonrpc":"2.0","id":18,"method":"tools/call","params":{"name":"write_note","arguments":{"path":"ro.md","content":"nope"}}}"#)
            .unwrap();
        let ro_write_val: Value = serde_json::from_str(&ro_write).unwrap();
        assert_eq!(ro_write_val["result"]["isError"], true);

        let ro_daily = ro_server
            .handle_line(r#"{"jsonrpc":"2.0","id":19,"method":"tools/call","params":{"name":"append_to_daily_note","arguments":{"entry":"nope"}}}"#)
            .unwrap();
        let ro_daily_val: Value = serde_json::from_str(&ro_daily).unwrap();
        assert_eq!(ro_daily_val["result"]["isError"], true);

        let _ = stdfs::remove_dir_all(&ws);
        let _ = stdfs::remove_dir_all(&outside);
    }
}
