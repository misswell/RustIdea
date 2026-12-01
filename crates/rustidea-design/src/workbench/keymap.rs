//! The pinned OpenIDEA IntelliJ macOS keymap, keyed by action id.

use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(serde::Deserialize)]
struct KeymapFile {
    source_commit: String,
    bindings: BTreeMap<String, Vec<String>>,
}

static KEYMAP: OnceLock<KeymapFile> = OnceLock::new();

fn keymap() -> &'static KeymapFile {
    KEYMAP.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../third_party/openidea/keymap.json"))
            .expect("pinned OpenIDEA keymap")
    })
}

pub fn openidea_bindings(action_id: &str) -> Option<&'static [String]> {
    keymap().bindings.get(action_id).map(Vec::as_slice)
}

pub fn openidea_keymap_source_commit() -> &'static str {
    &keymap().source_commit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_keymap_keeps_intellij_macos_shortcuts() {
        assert_eq!(
            openidea_bindings("navigate.searchEverywhere").unwrap(),
            ["Shift Shift"]
        );
        assert_eq!(openidea_bindings("file.save").unwrap(), ["Meta+S"]);
        assert_eq!(openidea_bindings("find.usages").unwrap(), ["Alt+F7"]);
        assert_eq!(openidea_keymap_source_commit().len(), 40);
    }
}
