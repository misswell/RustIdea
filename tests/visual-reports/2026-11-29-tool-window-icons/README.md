# Tool-window stripe and icon evidence

Real macOS capture of the native workbench, 1600×900 logical pixels, light
theme, project `/Users/guofeng/Code/cscec3b/tg-tenant-fork`.

The reference remains the pinned OpenIDEA build at
`cc5d9d95e4f97a033c97b4a4753047db3b3d1a73`. This report covers the first
tool-window-stripe slice; it is not a visual-parity pass.

## Capture

[`rustidea-tool-window-stripe-1600x900.png`](rustidea-tool-window-stripe-1600x900.png)

## Ported

- The 27 text abbreviations were replaced with the pinned OpenIDEA SVG assets.
  The native asset source serves them and falls through to Zed's fonts and
  themes.
- The stripe follows the generated design metrics: 40 px total width, 30 px
  buttons, 4 px outer padding, 6 px island gap, 10 px vertical button gap and
  20 px icons.
- The Project island starts at x=40 with a 240 px width, 10 px radius and the
  measured 6 px gap to the editor.
- The island has the OpenIDEA 40 px header, with the active tool window's icon
  and title.
- Selection and hover use `stripe-selected` and `stripe-hover`, not an invented
  accent palette.

Measured from the capture: the stripe occupies x=0–39, the Project island
x=40–279, the editor starts at x=286, and the header occupies the first 40 px
of the island.

## Remaining differences

- The native title bar is still 32 px, not OpenIDEA's 40 px workbench title bar.
- Only the left stripe exists. Right and bottom tool-window stripes, primary and
  split areas, the lower stripe group and a "more" affordance are still missing.
- All current `SidebarMode` entries are flattened into one scrollable group.
  The registry and dynamic tool-window lifecycle have not replaced the enum yet.
- The project tree still uses text markers rather than OpenIDEA's file,
  folder, Java, Maven and VCS icon presentation.
- The permanent bottom pane and 24 px status row remain from the experiment
  shell.

These gaps keep the component at **Porting**, not **Parity**.

## Verification

- `cargo check -p rustidea-zed-workbench`
- `cargo test -p rustidea-zed-workbench sidebar_modes_have_unique_titles_and_imported_icons`
- `cargo test -p rustidea-zed-workbench assets::tests`
- Real window capture on an unlocked macOS display
