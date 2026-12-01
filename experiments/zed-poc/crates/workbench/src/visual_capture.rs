//! Opt-in headless capture for layout/colour review while the display is locked.
//! It is not visual-regression evidence: window presentation and native traffic
//! lights only exist in a real capture.

use std::path::PathBuf;
use std::sync::Arc;

use crate::app::{InitialState, Workbench};
use crate::host::NativeHost;
use crate::welcome::Welcome;
use ::theme::{ActiveTheme, GlobalTheme, LoadThemes, ThemeRegistry};
use gpui::{App, AppContext as _, HeadlessAppContext, px, size};
use settings::{Settings as _, SettingsStore};

fn initialize(cx: &mut App) -> Arc<language::LanguageRegistry> {
    ::assets::Assets.load_fonts(cx).expect("load Zed assets");
    crate::assets::load_openidea_fonts(cx).expect("load OpenIDEA fonts");
    eprintln!(
        "OPENIDEA_FONTS {:?}",
        cx.text_system()
            .all_font_names()
            .into_iter()
            .filter(|name| name.contains("Inter") || name.contains("JetBrains"))
            .collect::<Vec<_>>()
    );
    let mut defaults: settings::SettingsContent =
        serde_json_lenient::from_str(&settings::default_settings())
            .expect("parse Zed default settings");
    defaults.theme.theme = Some(settings::ThemeSelection::Static(settings::ThemeName(
        "One Light".into(),
    )));
    defaults.theme.buffer_font_size = Some(settings::FontSize(13.0));
    defaults.theme.buffer_line_height = Some(settings::BufferLineHeight::Custom(22.0 / 13.0));
    defaults.theme.ui_font_family = Some(settings::FontFamilyName("Inter Variable".into()));
    defaults.theme.buffer_font_family = Some(settings::FontFamilyName("JetBrains Mono".into()));
    defaults.theme.ui_font_size = Some(settings::FontSize(13.0));
    defaults.editor.scrollbar.get_or_insert_default().show = Some(settings::ShowScrollbar::Always);
    defaults.vim_mode = Some(false);
    let vim = defaults.vim.get_or_insert_default();
    vim.cursor_shape = Some(settings::CursorShapeSettings {
        normal: Some(settings::CursorShape::Bar),
        replace: Some(settings::CursorShape::Underline),
        visual: Some(settings::CursorShape::Block),
        insert: Some(settings::VimInsertModeCursorShape::Bar),
    });
    let defaults = serde_json::to_string(&defaults).expect("serialize Zed defaults");
    let settings_store = SettingsStore::new(cx, &defaults);
    cx.set_global(settings_store);
    theme_settings::init(LoadThemes::All(Box::new(::assets::Assets)), cx);
    if let Ok(light) = ThemeRegistry::global(cx).get("One Light") {
        let mut theme = (*light).clone();
        theme.id = "openidea-light".into();
        theme.name = "OpenIDEA Light".into();
        crate::openidea_theme::apply(&mut theme, crate::theme::ThemeMode::Light);
        let theme = Arc::new(theme);
        ThemeRegistry::global(cx).insert_themes([(*theme).clone()]);
        GlobalTheme::update_theme(cx, theme);
    }
    release_channel::init(semver::Version::new(0, 0, 0), cx);
    editor::init(cx);
    vim::init(cx);
    let language_registry = Arc::new(language::LanguageRegistry::new(
        cx.background_executor().clone(),
    ));
    language_registry.set_theme(cx.theme().clone());
    languages::init(
        language_registry.clone(),
        fs::RealFs::new(None, cx.background_executor().clone()),
        node_runtime::NodeRuntime::unavailable(),
        cx,
    );
    crate::java::register(&language_registry).expect("register Java");
    eprintln!(
        "THEME_STATE id={} editor_background={:?}",
        cx.theme().id,
        cx.theme().colors().editor_background,
    );
    eprintln!(
        "THEME_FONTS ui={:?} buffer={:?}",
        theme_settings::ThemeSettings::get_global(cx).ui_font.family,
        theme_settings::ThemeSettings::get_global(cx)
            .buffer_font
            .family
    );
    language_registry
}

fn capture_workbench() {
    let root = std::env::var_os("RUSTIDEA_CAPTURE_PROJECT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/Users/guofeng/Code/cscec3b/tg-tenant-fork"));
    let file = std::env::var_os("RUSTIDEA_CAPTURE_FILE")
        .map(PathBuf::from)
        .filter(|path| path.exists())
        .unwrap_or_else(|| {
            root.join(
                "tg-tenant-server/src/main/java/com/cscec3b/iti/tg/tenant/module/permrelation/role/controller/RoleDirController.java",
            )
        });
    let output = std::env::var_os("RUSTIDEA_CAPTURE_OUTPUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp/rustidea-headless.png"));
    unsafe {
        std::env::set_var("RUSTIDEA_ZED_VISUAL_STATE", "04-java-editor");
        std::env::set_var("RUSTIDEA_CAPTURE_INACTIVE_WINDOW", "1");
    }

    let host = NativeHost::start().expect("start OpenIDEA backend");
    let (project, listing, documents) = host.runtime().block_on(async {
        let project = host
            .open_project(&root)
            .await
            .expect("open capture project");
        let listing = host.read_dir(&root).await.expect("read capture tree");
        let files = std::env::var("RUSTIDEA_CAPTURE_FILES")
            .ok()
            .map(|paths| paths.split(':').map(PathBuf::from).collect::<Vec<_>>())
            .unwrap_or_else(|| {
                vec![
                    root.join("tg-tenant-server/src/test/java/com/cscec3b/iti/tg/tenant/module/permrelation/role/controller/RoleDirControllerTest.java"),
                    root.join("tg-tenant-server/src/test/java/com/cscec3b/iti/tg/tenant/module/cmp/controller/CmpQuotaLevelControllerTest.java"),
                    root.join("tg-tenant-server/src/main/resources/bootstrap.yml"),
                    file.clone(),
                ]
            });
        let mut documents = Vec::new();
        for path in files {
            documents.push(host.open_document(&path).await.expect("open capture document"));
        }
        (project, listing, documents)
    });

    let text_system = Arc::new(gpui_apple::AppleTextSystem::new());
    let mut cx = HeadlessAppContext::with_platform(
        text_system,
        Arc::new(crate::assets::WorkbenchAssets),
        gpui_platform::current_headless_renderer,
    );
    let language_registry = cx.update(|cx: &mut App| {
        ::assets::Assets.load_fonts(cx).expect("load Zed assets");
        crate::assets::load_openidea_fonts(cx).expect("load OpenIDEA fonts");
        eprintln!(
            "OPENIDEA_FONTS {:?}",
            cx.text_system()
                .all_font_names()
                .into_iter()
                .filter(|name| name.contains("Inter") || name.contains("JetBrains"))
                .collect::<Vec<_>>()
        );
        let mut defaults: settings::SettingsContent =
            serde_json_lenient::from_str(&settings::default_settings())
                .expect("parse Zed default settings");
        defaults.theme.theme = Some(settings::ThemeSelection::Static(settings::ThemeName(
            "One Light".into(),
        )));
        defaults.theme.buffer_font_size = Some(settings::FontSize(13.0));
        defaults.theme.buffer_line_height = Some(settings::BufferLineHeight::Custom(22.0 / 13.0));
        defaults.theme.ui_font_family = Some(settings::FontFamilyName("Inter Variable".into()));
        defaults.theme.buffer_font_family = Some(settings::FontFamilyName("JetBrains Mono".into()));
        defaults.theme.ui_font_size = Some(settings::FontSize(13.0));
        defaults.editor.scrollbar.get_or_insert_default().show =
            Some(settings::ShowScrollbar::Always);
        defaults.vim_mode = Some(false);
        let vim = defaults.vim.get_or_insert_default();
        vim.cursor_shape = Some(settings::CursorShapeSettings {
            normal: Some(settings::CursorShape::Bar),
            replace: Some(settings::CursorShape::Underline),
            visual: Some(settings::CursorShape::Block),
            insert: Some(settings::VimInsertModeCursorShape::Bar),
        });
        let defaults = serde_json::to_string(&defaults).expect("serialize Zed defaults");
        let settings_store = SettingsStore::new(cx, &defaults);
        cx.set_global(settings_store);
        theme_settings::init(LoadThemes::All(Box::new(::assets::Assets)), cx);
        if let Ok(light) = ThemeRegistry::global(cx).get("One Light") {
            let mut theme = (*light).clone();
            theme.id = "openidea-light".into();
            theme.name = "OpenIDEA Light".into();
            crate::openidea_theme::apply(&mut theme, crate::theme::ThemeMode::Light);
            let theme = Arc::new(theme);
            ThemeRegistry::global(cx).insert_themes([(*theme).clone()]);
            GlobalTheme::update_theme(cx, theme);
        }
        release_channel::init(semver::Version::new(0, 0, 0), cx);
        editor::init(cx);
        vim::init(cx);
        let language_registry = Arc::new(language::LanguageRegistry::new(
            cx.background_executor().clone(),
        ));
        language_registry.set_theme(cx.theme().clone());
        languages::init(
            language_registry.clone(),
            fs::RealFs::new(None, cx.background_executor().clone()),
            node_runtime::NodeRuntime::unavailable(),
            cx,
        );
        crate::java::register(&language_registry).expect("register Java");
        eprintln!(
            "THEME_STATE id={} editor_background={:?}",
            cx.theme().id,
            cx.theme().colors().editor_background,
        );
        eprintln!(
            "RUSTIDEA_EDITOR_SCROLLBAR show={:?} h={} v={}",
            editor::EditorSettings::get_global(cx).scrollbar.show,
            editor::EditorSettings::get_global(cx)
                .scrollbar
                .axes
                .horizontal,
            editor::EditorSettings::get_global(cx)
                .scrollbar
                .axes
                .vertical,
        );
        eprintln!(
            "THEME_FONTS ui={:?}/{:?} buffer={:?}/{:?}",
            theme_settings::ThemeSettings::get_global(cx).ui_font.family,
            theme_settings::ThemeSettings::get_global(cx).ui_font_size(cx),
            theme_settings::ThemeSettings::get_global(cx)
                .buffer_font
                .family,
            theme_settings::ThemeSettings::get_global(cx).buffer_font_size(cx)
        );
        language_registry
    });

    let host_for_window = host.clone();
    let window = cx
        .open_window(size(px(1600.), px(900.)), move |window, cx| {
            cx.new(|cx| {
                Workbench::new(
                    host_for_window,
                    language_registry,
                    root,
                    InitialState {
                        project,
                        root_listing: listing,
                        documents,
                    },
                    window,
                    cx,
                )
            })
        })
        .expect("open headless workbench");
    cx.update(|cx| {
        window
            .update(cx, |app, window, _| {
                app.set_window_handle(window.window_handle().downcast().unwrap());
                window.activate_window();
            })
            .expect("attach workbench window");
    });
    if let Ok(query) = std::env::var("RUSTIDEA_CAPTURE_SEARCH_EVERYWHERE") {
        let tab = std::env::var("RUSTIDEA_CAPTURE_SEARCH_EVERYWHERE_TAB").ok();
        window
            .update(&mut cx, |app, window, cx| {
                app.smoke_search_everywhere(query, tab, window, cx);
            })
            .expect("open Search Everywhere");
    }
    if let Ok(query) = std::env::var("RUSTIDEA_CAPTURE_COMMAND_PALETTE") {
        window
            .update(&mut cx, |app, window, cx| {
                app.smoke_command_palette(query, window, cx);
            })
            .expect("open command palette");
    }
    for _ in 0..8 {
        std::thread::sleep(std::time::Duration::from_millis(400));
        cx.run_until_parked();
        cx.update(|cx| {
            window.update(cx, |_, window, _| window.refresh()).ok();
        });
    }
    if std::env::var_os("RUSTIDEA_CAPTURE_RESET_HSCROLL").is_some() {
        window
            .update(&mut cx, |app, window, cx| {
                app.smoke_reset_horizontal_scroll(window, cx);
            })
            .expect("reset editor horizontal scroll");
        cx.run_until_parked();
    }
    let metrics = window
        .update(&mut cx, |app, _, _| app.smoke_tree_scroll_metrics())
        .expect("read tree scroll metrics");
    let viewport = window
        .update(&mut cx, |_, window, _| window.viewport_size())
        .expect("read window viewport");
    eprintln!(
        "RUSTIDEA_TREE_SCROLL max_x={} max_y={} viewport_w={} viewport_h={} window={}x{}",
        metrics.0, metrics.1, metrics.2, metrics.3, viewport.width, viewport.height
    );
    let image = cx
        .capture_screenshot(window.into())
        .expect("capture headless workbench");
    image.save(&output).expect("save headless capture");
    eprintln!("RUSTIDEA_HEADLESS_CAPTURE {}", output.display());
}

fn capture_welcome() {
    let output = std::env::var_os("RUSTIDEA_CAPTURE_WELCOME_OUTPUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp/rustidea-welcome-headless.png"));
    let host = NativeHost::start().expect("start OpenIDEA backend");
    let text_system = Arc::new(gpui_apple::AppleTextSystem::new());
    let mut cx = HeadlessAppContext::with_platform(
        text_system,
        Arc::new(crate::assets::WorkbenchAssets),
        gpui_platform::current_headless_renderer,
    );
    let language_registry = cx.update(initialize);
    let host_for_window = host.clone();
    let window = cx
        .open_window(size(px(1600.), px(900.)), move |window, cx| {
            cx.new(|cx| Welcome::new(host_for_window, language_registry, window, cx))
        })
        .expect("open headless Welcome");
    cx.update(|cx| {
        window
            .update(cx, |welcome, window, _| {
                welcome.set_window_handle(window.window_handle().downcast().unwrap());
                window.activate_window();
            })
            .expect("attach Welcome window");
    });
    for _ in 0..6 {
        std::thread::sleep(std::time::Duration::from_millis(400));
        cx.run_until_parked();
        cx.update(|cx| {
            window.update(cx, |_, window, _| window.refresh()).ok();
        });
    }
    let image = cx
        .capture_screenshot(window.into())
        .expect("capture headless Welcome");
    image.save(&output).expect("save Welcome capture");
    eprintln!("RUSTIDEA_WELCOME_CAPTURE {}", output.display());
}

#[test]
#[ignore]
fn headless_workbench_capture() {
    capture_workbench();
}

#[test]
#[ignore]
fn headless_welcome_capture() {
    capture_welcome();
}
