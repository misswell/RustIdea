//! OpenIDEA workbench semantics shared by the native shell and tests.

mod actions_generated;
pub mod keymap;
pub mod layout;
pub mod menu;
pub mod registry;
pub mod toolwindows;

pub use keymap::{openidea_bindings, openidea_keymap_source_commit};
pub use layout::{
    AnchorSizes, AnchorSplits, LayoutSnapshot, LayoutState, SlotRecord, ToolWindowAnchor,
    ToolWindowPlacement, ToolWindowSlot, ToolWindowViewMode, slot_of,
};
pub use menu::{MenuNode, openidea_menu, openidea_menu_source_commit};
pub use registry::{
    ActionContribution, Align, Contributions, EditorKindContribution, MenuGroupContribution,
    OverlayContribution, Registry, SettingsPageContribution, StatusItemContribution,
    TitleItemContribution, ToolWindowContribution, openidea_tool_windows,
};
pub use toolwindows::{
    ToolWindowData, openidea_tool_windows_data, openidea_tool_windows_source_commit,
};
