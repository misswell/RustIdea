//! Translates the OpenIDEA editor/terminal palette into the Zed theme Zed's
//! editor renderer consumes. The workbench chrome paints OpenIDEA semantics
//! directly; this adapter exists only because Zed owns editor text painting.

use std::sync::Arc;

use crate::theme::ThemeMode;
use ::theme::{SyntaxTheme, Theme};
use gpui::{HighlightStyle, Hsla, hsla};
use rustidea_design::color::Color;
use rustidea_design::editor_theme::EditorTheme;
use rustidea_design::{Contrast, Density, Semantics, TokenSet};

fn ink(color: Color) -> Hsla {
    let (h, s, l, a) = color.to_hsla();
    hsla(h, s, l, a)
}

pub fn apply(theme: &mut Theme, mode: ThemeMode) {
    let semantics = Semantics::from_tokens(TokenSet::new(
        mode.design_mode(),
        Contrast::Normal,
        Density::Regular,
    ));
    let editor = EditorTheme::from_semantics(&semantics);
    let colors = &mut theme.styles.colors;

    colors.border = ink(semantics.line.border);
    colors.border_variant = ink(semantics.line.border);
    colors.border_focused = ink(semantics.status.accent);
    colors.border_selected = ink(semantics.status.accent);
    colors.surface_background = ink(semantics.surface.island);
    colors.background = ink(semantics.surface.frame);
    colors.elevated_surface_background = ink(semantics.surface.elevated);
    colors.element_background = ink(semantics.surface.elevated);
    colors.element_hover = ink(semantics.surface.stripe_hover);
    colors.element_active = ink(semantics.surface.stripe_selected);
    colors.element_selected = ink(semantics.surface.tab_selected);
    colors.element_selection_background = ink(semantics.surface.tab_selected);
    colors.ghost_element_hover = ink(semantics.surface.stripe_hover);
    colors.ghost_element_active = ink(semantics.surface.stripe_selected);
    colors.ghost_element_selected = ink(semantics.surface.tab_selected);
    colors.text = ink(semantics.text.fg);
    colors.text_muted = ink(semantics.text.muted);
    colors.text_placeholder = ink(semantics.text.faint);
    colors.text_disabled = ink(semantics.text.faint);
    colors.text_accent = ink(semantics.status.accent);
    colors.icon = ink(semantics.text.fg);
    colors.icon_muted = ink(semantics.text.muted);
    colors.icon_disabled = ink(semantics.text.faint);
    colors.icon_placeholder = ink(semantics.text.faint);
    colors.icon_accent = ink(semantics.status.accent);

    colors.editor_background = ink(editor.background);
    colors.editor_foreground = ink(editor.foreground);
    colors.editor_gutter_background = ink(editor.gutter_background);
    colors.editor_subheader_background = ink(semantics.surface.island);
    colors.editor_active_line_background = ink(editor.current_line);
    colors.editor_highlighted_line_background = ink(semantics.editor.line_highlight);
    colors.editor_line_number = ink(editor.line_number);
    colors.editor_active_line_number = ink(editor.line_number_current);
    colors.editor_hover_line_number = ink(editor.line_number_current);
    colors.editor_invisible = ink(editor.whitespace);
    colors.editor_indent_guide = ink(editor.indent_guide);
    colors.editor_indent_guide_active = ink(editor.indent_guide_active);
    colors.editor_document_highlight_read_background = ink(editor.identifier_under_caret);
    colors.editor_document_highlight_write_background = ink(editor.identifier_under_caret_write);
    colors.editor_document_highlight_bracket_background = ink(editor.matched_brace);
    colors.search_match_background = ink(editor.search_match);
    colors.search_active_match_background = ink(editor.search_match_current);
    colors.version_control_added = ink(semantics.vcs.added);
    colors.version_control_deleted = ink(semantics.vcs.deleted);
    colors.version_control_modified = ink(semantics.vcs.modified);
    colors.version_control_conflict = ink(semantics.vcs.conflict);
    colors.version_control_ignored = ink(semantics.vcs.ignored);
    // OpenIDEA light theme: --scrollbar-thumb (#00000033),
    // --scrollbar-thumb-hover (#00000080).
    colors.scrollbar_thumb_background = hsla(0., 0., 0., 0.2);
    colors.scrollbar_thumb_hover_background = hsla(0., 0., 0., 0.502);
    colors.scrollbar_thumb_active_background = hsla(0., 0., 0., 0.502);
    colors.scrollbar_thumb_border = gpui::transparent_black();
    colors.scrollbar_track_background = gpui::transparent_black();
    colors.scrollbar_track_border = gpui::transparent_black();

    colors.terminal_background = ink(editor.background);
    colors.terminal_foreground = ink(editor.foreground);
    colors.terminal_bright_foreground = ink(editor.foreground);
    colors.terminal_dim_foreground = ink(semantics.text.muted);
    colors.terminal_ansi_background = ink(editor.background);
    let terminal = &semantics.terminal;
    colors.terminal_ansi_black = ink(terminal.black);
    colors.terminal_ansi_bright_black = ink(terminal.bright_black);
    colors.terminal_ansi_dim_black = ink(terminal.bright_black);
    colors.terminal_ansi_red = ink(terminal.red);
    colors.terminal_ansi_bright_red = ink(terminal.bright_red);
    colors.terminal_ansi_dim_red = ink(terminal.bright_red);
    colors.terminal_ansi_green = ink(terminal.green);
    colors.terminal_ansi_bright_green = ink(terminal.bright_green);
    colors.terminal_ansi_dim_green = ink(terminal.bright_green);
    colors.terminal_ansi_yellow = ink(terminal.yellow);
    colors.terminal_ansi_bright_yellow = ink(terminal.bright_yellow);
    colors.terminal_ansi_dim_yellow = ink(terminal.bright_yellow);
    colors.terminal_ansi_blue = ink(terminal.blue);
    colors.terminal_ansi_bright_blue = ink(terminal.bright_blue);
    colors.terminal_ansi_dim_blue = ink(terminal.bright_blue);
    colors.terminal_ansi_magenta = ink(terminal.magenta);
    colors.terminal_ansi_bright_magenta = ink(terminal.bright_magenta);
    colors.terminal_ansi_dim_magenta = ink(terminal.bright_magenta);
    colors.terminal_ansi_cyan = ink(terminal.cyan);
    colors.terminal_ansi_bright_cyan = ink(terminal.bright_cyan);
    colors.terminal_ansi_dim_cyan = ink(terminal.bright_cyan);
    colors.terminal_ansi_white = ink(terminal.white);
    colors.terminal_ansi_bright_white = ink(terminal.bright_white);
    colors.terminal_ansi_dim_white = ink(terminal.bright_white);

    let status = &mut theme.styles.status;
    status.error = ink(semantics.status.danger);
    status.error_background = ink(semantics.surface.elevated);
    status.warning = ink(semantics.status.warning);
    status.warning_background = ink(editor.warning_background);
    status.info = ink(semantics.status.accent);
    status.info_background = ink(semantics.status.accent_soft);
    status.success = ink(semantics.status.success);
    status.success_background = ink(semantics.surface.elevated);
    status.hint = ink(semantics.text.faint);
    status.hint_background = ink(semantics.surface.elevated);

    let names = [
        "keyword",
        "keyword.control",
        "modifier",
        "string",
        "string.special",
        "regexp",
        "docstring",
        "type",
        "type.builtin",
        "namespace",
        "function",
        "function.method",
        "function.call",
        "function.method.call",
        "number",
        "number.float",
        "boolean",
        "constant",
        "constant.builtin",
        "property",
        "property.definition",
        "variable",
        "variable.builtin",
        "parameter",
        "self",
        "self.keyword",
        "comment",
        "comment.doc",
        "annotation",
        "attribute",
        "tag",
        "escape",
        "builtin",
        "predefined",
        "punctuation",
        "operator",
        "invalid",
        "todo",
    ];
    let captures = names.into_iter().map(|name| {
        let color = editor.syntax(&semantics, name);
        (
            name.to_owned(),
            HighlightStyle {
                color: Some(ink(color)),
                ..Default::default()
            },
        )
    });
    theme.styles.syntax = Arc::new(SyntaxTheme::new(captures));
}
