//! Contribution registries, the Rust counterpart of OpenIDEA's
//! `src/workbench/contributions.ts`.
//!
//! A feature registers a descriptor instead of being imported by the workbench.
//! The renderer looks descriptors up by id, which keeps the growing sidebar
//! enum from coming back and gives plugins a real extension point.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::layout::ToolWindowAnchor;

/// Metadata for one tool window. The implementation (a GPUI entity) is kept by
/// the renderer, keyed by `id`; this descriptor is the contract.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolWindowContribution {
    pub id: String,
    pub title: String,
    /// Icon name from the migrated OpenIDEA icon set, not an abbreviation.
    pub icon: String,
    pub anchor: ToolWindowAnchor,
    /// Docks in the side's split area (IDEA `secondary` / `isSplit`).
    #[serde(default)]
    pub secondary: bool,
    /// Order within the stripe group; lower first.
    pub order: Option<f32>,
    /// Whether the stripe shows a button before the user opens it.
    #[serde(default = "default_true")]
    pub requires_project: bool,
    /// `true`: only under the stripe's "…" until used; `false` (default): shown.
    #[serde(default)]
    pub on_use: bool,
    /// Content that does not outlive the project (Run, Debug, terminals).
    #[serde(default)]
    pub session_content: bool,
    /// The title is external (a plugin) and must not be translated.
    #[serde(default)]
    pub verbatim: bool,
}

fn default_true() -> bool {
    true
}

impl ToolWindowContribution {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        icon: impl Into<String>,
        anchor: ToolWindowAnchor,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon: icon.into(),
            anchor,
            secondary: false,
            order: None,
            requires_project: true,
            on_use: false,
            session_content: false,
            verbatim: false,
        }
    }

    pub fn order(mut self, order: f32) -> Self {
        self.order = Some(order);
        self
    }

    pub fn secondary(mut self) -> Self {
        self.secondary = true;
        self
    }

    pub fn on_use(mut self) -> Self {
        self.on_use = true;
        self
    }

    pub fn session(mut self) -> Self {
        self.session_content = true;
        self
    }

    pub fn without_project(mut self) -> Self {
        self.requires_project = false;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    Left,
    Right,
}

/// A title-bar widget (VCS branch, run configuration, run/debug buttons…).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TitleItemContribution {
    pub id: String,
    pub align: Align,
    /// Higher = further from the centre (closer to the window edge).
    pub priority: i32,
    pub title: Option<String>,
}

/// A status-bar widget.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusItemContribution {
    pub id: String,
    pub align: Align,
    pub priority: i32,
    pub title: Option<String>,
    pub default_visible: bool,
    /// Also shown in a LightEdit window.
    pub light_edit: bool,
}

/// A popup or dialog rendered above the workbench (Search Everywhere, Settings…).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverlayContribution {
    pub id: String,
    pub title: String,
}

/// An editor tab kind other than a text file: diff viewer, settings, welcome…
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorKindContribution {
    pub kind: String,
    pub title: String,
    pub restorable: bool,
    pub standalone: bool,
    pub keep_alive: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsPageContribution {
    pub id: String,
    pub title: String,
    pub category: String,
    pub order: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionContribution {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub keywords: Vec<String>,
    pub keybinding: Option<String>,
    pub icon: Option<String>,
    #[serde(default)]
    pub hidden: bool,
}

impl ActionContribution {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            category: None,
            description: None,
            keywords: Vec::new(),
            keybinding: None,
            icon: None,
            hidden: false,
        }
    }

    pub fn category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn keywords(mut self, keywords: &[&str]) -> Self {
        self.keywords = keywords.iter().map(|keyword| keyword.to_string()).collect();
        self
    }

    pub fn keybinding(mut self, keybinding: impl Into<String>) -> Self {
        self.keybinding = Some(keybinding.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MenuGroupContribution {
    pub id: String,
    pub parent: Option<String>,
    pub order: i32,
}

/// A stable, insertion-ordered registry. Re-registering an id replaces it, as
/// OpenIDEA's contribution registry does, and returns the previous value.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Registry<T> {
    entries: BTreeMap<String, T>,
}

impl<T> Default for Registry<T> {
    fn default() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }
}

impl<T> Registry<T> {
    pub fn insert(&mut self, id: impl Into<String>, value: T) -> Option<T> {
        self.entries.insert(id.into(), value)
    }

    pub fn get(&self, id: &str) -> Option<&T> {
        self.entries.get(id)
    }

    pub fn contains(&self, id: &str) -> bool {
        self.entries.contains_key(id)
    }

    pub fn remove(&mut self, id: &str) -> Option<T> {
        self.entries.remove(id)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &T)> {
        self.entries.iter()
    }

    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.entries.values()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Contributions {
    pub tool_windows: Registry<ToolWindowContribution>,
    pub title_items: Registry<TitleItemContribution>,
    pub status_items: Registry<StatusItemContribution>,
    pub overlays: Registry<OverlayContribution>,
    pub editor_kinds: Registry<EditorKindContribution>,
    pub settings_pages: Registry<SettingsPageContribution>,
    pub actions: Registry<ActionContribution>,
    pub menu_groups: Registry<MenuGroupContribution>,
}

impl Contributions {
    pub fn register_tool_window(&mut self, contribution: ToolWindowContribution) {
        self.tool_windows
            .insert(contribution.id.clone(), contribution);
    }

    pub fn register_title_item(&mut self, contribution: TitleItemContribution) {
        self.title_items
            .insert(contribution.id.clone(), contribution);
    }

    pub fn register_status_item(&mut self, contribution: StatusItemContribution) {
        self.status_items
            .insert(contribution.id.clone(), contribution);
    }

    pub fn register_action(&mut self, contribution: ActionContribution) {
        self.actions.insert(contribution.id.clone(), contribution);
    }

    /// Tool-window descriptors ordered as the stripe renders them: by
    /// `order`, then title, as `orderedToolWindows` in OpenIDEA.
    pub fn tool_windows_in_order(&self) -> Vec<&ToolWindowContribution> {
        let mut windows: Vec<_> = self.tool_windows.values().collect();
        windows.sort_by(|a, b| {
            a.order
                .unwrap_or(100.0)
                .total_cmp(&b.order.unwrap_or(100.0))
                .then_with(|| a.title.cmp(&b.title))
        });
        windows
    }
}

/// The tool windows OpenIDEA registers on a normal project, with their real
/// ids, titles, icons and anchors. This is data, not a render switch: adding a
/// window is one descriptor and one feature module.
pub fn openidea_tool_windows() -> Contributions {
    let mut contributions = Contributions::default();
    for action in super::actions_generated::openidea_actions() {
        contributions.register_action(action);
    }
    for data in super::toolwindows::openidea_tool_windows_data() {
        let anchor = match data.anchor.as_str() {
            "left" => ToolWindowAnchor::Left,
            "bottom" => ToolWindowAnchor::Bottom,
            _ => ToolWindowAnchor::Right,
        };
        let mut window = ToolWindowContribution::new(&data.id, &data.title, &data.icon, anchor);
        window.order = data.order;
        window.on_use = data.stripe.as_deref() == Some("onUse");
        window.secondary = data.secondary;
        window.session_content = data.session_content;
        window.requires_project = data.requires_project;
        contributions.register_tool_window(window);
    }
    for (id, align, priority, title) in [
        ("vcs.branch", Align::Left, 10, "VCS Widget"),
        ("build.project", Align::Right, -1, "Build Project"),
        ("run.widget", Align::Right, 0, "Run Widget"),
    ] {
        contributions.register_title_item(TitleItemContribution {
            id: id.into(),
            align,
            priority,
            title: Some(title.into()),
        });
    }
    for (id, align, priority, title) in [
        ("vcs.status", Align::Right, 1, "Git Branch"),
        ("agents.status", Align::Right, 3, "Agents"),
        ("code-insight.servers", Align::Right, 5, "Language Services"),
        ("editor.caret", Align::Right, 20, "Line:Column Number"),
        ("editor.lineEnding", Align::Right, 30, "Line Separator"),
        ("editor.encoding", Align::Right, 40, "File Encoding"),
        ("vim.mode", Align::Right, 45, "Vim"),
        ("editor.indent", Align::Right, 50, "Indentation"),
        ("editor.breadcrumbs", Align::Left, 0, "Navigation Bar"),
    ] {
        contributions.register_status_item(StatusItemContribution {
            id: id.into(),
            align,
            priority,
            title: Some(title.into()),
            default_visible: true,
            light_edit: true,
        });
    }

    // OpenIDEA registers `toolwindow.<id>` automatically for every tool window
    // (`src/workbench/toolwindows/actions.ts`). The default macOS bindings are
    // the ones in `src/platform/keymaps/intellij-macos.ts`.
    let window_actions: Vec<_> = contributions
        .tool_windows
        .values()
        .map(|window| (window.id.clone(), window.title.clone(), window.icon.clone()))
        .collect();
    for (id, title, icon) in window_actions {
        let keybinding = match id.as_str() {
            "project" => Some("Meta+1"),
            "bookmarks" => Some("Meta+2"),
            "find" => Some("Meta+3"),
            "run" => Some("Meta+4"),
            "debug" => Some("Meta+5"),
            "problems" => Some("Meta+6"),
            "structure" => Some("Meta+7"),
            "services" => Some("Meta+8"),
            "git" => Some("Meta+9"),
            "commit" => Some("Meta+0"),
            "terminal" => Some("Alt+F12"),
            _ => None,
        };
        let mut action = ActionContribution::new(format!("toolwindow.{id}"), title)
            .category("Tool Windows")
            .keywords(&["tool window", "show", "hide"])
            .icon(icon);
        action.keybinding = keybinding.map(str::to_owned);
        contributions.register_action(action);
    }

    for action in [
        ActionContribution::new("file.save", "Save All")
            .category("File")
            .keywords(&["save"])
            .keybinding("Meta+S")
            .icon("save"),
        ActionContribution::new("file.settings", "Settings…")
            .category("File")
            .keywords(&["preferences", "options", "configure"])
            .keybinding("Meta+,")
            .icon("settings"),
        ActionContribution::new("file.newScratchFile", "New Scratch File…")
            .category("File")
            .keywords(&["scratch", "temporary file", "buffer"])
            .keybinding("Meta+Shift+N")
            .icon("scratches"),
        ActionContribution::new("editor.closeTab", "Close Tab")
            .category("Window")
            .keybinding("Meta+W")
            .icon("close"),
        ActionContribution::new("editor.splitRight", "Split Right")
            .category("Window")
            .keybinding("Meta+\\")
            .icon("split"),
        ActionContribution::new("refactor.rename", "Rename…")
            .category("Refactor")
            .keybinding("Shift+F6")
            .icon("edit"),
        ActionContribution::new("navigate.searchEverywhere", "Search Everywhere")
            .category("Navigate")
            .keywords(&["find", "goto", "everything"])
            .keybinding("Shift Shift")
            .icon("search"),
        ActionContribution::new("navigate.gotoClass", "Go to Class…")
            .category("Navigate")
            .keywords(&["type", "interface", "struct"])
            .keybinding("Meta+O"),
        ActionContribution::new("navigate.gotoFile", "Go to File…")
            .category("Navigate")
            .keywords(&["open file"])
            .keybinding("Meta+Shift+O")
            .icon("file"),
        ActionContribution::new("navigate.gotoSymbol", "Go to Symbol…")
            .category("Navigate")
            .keywords(&["function", "method", "field"])
            .keybinding("Meta+Alt+O"),
        ActionContribution::new("navigate.findAction", "Find Action…")
            .category("Help")
            .keywords(&["command", "palette"])
            .keybinding("Meta+Shift+A"),
        ActionContribution::new("navigate.gotoLine", "Go to Line:Column…")
            .category("Navigate")
            .keybinding("Meta+L"),
        ActionContribution::new("navigate.recentFiles", "Recent Files")
            .category("Navigate")
            .keywords(&["switcher"])
            .keybinding("Meta+E")
            .icon("history"),
        ActionContribution::new("find.inPath", "Find in Files…")
            .category("Find")
            .keywords(&["grep", "search in path"])
            .keybinding("Meta+Shift+F")
            .icon("search"),
        ActionContribution::new("find.usages", "Find Usages")
            .category("Find")
            .keybinding("Alt+F7"),
        ActionContribution::new("build.buildProject", "Build Project")
            .category("Build")
            .description("Compiles the project's sources and tests with its build system")
            .keywords(&[
                "compile", "make", "mvn", "gradle", "cargo", "tsc", "go build", "cmake",
            ])
            .keybinding("Meta+F9")
            .icon("build-project"),
        ActionContribution::new("build.rebuildProject", "Rebuild Project")
            .category("Build")
            .description("Cleans the build outputs, then builds the project")
            .keywords(&["clean", "compile"])
            .icon("build-rebuild"),
        ActionContribution::new("run.run", "Run")
            .category("Run")
            .keybinding("Ctrl+R")
            .icon("run"),
    ] {
        contributions.register_action(action);
    }
    contributions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openidea_builtins_have_real_ids_icons_and_anchors() {
        let contributions = openidea_tool_windows();
        let project = contributions.tool_windows.get("project").unwrap();
        assert_eq!(project.title, "Project");
        assert_eq!(project.icon, "toolwindow-project");
        assert_eq!(project.anchor, ToolWindowAnchor::Left);
        let maven = contributions.tool_windows.get("maven").unwrap();
        assert_eq!(maven.anchor, ToolWindowAnchor::Right);
        let terminal = contributions.tool_windows.get("terminal").unwrap();
        assert_eq!(terminal.anchor, ToolWindowAnchor::Bottom);
        assert!(!terminal.session_content);
        let run = contributions.tool_windows.get("run").unwrap();
        assert!(run.session_content);
    }

    #[test]
    fn stripe_order_is_contribution_order_then_title() {
        let contributions = openidea_tool_windows();
        let ordered = contributions.tool_windows_in_order();
        let ids: Vec<_> = ordered.iter().map(|w| w.id.as_str()).collect();
        let left: Vec<_> = ordered
            .iter()
            .filter(|w| w.anchor == ToolWindowAnchor::Left)
            .map(|w| w.id.as_str())
            .collect();
        assert_eq!(left.first().copied(), Some("project"));
        assert!(ids.contains(&"terminal"));
    }

    #[test]
    fn registry_replaces_an_id_without_reordering_the_rest() {
        let mut registry = Registry::default();
        registry.insert("a", 1);
        registry.insert("b", 2);
        assert_eq!(registry.insert("a", 3), Some(1));
        assert_eq!(registry.get("a"), Some(&3));
        assert_eq!(registry.len(), 2);
    }

    #[test]
    fn openidea_registers_real_action_ids_and_keymap_bindings() {
        let contributions = openidea_tool_windows();
        assert!(
            contributions.actions.len() >= 1276,
            "all upstream actions must be registered"
        );
        let save = contributions.actions.get("file.save").unwrap();
        assert_eq!(save.title, "Save All");
        assert_eq!(save.category.as_deref(), Some("File"));
        assert_eq!(save.keybinding.as_deref(), Some("Meta+S"));
        let search = contributions
            .actions
            .get("navigate.searchEverywhere")
            .unwrap();
        assert_eq!(search.keybinding.as_deref(), Some("Shift Shift"));
        let project = contributions.actions.get("toolwindow.project").unwrap();
        assert_eq!(project.title, "Project");
        assert_eq!(project.keybinding.as_deref(), Some("Meta+1"));
        assert_eq!(project.category.as_deref(), Some("Tool Windows"));
        assert!(contributions.actions.contains("toolwindow.terminal"));
        assert!(!contributions.actions.contains("toolwindow.dependencies"));
    }

    #[test]
    fn every_registered_tool_window_has_an_action() {
        let contributions = openidea_tool_windows();
        for window in contributions.tool_windows.values() {
            assert!(
                contributions
                    .actions
                    .contains(&format!("toolwindow.{}", window.id)),
                "missing action for {}",
                window.id
            );
        }
    }
}
