//! The exact tool-window set registered by the pinned OpenIDEA app.

use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolWindowData {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub anchor: String,
    #[serde(default)]
    pub secondary: bool,
    #[serde(default)]
    pub stripe: Option<String>,
    #[serde(default)]
    pub order: Option<f32>,
    #[serde(default)]
    pub session_content: bool,
    #[serde(default = "default_true")]
    pub requires_project: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Deserialize)]
struct ToolWindowFile {
    source_commit: String,
    #[serde(rename = "toolWindows")]
    tool_windows: Vec<ToolWindowData>,
}

static TOOL_WINDOWS: OnceLock<ToolWindowFile> = OnceLock::new();

fn file() -> &'static ToolWindowFile {
    TOOL_WINDOWS.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../third_party/openidea/toolwindows.json"
        ))
        .expect("pinned OpenIDEA tool windows")
    })
}

pub fn openidea_tool_windows_data() -> &'static [ToolWindowData] {
    &file().tool_windows
}

pub fn openidea_tool_windows_source_commit() -> &'static str {
    &file().source_commit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_tool_windows_use_upstream_ids_and_orders() {
        let windows = openidea_tool_windows_data();
        assert_eq!(windows.len(), 33);
        assert_eq!(windows[0].id, "notifications");
        assert_eq!(windows[0].icon, "bell");
        assert!(windows.iter().any(|window| window.id == "pullRequests"));
        assert!(windows.iter().any(|window| window.id == "remoteHost"));
        assert!(windows.iter().any(|window| window.order == Some(0.5)));
        assert_eq!(openidea_tool_windows_source_commit().len(), 40);
    }
}
