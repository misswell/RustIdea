# RustIdea UI parity with OpenIDEA

> Specification: OpenIDEA `cc5d9d95e4f97a033c97b4a4753047db3b3d1a73` (0.1.54).
> RustIdea baseline: `583c6b5bfd13d070d20e3f7bc81caa8404de73f3`.
> Zed: `2664a0aa1eae5dabf8f8273c03f88d53061ca7dc`.

> 2026-12-01 checkpoint: the rows below that say "Gap"/"None yet" are the
> historical audit that motivated the rewrite. The current renderer has the
> native TitleBar, tool-window stripes and islands, tab strip, status bar,
> generated OpenIDEA action/menu/keymap/tool-window catalogs, pinned icon and
> font assets, Welcome screen and Code Vision. The shipped reference PNGs were
> taken at `fe3e647`, so `validate-manifest.py` deliberately fails until every
> scenario is recaptured from `cc5d9d95`. No component is VERIFIED yet; the
> current headless comparison of `04-java-editor` reports SSIM 0.895 and is not
> accepted as visual evidence. The known 5 px Code Vision row offset, absent
> real-window captures and unhandled actions remain release-blocking parity
> gaps.

This document is the migration ledger. It records the OpenIDEA source file, the
RustIdea implementation file, the original geometry and behaviour, the data
source, the screenshot evidence and every unresolved difference. A component is
not "done" because it renders: it is done only when the evidence columns are
filled and the two real applications match at the same state.

## Status vocabulary

- **Foundation**: Rust model/tokens exist and are tested. No pixels yet.
- **Porting**: a native renderer exists but has not passed a real screenshot.
- **Parity**: same state as OpenIDEA, screenshot/test evidence recorded.
- **Gap**: deliberately not implemented or blocked; the reason is written down.

No component is marked **Parity** in this revision. The current workbench is a
registry-driven GPUI application, not the early `SidebarMode` shell. It now has
the measured Islands frame, generated action/menu/keymap/tool-window catalogs,
the pinned OpenIDEA icon set and the native editor font stack. It still lacks
real-window evidence, complete action execution and several plugin tool-window
renderers. The reference side is still stale: the shipped captures came from
`fe3e647`, not the pinned 0.1.54 source.

## Renderer prerequisite

The window renderer requires the `font-kit` feature on `gpui_platform`
(`experiments/zed-poc/Cargo.toml`). Without it, GPUI paints quads and borders
in the real window but skips glyph and SVG rasterization: every label and icon
is missing while the layout survives. The headless test does not catch this,
because it uses the software renderer; window captures are the only evidence.
This was the cause of the "empty workbench" captures recorded before
2026-11-28. With the feature enabled, window text renders on macOS 27.2.1 with
the pinned Zed revision `2664a0aa`.

## Component ledger

| OpenIDEA source | RustIdea implementation | Original geometry / behaviour | Data source | Screenshot | Tests | Status / unresolved |
|---|---|---|---|---|---|---|
| `src/styles/tokens.css` | `crates/rustidea-design/src/tokens.rs`, `tokens_generated.rs`, `semantic.rs`, `metrics.rs`; converter `tools/openidea-tokens/generate.py` | 428 dark tokens; light/high-contrast/compact tables; `--h-titlebar 40`, `--h-header 40`, `--h-tab 28`, `--h-row 24`, `--h-statusbar 30`, `--stripe-icon-button 30`, `--island-gap 6`, `--island-radius 10`, `--fs-ui 13`; compact 32/32/24/22/24/24/4/8 | `third_party/openidea/tokens.css` at the pinned commit | `tests/visual-baselines/openidea/01-welcome.png` … `21-light-theme.png` (20 real captures at the pinned build) | `cargo test -p rustidea-design` (28 tests); token hash check in CI | **Foundation.** Full token table generated and tested; `theme.rs` now adapts `Semantics` and must not grow its own palette. The editor scheme still needs to be installed into Zed. |
| `src/workbench/Workbench.tsx` | `experiments/zed-poc/crates/workbench/src/app.rs` (current); planned `.../src/workbench/mod.rs` | Frame background, project colour wash, titlebar + islands + statusbar; welcome replaces the frame without a project | `ProjectInfo`, contributions, layout state | Not captured with the native frame | Workbench tests only cover data paths | **Porting.** No titlebar/stripes/islands in the current render; `app.rs` is 21 038 lines and must be split by feature. |
| `src/workbench/TitleBar.tsx`, `TitleBar.module.css`, `ContributedToolbar.tsx`, `mainToolbar.ts` | planned `.../workbench/title_bar.rs`; `TitleItemRegistry` in `rustidea-design/src/workbench/registry.rs` | 40 px bar, `padding 0 8px 0 10px`; macOS traffic-light inset `max(82px, 82px/zoom)`; project widget (avatar, name, chevron), VCS branch, run configuration, Run, Debug, search, gear; drag region; compact 30 px header | Project, VCS, run/config, actions | None yet | Registry unit tests | **Gap.** Current workbench has no titlebar widgets or macOS traffic-light-aware padding. |
| `src/workbench/EditorArea.tsx`, `EditorArea.module.css` | `app.rs` editor/split render; planned `.../workbench/editor_area.rs` | Editor island fills the centre track; tabs live above it; empty-editor hints use the OpenIDEA key hints | `Editor` entities, document store | None | Existing Zed integration tests | **Porting.** Editor engine is Zed; the surrounding island, tab strip, breadcrumb and split chrome are not ported. |
| `src/workbench/StatusBar.tsx`, `StatusBar.module.css` | `app.rs` bottom status row; planned `.../workbench/status_bar.rs`; `StatusItemRegistry` | Height `--h-statusbar + 4px` = 34 px; 10/12 px padding; left/right widget groups; breadcrumbs and background tasks shrink first | Status item contributions | None | Registry unit tests | **Gap.** Current bar is 24 px with ad-hoc text. |
| `src/workbench/toolwindows/ToolWindows.tsx`, `ToolWindows.module.css`, `store.ts`, `layouts.ts` | `crates/rustidea-design/src/workbench/layout.rs` (state machine and tests); renderer still in `app.rs` | Left/right stripes; editor track `minmax(200px,1fr)`; bottom track `minmax(0,280px)`; min 200×60 editor; primary + split areas per side; 6 px gaps; 10 px island radius; undock/overlay; hide/maximize/restore; per-root persistence | `ToolWindowRegistry` + project root | `tests/visual-reports/2026-11-29-tool-window-icons/rustidea-tool-window-stripe-1600x900.png` | 14 layout tests covering replacement, split areas, maximize, hide-all, move-to, sanitize, session filtering, distraction-free | **Foundation + porting.** The native renderer now has the measured 40 px left icon stripe, 30 px buttons, 20 px icons, 10 px gaps, a 240 px rounded Project island and its 40 px header. Right/bottom stripes, primary/split grouping, the lower group and the dynamic registry-backed renderer are still missing; the permanent bottom pane remains. |
| `src/workbench/contributions.ts` | `crates/rustidea-design/src/workbench/registry.rs` | Tool window / title item / status item / overlay / editor kind / settings page / action registries; ordered by `order` then title; `stripe: onUse`; `secondary`; `sessionContent` | Feature modules | N/A | Registry and builtin-descriptor tests | **Foundation.** No more `SidebarMode` additions allowed; the native renderer must consume this registry. |
| `src/ui/Tabs.tsx`, `Tabs.module.css` | planned `.../ui/tabs.rs`; tab strip in `app.rs` | 38 px tab bar; 28 px tab (22–28 px); 6 px radius; 8 px horizontal tab padding; 6 px gap; selected pill `bg-tab-selected` with 1 px inset border; 20 px close slot; 6 px dirty dot; overflow scroll; drag reorder; pinned tabs; context menu | Document store, editor kinds | None | None yet | **Gap.** Current tab strip is custom and not measured against OpenIDEA. |
| `src/ui/Tree.tsx`, `Tree.module.css`, `filePresentation.ts`, `folderPresentation.ts`, `iconNode.ts` | `app.rs` `render_project`; `project.rs`; planned `.../ui/tree.rs`, `.../ui/file_presentation.rs` | 24 px rows; 5 px selection radius; `--tree-inset 6px`; 16 px chevron; 2 px icon gap; file tint bands; joined adjacent selection; virtualised rows; keyboard navigation; multi-select; drag/drop; context menu; expansion/scroll restore | `ide_vfs`, `ide_index`, VCS, diagnostics | None | Project tests | **Porting.** Loading/empty/error states exist but the tree is not the OpenIDEA tree; file presentation and the root row are still missing. |
| `src/ui/Button.tsx`, `Button.module.css` | planned `.../ui/button.rs` | 28 px high, min 72 px, 16 px padding, 4 px radius; small 24 px; primary/secondary/ghost/icon variants; 2 px focus ring | Actions | None | None yet | **Gap.** Current workbench builds ad-hoc `div()` buttons. |
| `src/ui/Input.tsx`, `Input.module.css` | planned `.../ui/input.rs`; `text_input.rs` currently | 28 px field; 8 px padding; 4 px radius; inset border; focus ring; search field with leading icon | Text input entities | None | Existing text input tests | **Porting.** Behaviour exists; OpenIDEA visual frame and focus ring are not applied. |
| `src/ui/Menu.tsx`, `Menu.module.css`, `menuAim.ts` | planned `.../ui/menu.rs` | 8 px popup radius; 28 px menu rows; section separators; submenu aim; keyboard mnemonic/navigation; checked/disabled states | Action registry, menus | None | None yet | **Gap.** Menus are not ported. |
| `src/ui/Dialog.tsx`, `Dialog.module.css` | planned `.../ui/dialog.rs` | 10 px dialog radius; native window shadow; title bar; footer buttons; focus trap; Escape/Enter semantics | Overlays | None | None yet | **Gap.** Save As/Rename use bare input overlays. |
| `src/ui/Popup.tsx`, `Popup.module.css`, `popupState.ts` | planned `.../ui/popup.rs` | 8/10 px popup radii; anchor placement; shadows; outside-click/focus dismissal; one popup owns the keyboard | Overlay registry | None | None yet | **Gap.** |
| `src/ui/Tooltip.tsx`, `Tooltip.module.css` | planned `.../ui/tooltip.rs` | 6 px radius; 4×12 px shadow; delay; optional shortcut label; keyboard focus shows it | Action registry | None | None yet | **Gap.** |
| `src/ui/icons.tsx`, `icons.module.css`, `expui/**`, `openidea/**`, `brands/**` | `.../src/ui/icons.rs`, `.../src/assets.rs`, `.../src/icons_generated.rs`, `tools/openidea-icons/import.py`; `custom AssetSource` | 16 px normal / 20 px stripe icons; monochrome uses `currentColor`; light/dark variants; JetBrains expui (Apache-2.0/MIT) and OpenIDEA icons | Icon name in contribution | `tests/visual-reports/2026-11-29-tool-window-icons/rustidea-tool-window-stripe-1600x900.png` | Asset-source load/fall-through tests and a sidebar mode/icon coverage test | **Porting.** All 27 current tool-window buttons use the original pinned SVGs at 20 px; no text abbreviations remain in the stripe. File-type, folder, Java, Maven, VCS, Run/Debug and status-bar icon presentation is not ported yet. |
| `src/ui/filePresentation.ts` | planned `.../ui/file_presentation.rs` | Extension/name classification and colour/icon; Java class/interface/enum/test; package; Maven/Gradle; resources; VCS overlay; error overlay; decoration priority | Project tree entry + VCS + diagnostics | None | None yet | **Gap.** Current tree uses simple text/angle brackets and no file-type icons. |
| `src/workbench/Welcome.tsx`, `Welcome.module.css` | `app.rs` empty state; planned `.../workbench/welcome.rs` | Welcome window with project mark, recent projects, Open/New actions | Recent store | None | None | **Gap.** |
| `src/workbench/WindowGroupTabs.tsx`, `WindowControls.tsx`, `WindowResizeHandles.tsx` | not implemented | macOS window group tabs, traffic-light aware controls, resize handles | Platform | None | None | **Gap.** |
| `src/platform/keymap.ts`, IntelliJ/VS Code keymaps | Zed keymap bridge in `main.rs`, 603 default bindings; product action map not migrated | Multi-segment shortcuts, Double Shift, context conditions, collision check, IntelliJ and VS Code presets | Keymap registry/action registry | N/A | Zed keymap load test | **Porting.** Zed defaults are not a substitute for OpenIDEA's action IDs. |
| OpenIDEA editor scheme (`--syn-*`, `--bg-editor*`, `--gutter*`) | `crates/rustidea-design/src/editor_theme.rs` | Editor background, current line, selection, caret, gutter, active line number, indent guides, fold markers, whitespace, inlay hints, search match, diagnostics, VCS gutter, font/line height | Semantic tokens | None | Editor theme mapping tests | **Foundation.** The workbench still initialises Zed's bundled theme (`theme_settings::init(...)`); the adapter must install this scheme. |

## Design-token migration

`tools/openidea-tokens/generate.py` is the build-time converter. It:

- reads the pinned `third_party/openidea/tokens.css` (not a browser runtime);
- applies the `:root`, `[data-theme="light"]`, `[data-theme="dark-hc"]` and
  `[data-compact]` cascades;
- resolves `var()` and `color-mix(in srgb, ...)`;
- emits six complete sorted tables (dark/light/high-contrast × regular/compact)
  plus a source SHA-256;
- is checked in CI with `--check`.

The token tables contain **428** resolved tokens. The key metric assertions are
in `tokens.rs`; compact values are read from the compact table rather than
recomputed or hardcoded by the renderer. `Metrics` is derived from the token
set, including `stripe_width` and `stripe_button_gap`.

### Tokens still context-dependent

These are intentionally kept as raw expressions because they depend on runtime
state, not on the theme: project colour (`--project-color-*`),
`--background-image-*`, platform fonts, and gradient/shadow composition. The
renderer must resolve them from the same inputs OpenIDEA uses, not invent
defaults.

## Tool window mapping (OpenIDEA registration -> RustIdea descriptor)

The builtin registry in `registry.rs` uses the real OpenIDEA ids/icons/anchors:

| Area | Windows |
|---|---|
| Left primary | `project`, `structure`, `bookmarks`, `commit` |
| Left on use | `compare` |
| Right primary | `maven`, `database`, `agents`, `coverage`, `hierarchy` |
| Bottom primary | `run`, `debug`, `problems`, `git`, `terminal`, `todo`, `services` |
| Bottom on use | `find`, `build`, `inspection`, `duplicates`, `usages`, `profiler`, `logcat` |

This is not the final list: every feature module must register its own
descriptor. The rule is that a new window adds a descriptor and a feature
entity, not a new arm in a render `match`.

## Visual evidence

Reference screenshots live under `tests/visual-baselines/openidea/`; native
screenshots use the same scenario id under `tests/visual-baselines/rustidea/`.
`tests/visual/run-visual-regression.sh` writes `openidea.png`, `rustidea.png`,
`diff.png` and `metrics.json` per scenario and reports missing real captures as
`SKIP`, never as a pass.

Current evidence (all reference frames 1600×900 at the same window origin,
except Settings at 980×720):

| Scenario | OpenIDEA real capture | RustIdea real capture | Result |
|---|---|---|---|
| `01-welcome` | `openidea/01-welcome.png` | none | **Not run.** |
| `02-project-main` | `openidea/02-project-main.png` | `rustidea/00-before-zed-workbench.png` (1281×853, old dark empty shell) | **Fail / not comparable**: wrong size, wrong app state, no titlebar/islands. This is the "before" evidence. |
| `03-project-tree` … `18-context-menu` | `openidea/<id>.png` | none | **Not run.** |
| `19-save-conflict` | pending: the conflict toast needs an unlocked display | none | **Not run.** No placeholder is shipped. |
| `20-dark-theme`, `21-light-theme` | `openidea/<id>.png` | none | **Not run.** |

`python3 tests/visual/validate-manifest.py` enforces the contract: contiguous
ids, real PNGs matching the declared geometry, no duplicated images, no image
behind a pending status, and matching OpenIDEA commits in the manifest and the
environment record.

### Renderer health vs capture artefacts

Window captures taken while the screen is locked return a stale or partial GPU
surface: layout shapes survive, glyphs and icons do not. That state looks like a
broken renderer and was previously read as one.

`experiments/zed-poc/crates/workbench/tests/headless_render.rs` removes the
ambiguity. It renders a red box and black text through the same GPUI shaping and
Metal raster path, without a visible window, and asserts that the box paints
(>5000 red pixels), that the label paints (>50 dark pixels), and that an empty
label paints none. Verified at Zed `2664a0aa` on macOS 27.2: `red=8165
dark_in_box=472`, negative control `dark_in_box=0`. So glyph painting works on
this machine, and "no text in the screenshot" now means "the capture is stale",
not "the renderer is broken".

`capture-window.sh` refuses to run while `session-locked.swift` reports a locked
session, and the headless test runs in the same self-hosted CI job, so a locked
machine fails loudly instead of producing misleading evidence.

The installed OpenIDEA 0.1.54 is real and signed, but it does not embed its
source SHA. The definitive reference must be rebuilt from `fe3e647` or a build
with recorded provenance before release. The pinned source is vendored for
tokens only; it is not a runtime dependency.

## Pixel rules to enforce in the next renderer

- Container positions within 2 logical px.
- Control sizes within 2 logical px.
- Design tokens identical (the generated table is the source).
- Tool window area and stripe side identical.
- Same icons, labels and menu hierarchy.
- SSIM ≥ 0.98 with only documented masks for system font antialiasing and
  native traffic lights. Large masks or a uniform background are not accepted.

## Verified implementation at this checkpoint

Upstream sources: OpenIDEA `cc5d9d95` (fonts in
`node_modules/@fontsource/*`, icons in `src/ui/expui/**`, Code Vision in
`src/editor/lsp/codeLens.ts` + `src/editor/lsp/authorLens.ts`, project tree in
`src/features/project-tree/**`, terminal header in
`src/workbench/toolwindows/ToolWindows.module.css`, Vim mode in
`src/editor/core/**`).

- `experiments/zed-poc/crates/workbench/src/app.rs`: native TitleBar, project
  glow, stripes, Project/Maven/Terminal islands, tabs, status bar, project tree,
  Code Vision block, Vim status, tab VCS colours, excluded-folder presentation.
- `crates/rustidea-design/src/{semantic,tokens,workbench/*}.rs`: Registry and
  LayoutState remain the only workbench state; the 04 scenario uses left 440,
  right 222, bottom 252.
- `tools/openidea-fonts` and `crates/workbench/assets/fonts/openidea`: Inter and
  JetBrains Mono instances from OpenIDEA's pinned packages.
- `tools/openidea-icons/import.py`, `assets/openidea`, `icons_generated.rs`:
  69 source icons, multi-colour PNG paths for GPUI alpha masks, Code Vision
  author glyph.
- `third_party/zed/crates/vim/src/vim.rs`: public `editor_mode` seam so the
  status bar reports the real Zed Vim mode (`NORMAL`), not a literal.

Tests: `cargo test -p rustidea-zed-workbench` = 76 passed, 1 ignored headless
capture; `cargo test -p rustidea-design` = 28 passed. Headless
`04-java-editor` at 1600×900 = SSIM 0.857 (not a gate pass). Remaining visual
gaps: editor rows after the Code Vision row are 6 logical px low because GPUI
quantises custom block heights to whole 22 px editor rows; the reference project
tree was captured from a stale expansion state (`logs`, `.thinkrail/context`);
real window captures and traffic lights are blocked while the display is
locked.

## Immediate next changes (in order)

1. Recapture every reference at `cc5d9d95` and every RustIdea scenario at the
   same state/geometry; `validate-manifest.py` must pass before CI can.
2. Replace the `SidebarMode` content adapter with contribution-id renderers;
   keep `Contributions` + `LayoutState` as the only source of visibility.
3. Solve the pixel-height Code Vision row in the Zed display map (or upstream a
   supported sub-row height) to remove the 6 px editor drift.
4. Complete Action Registry dispatch, menus, keymaps and Double Shift Search
   Everywhere; the current command palette is only a 52-command subset.
5. Port Welcome, full Run/Debug/Build bottom content and remaining tool-window
   panels with real backend state, then execute real interaction tests.

