//! Bundled agent skills for vmcraft (CRAFT_SKILLS_AND_CHAT_STANDARD).
//!
//! Skills live under `skills/<name>/SKILL.md` in the repo, are embedded at
//! compile time with `include_str!`, and are served via:
//! - MCP `resources/list` + `resources/read` (`skill://<name>/SKILL.md`)
//! - MCP tool `vmcraft_skill_read`
//! - CLI `vmcraft-mcp skills list|show|export`
//! - In-app Help > Bundled Skills and Chat preprompt.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy)]
pub struct BundledSkill {
    pub name: &'static str,
    pub description: &'static str,
    pub uri: &'static str,
    pub markdown: &'static str,
}

const WORKFLOW_MD: &str = include_str!("../../../skills/vmcraft-workflow/SKILL.md");

pub const SKILLS: &[BundledSkill] = &[BundledSkill {
    name: "vmcraft-workflow",
    description: "Operate VirtualBox, Hyper-V, and Firecracker VMs safely through vmcraft CLI and MCP tools, including snapshots, cloning, guest exec, clean-room detonation, and naked-PC testing.",
    uri: "skill://vmcraft-workflow/SKILL.md",
    markdown: WORKFLOW_MD,
}];

pub fn list_skills() -> &'static [BundledSkill] {
    SKILLS
}

pub fn find_by_name(name: &str) -> Option<&'static BundledSkill> {
    let q = name.trim();
    SKILLS.iter().find(|s| s.name == q || s.uri == q)
}

pub fn find_by_uri(uri: &str) -> Option<&'static BundledSkill> {
    let q = uri.trim();
    SKILLS.iter().find(|s| s.uri == q)
}

/// Parse simple YAML frontmatter (`name` and `description`) from a SKILL.md string.
pub fn parse_frontmatter(md: &str) -> Option<(String, String)> {
    let rest = md
        .strip_prefix("---\n")
        .or_else(|| md.strip_prefix("---\r\n"))?;
    let end = rest.find("\n---").or_else(|| rest.find("\r\n---"))?;
    let header = &rest[..end];
    let mut name = String::new();
    let mut desc = String::new();
    for line in header.lines() {
        let trimmed = line.trim();
        if let Some(v) = trimmed.strip_prefix("name:") {
            name = v.trim().trim_matches('"').trim_matches('\'').to_string();
        } else if let Some(v) = trimmed.strip_prefix("description:") {
            desc = v.trim().trim_matches('"').trim_matches('\'').to_string();
        }
    }
    if name.is_empty() || desc.is_empty() {
        None
    } else {
        Some((name, desc))
    }
}

/// MCP `resources/list` payload.
pub fn mcp_resources_list() -> Value {
    let resources: Vec<Value> = SKILLS
        .iter()
        .map(|s| {
            json!({
                "uri": s.uri,
                "name": s.name,
                "description": s.description,
                "mimeType": "text/markdown",
            })
        })
        .collect();
    json!({ "resources": resources })
}

/// MCP `resources/read` payload. Returns `Err(-32002)` for unknown URIs.
pub fn mcp_resources_read(uri: &str) -> Result<Value, (i64, String)> {
    let Some(skill) = find_by_uri(uri) else {
        return Err((-32002, format!("Resource not found: {uri}")));
    };
    Ok(json!({
        "contents": [{
            "uri": skill.uri,
            "mimeType": "text/markdown",
            "text": skill.markdown,
        }]
    }))
}

/// Export all bundled skills to `<dest>/<skill.name>/SKILL.md`.
pub fn export_skills(dest: &Path) -> Result<Vec<PathBuf>, String> {
    let mut written = Vec::new();
    for skill in SKILLS {
        let dir = dest.join(skill.name);
        std::fs::create_dir_all(&dir).map_err(|e| format!("create dir {}: {e}", dir.display()))?;
        let file = dir.join("SKILL.md");
        std::fs::write(&file, skill.markdown)
            .map_err(|e| format!("write {}: {e}", file.display()))?;
        written.push(file);
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_skills_have_valid_frontmatter_size_and_ascii_dashes() {
        assert!(!SKILLS.is_empty());
        for s in SKILLS {
            assert!(
                s.markdown.len() <= 12 * 1024,
                "skill {} exceeds 12 KB limit",
                s.name
            );
            assert!(
                !s.markdown.contains('\u{2014}'),
                "skill {} contains forbidden em dash",
                s.name
            );
            let parsed = parse_frontmatter(s.markdown);
            assert!(
                parsed.is_some(),
                "skill {} missing valid frontmatter",
                s.name
            );
            if let Some((n, d)) = parsed {
                assert_eq!(n, s.name);
                assert!(!d.is_empty());
            }
        }
    }

    #[test]
    fn mcp_resources_list_and_read_work_and_unknown_returns_32002() {
        let list = mcp_resources_list();
        let arr = list
            .get("resources")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        assert_eq!(arr, SKILLS.len());

        let ok = mcp_resources_read("skill://vmcraft-workflow/SKILL.md");
        assert!(ok.is_ok());

        let missing = mcp_resources_read("skill://does-not-exist/SKILL.md");
        assert!(matches!(missing, Err((-32002, _))));
    }

    #[test]
    fn export_skills_writes_skill_markdown() {
        let tmp = std::env::temp_dir().join(format!("vmcraft-skills-test-{}", std::process::id()));
        let res = export_skills(&tmp);
        assert!(res.is_ok(), "export failed: {res:?}");
        let expected = tmp.join("vmcraft-workflow").join("SKILL.md");
        assert!(expected.exists());
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
