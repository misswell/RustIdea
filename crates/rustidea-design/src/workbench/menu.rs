//! The pinned OpenIDEA main-menu model.
//!
//! The snapshot is produced from the running app's `menuModel()` command so the
//! native menu uses the same labels, separators and submenu hierarchy as the
//! product, including state-dependent rows.

use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum MenuNode {
    Action {
        id: String,
        label: String,
        #[serde(default)]
        hint: Option<String>,
        #[serde(default)]
        arg: Option<serde_json::Value>,
        #[serde(default)]
        checked: Option<bool>,
    },
    Submenu {
        id: String,
        label: String,
        children: Vec<MenuNode>,
    },
    Separator,
}

impl MenuNode {
    pub fn label(&self) -> Option<&str> {
        match self {
            Self::Action { label, .. } | Self::Submenu { label, .. } => Some(label),
            Self::Separator => None,
        }
    }

    pub fn id(&self) -> Option<&str> {
        match self {
            Self::Action { id, .. } | Self::Submenu { id, .. } => Some(id),
            Self::Separator => None,
        }
    }
}

#[derive(Deserialize)]
struct MenuCatalog {
    source_commit: String,
    menus: Vec<MenuNode>,
}

static MENU: OnceLock<MenuCatalog> = OnceLock::new();

fn catalog() -> &'static MenuCatalog {
    MENU.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../third_party/openidea/menu.json"))
            .expect("pinned OpenIDEA menu model")
    })
}

pub fn openidea_menu() -> &'static [MenuNode] {
    &catalog().menus
}

pub fn openidea_menu_source_commit() -> &'static str {
    &catalog().source_commit
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actions(nodes: &[MenuNode]) -> usize {
        nodes
            .iter()
            .map(|node| match node {
                MenuNode::Action { .. } => 1,
                MenuNode::Submenu { children, .. } => actions(children),
                MenuNode::Separator => 0,
            })
            .sum()
    }

    #[test]
    fn pinned_menu_has_openidea_hierarchy() {
        let menus = openidea_menu();
        let ids: Vec<_> = menus.iter().filter_map(MenuNode::id).collect();
        assert_eq!(
            ids,
            [
                "app", "file", "edit", "view", "navigate", "code", "refactor", "build", "run",
                "git", "tools", "window", "help"
            ]
        );
        assert_eq!(openidea_menu_source_commit().len(), 40);
        assert!(actions(menus) > 300);
    }
}
