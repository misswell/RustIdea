//! Asset source for the workbench: OpenIDEA icons plus Zed's bundled assets.
use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

pub struct WorkbenchAssets;

impl AssetSource for WorkbenchAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(name) = path
            .strip_prefix("openidea/")
            .and_then(|path| path.strip_suffix(".svg"))
            && let Some(bytes) = crate::icons_generated::load(name)
        {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut entries = assets::Assets.list(path)?;
        if path.is_empty() || "openidea".starts_with(path) {
            entries.extend(
                crate::icons_generated::ICONS
                    .iter()
                    .map(|(name, _)| SharedString::from(format!("openidea/{name}.svg"))),
            );
        }
        Ok(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_openidea_icon_loads_through_the_asset_source() {
        for (name, bytes) in crate::icons_generated::ICONS {
            assert!(!bytes.is_empty(), "{name} is empty");
            let loaded = WorkbenchAssets
                .load(&format!("openidea/{name}.svg"))
                .expect("asset load")
                .expect("icon exists");
            assert_eq!(loaded.len(), bytes.len(), "{name} was not served");
        }
    }

    #[test]
    fn zed_assets_still_fall_through() {
        let font = WorkbenchAssets
            .load("fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf")
            .expect("asset load");
        assert!(font.is_some(), "Zed fonts must remain available");
    }
}
