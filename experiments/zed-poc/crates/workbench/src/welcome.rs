//! OpenIDEA's Welcome window, rendered natively with GPUI.
//!
//! The project list is the backend's real recent-project store
//! (`recent.json`), not sample data. Opening a row asks the same host used by
//! the workbench to open that project, then replaces the window root with the
//! workbench entity.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ::theme::{GlobalTheme, ThemeRegistry};
use gpui::prelude::*;
use gpui::{
    ClickEvent, Context, Entity, MouseButton, Render, SharedString, Subscription, Window,
    WindowHandle, div, img, linear_color_stop, linear_gradient, px,
};
use rustidea_design::Metrics;

use crate::app::{InitialState, Workbench, project_colors, project_initials};
use crate::host::NativeHost;
use crate::text_input::{TextInput, TextInputEvent};
use crate::theme::Theme;

const OPENIDEA_VERSION: &str = "0.1.54";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WelcomePage {
    Projects,
    Customize,
    Plugins,
}

pub struct Welcome {
    host: Arc<NativeHost>,
    language_registry: Arc<language::LanguageRegistry>,
    theme: Theme,
    page: WelcomePage,
    recent: Vec<ide_workspace::RecentProject>,
    query: String,
    selected: usize,
    opening: Option<PathBuf>,
    error: Option<SharedString>,
    search: Entity<TextInput>,
    _search_subscription: Subscription,
    window_handle: Option<WindowHandle<Self>>,
}

impl Welcome {
    pub fn new(
        host: Arc<NativeHost>,
        language_registry: Arc<language::LanguageRegistry>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        window.set_window_title("Welcome to OpenIDEA");
        let theme = crate::app::theme_for_openidea_settings(&host.settings(), window);
        if let Ok(editor_theme) = ThemeRegistry::global(cx).get(match theme.mode {
            crate::theme::ThemeMode::Light => "openidea-light",
            crate::theme::ThemeMode::Dark => "openidea-dark",
        }) {
            GlobalTheme::update_theme(cx, editor_theme);
        }
        let search = cx.new(|cx| {
            TextInput::new(
                "Search projects",
                theme.text,
                theme.faint,
                theme.selection,
                theme.cursor,
                cx,
            )
        });
        let search_subscription = cx.subscribe(&search, |this, _, event, cx| match event {
            TextInputEvent::Change(query) => {
                this.query = query.clone();
                this.selected = 0;
                cx.notify();
            }
            TextInputEvent::MoveSelection(delta) => {
                let last = this.visible_recent().count().saturating_sub(1);
                this.selected = if *delta < 0 {
                    this.selected.saturating_sub(1)
                } else {
                    (this.selected + 1).min(last)
                };
                cx.notify();
            }
            TextInputEvent::Submit(_) => {
                let root = this
                    .visible_recent()
                    .nth(this.selected)
                    .map(|project| project.path.0.clone());
                if let Some(root) = root
                    && let Some(handle) = this.window_handle
                {
                    handle
                        .update(cx, |_, window, cx| this.open_path(root, window, cx))
                        .ok();
                }
            }
            TextInputEvent::Cancel => {}
        });
        let recent = host.recent_projects();
        Self {
            host,
            language_registry,
            theme,
            page: WelcomePage::Projects,
            recent,
            query: String::new(),
            selected: 0,
            opening: None,
            error: None,
            search,
            _search_subscription: search_subscription,
            window_handle: None,
        }
    }

    pub fn set_window_handle(&mut self, handle: WindowHandle<Self>) {
        self.window_handle = Some(handle);
    }

    fn visible_recent(&self) -> impl Iterator<Item = &ide_workspace::RecentProject> {
        let query = self.query.trim().to_ascii_lowercase();
        self.recent.iter().filter(move |project| {
            query.is_empty()
                || project.name.to_ascii_lowercase().contains(&query)
                || project
                    .path
                    .0
                    .to_string_lossy()
                    .to_ascii_lowercase()
                    .contains(&query)
        })
    }

    fn open_path(&mut self, root: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let Some(handle) = self.window_handle else {
            self.error = Some("Welcome window handle is unavailable".into());
            cx.notify();
            return;
        };
        self.opening = Some(root.clone());
        self.error = None;
        let host = self.host.clone();
        let language_registry = self.language_registry.clone();
        cx.spawn_in(window, async move |this, cx| {
            let opened = host.open_project(&root).await;
            let result = match opened {
                Ok(project) => {
                    let listing = host.read_dir(&root).await.unwrap_or_default();
                    Ok((project, listing))
                }
                Err(error) => Err(error.message),
            };
            let update = handle.update(cx, |_, window, cx| {
                match result {
                    Ok((project, root_listing)) => {
                        window.set_window_title(&format!("{} – OpenIDEA", project.name));
                        window.replace_root(cx, |window, cx| {
                            Workbench::new(
                                host,
                                language_registry,
                                root,
                                InitialState {
                                    project,
                                    root_listing,
                                    documents: Vec::new(),
                                },
                                window,
                                cx,
                            )
                        });
                    }
                    Err(error) => {
                        this.update(cx, |welcome, cx| {
                            welcome.opening = None;
                            welcome.error = Some(format!("Cannot open project: {error}").into());
                            cx.notify();
                        })
                        .ok();
                    }
                }
                cx.notify();
            });
            if update.is_err() {
                this.update(cx, |welcome, cx| {
                    welcome.opening = None;
                    welcome.error = Some("Welcome window was closed".into());
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
        cx.notify();
    }

    fn choose_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Open Project".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(mut paths))) = receiver.await else {
                return;
            };
            if let Some(path) = paths.pop() {
                this.update_in(cx, |welcome, window, cx| {
                    welcome.open_path(path, window, cx);
                })
                .ok();
            }
        })
        .detach();
    }

    fn open_file_path(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let Some(root) = path.parent().map(Path::to_path_buf) else {
            self.error =
                Some(format!("Cannot determine the project root for {}", path.display()).into());
            cx.notify();
            return;
        };
        let Some(handle) = self.window_handle else {
            self.error = Some("Welcome window handle is unavailable".into());
            cx.notify();
            return;
        };
        self.opening = Some(path.clone());
        self.error = None;
        let host = self.host.clone();
        let language_registry = self.language_registry.clone();
        cx.spawn_in(window, async move |this, cx| {
            let result = match host.open_project(&root).await {
                Ok(project) => match host.read_dir(&root).await {
                    Ok(root_listing) => match host.open_document(&path).await {
                        Ok(document) => Ok((project, root_listing, vec![document])),
                        Err(error) => Err(error.message),
                    },
                    Err(error) => Err(error.message),
                },
                Err(error) => Err(error.message),
            };
            let update = handle.update(cx, |_, window, cx| match result {
                Ok((project, root_listing, documents)) => {
                    window.set_window_title(&format!("{} – OpenIDEA", project.name));
                    window.replace_root(cx, |window, cx| {
                        Workbench::new(
                            host.clone(),
                            language_registry.clone(),
                            root.clone(),
                            InitialState {
                                project,
                                root_listing,
                                documents,
                            },
                            window,
                            cx,
                        )
                    });
                }
                Err(error) => {
                    this.update(cx, |welcome, cx| {
                        welcome.opening = None;
                        welcome.error = Some(format!("Cannot open file: {error}").into());
                        cx.notify();
                    })
                    .ok();
                }
            });
            if update.is_err() {
                this.update(cx, |welcome, cx| {
                    welcome.opening = None;
                    welcome.error = Some("Welcome window was closed".into());
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
        cx.notify();
    }

    fn choose_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Open File".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(mut paths))) = receiver.await else {
                return;
            };
            if let Some(path) = paths.pop() {
                this.update_in(cx, |welcome, window, cx| {
                    welcome.open_file_path(path, window, cx);
                })
                .ok();
            }
        })
        .detach();
    }

    fn handle_openidea_action(
        &mut self,
        action: &crate::OpenIdeMenuAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action.id.as_str() {
            "app.quit" => cx.quit(),
            "file.openProject" => self.choose_project(window, cx),
            "file.openFile" => self.choose_file(window, cx),
            "file.openRecentProject" => {
                if let Some(path) = action.arg.clone().filter(|path| !path.is_empty()) {
                    self.open_path(PathBuf::from(path), window, cx);
                } else {
                    self.error = Some("Open Recent menu item has no project path".into());
                    cx.notify();
                }
            }
            "welcome.recentProjects" => {
                self.page = WelcomePage::Projects;
                cx.notify();
            }
            "navigate.searchEverywhere" | "navigate.findAction" => {
                self.page = WelcomePage::Projects;
                let focus = self.search.read(cx).focus_handle(cx);
                window.focus(&focus, cx);
                cx.notify();
            }
            "view.toggleTheme" => self.toggle_theme(cx),
            "file.newProject" => {
                self.error = Some("New Project wizard is not migrated yet".into());
                cx.notify();
            }
            "file.settings" | "settings.open" => {
                self.error = Some(
                    "Settings is a workbench window and is not available on Welcome yet".into(),
                );
                cx.notify();
            }
            id => {
                self.error = Some(format!("{id} has no native Welcome handler yet").into());
                cx.notify();
            }
        }
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        let mode = self.theme.mode.toggled();
        self.theme = Theme::for_mode(mode);
        let zed_theme = match mode {
            crate::theme::ThemeMode::Light => "openidea-light",
            crate::theme::ThemeMode::Dark => "openidea-dark",
        };
        if let Ok(editor_theme) = ThemeRegistry::global(cx).get(zed_theme) {
            GlobalTheme::update_theme(cx, editor_theme);
        }
        let theme = self.theme;
        self.search.update(cx, |input, cx| {
            input.set_colors(theme.text, theme.faint, theme.selection, theme.cursor, cx);
        });
        let host = self.host.clone();
        let value = serde_json::Value::String(match mode {
            crate::theme::ThemeMode::Light => "light".into(),
            crate::theme::ThemeMode::Dark => "dark".into(),
        });
        cx.spawn(async move |this, cx| {
            let result = host.set_setting("appearance.theme".into(), value).await;
            this.update(cx, |welcome, cx| {
                if let Err(error) = result {
                    welcome.error = Some(format!("Theme update failed: {}", error.message).into());
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn project_row(
        &self,
        project: &ide_workspace::RecentProject,
        index: usize,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let theme = self.theme();
        let metrics = Metrics::default();
        let selected = index == self.selected;
        let opening = self.opening.as_deref() == Some(project.path.0.as_path());
        let (start, end) = project_colors(&project.name);
        let path = display_path(project.path.0.as_path());
        let name = project.name.clone();
        let branch = project.branch.clone();
        let project_path = project.path.0.clone();
        div()
            .id(("welcome-project", index))
            .w_full()
            .min_h(px(64.))
            .py(px(metrics.space_2))
            .pr(px(metrics.space_2))
            .pl(px(metrics.space_3))
            .flex()
            .items_start()
            .gap(px(metrics.space_3))
            .rounded(px(metrics.radius_popup))
            .bg(if selected {
                mix_srgb(theme.tree_selected, theme.panel, 0.70)
            } else {
                theme.panel
            })
            .hover(|style| style.bg(theme.tree_hover))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| {
                    this.selected = index;
                    cx.notify();
                }),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if event.click_count() >= 2 {
                    this.open_path(project_path.clone(), window, cx);
                }
            }))
            .child(
                div()
                    .mt(px(metrics.space_0_5))
                    .size(px(32.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(metrics.radius_control))
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(start, 0.),
                        linear_color_stop(end, 1.),
                    ))
                    .text_size(px(metrics.font_ui_size))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(gpui::white())
                    .child(project_initials(&name)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(metrics.space_0_5))
                    .line_height(px(18.))
                    .child(
                        div()
                            .truncate()
                            .text_size(px(metrics.font_ui_size))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(theme.text)
                            .child(name),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(metrics.font_small_size))
                            .text_color(theme.muted)
                            .child(path),
                    )
                    .when_some(branch, |column, branch| {
                        column.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(metrics.space_1_5))
                                .text_size(px(metrics.font_small_size))
                                .text_color(theme.muted)
                                .child(crate::ui::icons::icon("branch", 14., theme.muted))
                                .child(div().truncate().child(branch)),
                        )
                    }),
            )
            .when(opening, |row| {
                row.child(
                    div()
                        .flex_none()
                        .size(px(16.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(crate::ui::icons::icon("refresh", 14., theme.muted)),
                )
            })
            .when(!opening && selected, |row| {
                row.child(
                    div()
                        .flex_none()
                        .size(px(24.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(crate::ui::icons::icon("more_horizontal", 16., theme.muted)),
                )
            })
            .when(!opening && !selected, |row| {
                row.child(div().flex_none().w(px(24.)).h(px(24.)))
            })
            .into_any_element()
    }

    fn theme(&self) -> Theme {
        self.theme
    }

    fn header_button(
        &self,
        label: &'static str,
        icon: &'static str,
        width: f32,
        cx: &mut Context<Self>,
        action: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> gpui::AnyElement {
        let theme = self.theme();
        let metrics = Metrics::default();
        div()
            .id(label)
            .h(px(metrics.control))
            .w(px(width))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(metrics.space_1_5))
            .rounded(px(metrics.radius_control))
            .border_1()
            .border_color(theme.border)
            .bg(theme.panel)
            .text_size(px(metrics.font_ui_size))
            .text_color(theme.text)
            .cursor_pointer()
            .hover(|style| style.bg(theme.tree_hover))
            .on_click(cx.listener(move |this, _, window, cx| {
                action(this, window, cx);
            }))
            .child(crate::ui::icons::icon(icon, 16., theme.muted))
            .child(div().truncate().child(label))
            .into_any_element()
    }
}

impl Render for Welcome {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        let theme = self.theme();
        let metrics = Metrics::default();
        let recent = self.visible_recent().cloned().collect::<Vec<_>>();
        let (project_start, _) = recent
            .first()
            .map(|project| project_colors(&project.name))
            .unwrap_or((theme.accent, theme.accent));
        let rows = recent
            .iter()
            .enumerate()
            .map(|(index, project)| self.project_row(project, index, cx))
            .collect::<Vec<_>>();
        let error = self.error.clone();
        let new_project = self.header_button("New Project", "plus", 117., cx, |this, _, cx| {
            this.error = Some("New Project wizard is not migrated yet".into());
            cx.notify();
        });
        let open = self.header_button("Open", "folder_open", 70., cx, |this, window, cx| {
            this.choose_project(window, cx);
        });
        let clone = self.header_button("Clone Repository", "branch", 149., cx, |this, _, cx| {
            this.error = Some("Clone Repository dialog is not migrated yet".into());
            cx.notify();
        });
        let remote = self.header_button("Remote Development", "remote", 171., cx, |this, _, cx| {
            this.error = Some("Remote Development is not migrated yet".into());
            cx.notify();
        });
        let page = self.page;
        let nav = |id: &'static str, label: &'static str, target: WelcomePage| {
            div()
                .id(id)
                .h(px(34.))
                .w_full()
                .flex()
                .items_center()
                .px(px(metrics.space_3))
                .bg(if page == target {
                    theme.tree_selected
                } else {
                    gpui::transparent_black()
                })
                .text_size(px(metrics.font_ui_size))
                .text_color(theme.text)
                .cursor_pointer()
                .hover(|style| style.bg(theme.tree_hover))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.page = target;
                    cx.notify();
                }))
                .child(label)
        };
        let empty = recent.is_empty();
        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(theme.window)
            .text_color(theme.text)
            .font_family(metrics.ui_font_family())
            .on_action(
                cx.listener(|this, action: &crate::OpenIdeMenuAction, window, cx| {
                    this.handle_openidea_action(action, window, cx);
                }),
            )
            .child(
                div()
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .w(px(600.))
                    .h(px(300.))
                    .child(gpui::canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            const CELL: f32 = 10.;
                            const CENTER_X: f32 = 100.;
                            for row in 0..30 {
                                for column in 0..60 {
                                    let x = column as f32 * CELL;
                                    let y = row as f32 * CELL;
                                    let normalized = ((x + CELL / 2. - CENTER_X) / 600.).powi(2)
                                        + ((y + CELL / 2.) / 300.).powi(2);
                                    if normalized >= 1. {
                                        continue;
                                    }
                                    let distance = normalized.sqrt();
                                    let alpha = 0.22 * (1. - distance).powf(1.15);
                                    window.paint_quad(gpui::fill(
                                        gpui::Bounds::new(
                                            gpui::point(
                                                bounds.origin.x + px(x),
                                                bounds.origin.y + px(y),
                                            ),
                                            gpui::size(px(CELL), px(CELL)),
                                        ),
                                        project_start.opacity(alpha),
                                    ));
                                }
                            }
                        },
                    )),
            )
            .child(
                div()
                    .h(px(metrics.titlebar))
                    .w_full()
                    .flex_none()
                    .flex()
                    .items_center()
                    .pl(px(82.))
                    .pr(px(4.))
                    .on_mouse_down(MouseButton::Left, |_, window, _| {
                        window.start_window_move();
                    })
                    .child(
                        div()
                            .text_size(px(metrics.font_ui_size))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child("Welcome to OpenIDEA"),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .flex()
                    .child(
                        div()
                            .w(px(240.))
                            .h_full()
                            .flex_none()
                            .flex()
                            .flex_col()
                            .pt(px(28.))
                            .pb(px(14.))
                            .bg(theme.panel_alt)
                            .border_r_1()
                            .border_color(theme.border)
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(metrics.space_1_5))
                                    .px(px(26.))
                                    .pb(px(8.))
                                    .child(img("openidea/openidea-logo.png").size(px(40.)))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .justify_center()
                                            .line_height(px(18.))
                                            .child(div().child("OpenIDEA"))
                                            .child(
                                                div()
                                                    .text_size(px(metrics.font_small_size))
                                                    .text_color(theme.muted)
                                                    .child(OPENIDEA_VERSION),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .mb(px(20.))
                                    .px(px(26.))
                                    .text_size(px(metrics.font_tiny_size))
                                    .line_height(px(15.))
                                    .text_color(theme.muted)
                                    .child("An open-source IDE inspired by IntelliJ IDEA"),
                            )
                            .child(nav("projects", "Projects", WelcomePage::Projects))
                            .child(nav("customize", "Customize", WelcomePage::Customize))
                            .child(nav("plugins", "Plugins", WelcomePage::Plugins))
                            .child(div().flex_1())
                            .child(
                                div()
                                    .pl(px(16.))
                                    .size(px(24.))
                                    .child(crate::ui::icons::icon("settings", 18., theme.muted)),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .h_full()
                            .flex()
                            .flex_col()
                            .bg(theme.panel)
                            .when(self.page == WelcomePage::Projects, |page| {
                                page.child(
                                    div()
                                        .h(px(52.))
                                        .flex_none()
                                        .mx(px(metrics.space_3))
                                        .px(px(metrics.space_1))
                                        .py(px(metrics.space_3))
                                        .flex()
                                        .items_center()
                                        .gap(px(metrics.space_2))
                                        .border_b_1()
                                        .border_color(theme.border)
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w(px(0.))
                                                .flex()
                                                .items_center()
                                                .gap(px(metrics.space_1_5))
                                                .child(crate::ui::icons::icon(
                                                    "search",
                                                    16.,
                                                    theme.faint,
                                                ))
                                                .child(self.search.clone()),
                                        )
                                        .child(
                                            div()
                                                .flex_none()
                                                .flex()
                                                .items_center()
                                                .gap(px(metrics.space_1))
                                                .child(new_project)
                                                .child(open)
                                                .child(clone)
                                                .child(remote)
                                                .child(
                                                    div()
                                                        .size(px(24.))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .child(crate::ui::icons::icon(
                                                            "more",
                                                            16.,
                                                            theme.muted,
                                                        )),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("welcome-project-list")
                                        .flex_1()
                                        .min_h(px(0.))
                                        .overflow_y_scroll()
                                        .px(px(metrics.space_3))
                                        .py(px(metrics.space_2))
                                        .flex()
                                        .flex_col()
                                        .when(empty, |list| {
                                            list.child(
                                                div()
                                                    .py(px(8.))
                                                    .px(px(10.))
                                                    .text_color(theme.faint)
                                                    .child(if self.query.is_empty() {
                                                        "No recent projects"
                                                    } else {
                                                        "No matching projects"
                                                    }),
                                            )
                                        })
                                        .children(rows)
                                        .when_some(error, |list, error| {
                                            list.child(
                                                div()
                                                    .mt(px(8.))
                                                    .text_size(px(metrics.font_small_size))
                                                    .text_color(theme.error)
                                                    .child(error),
                                            )
                                        }),
                                )
                            })
                            .when(self.page == WelcomePage::Customize, |page| {
                                page.child(
                                    div()
                                        .p(px(28.))
                                        .flex()
                                        .flex_col()
                                        .gap(px(24.))
                                        .child(
                                            div()
                                                .text_size(px(metrics.font_ui_size))
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .child("Appearance"),
                                        )
                                        .child(
                                            div()
                                                .text_color(theme.muted)
                                                .child("Theme · Light (OpenIDEA default)"),
                                        ),
                                )
                            })
                            .when(self.page == WelcomePage::Plugins, |page| {
                                page.child(
                                    div()
                                        .p(px(28.))
                                        .flex()
                                        .flex_col()
                                        .gap(px(12.))
                                        .child(
                                            div()
                                                .text_size(px(metrics.font_ui_size))
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .child("Plugins"),
                                        )
                                        .child(div().text_color(theme.muted).child(
                                            "Plugin marketplace is available in the workbench",
                                        )),
                                )
                            }),
                    ),
            )
    }
}

fn display_path(path: &Path) -> String {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    path.strip_prefix(&home)
        .map(|rest| format!("~/{}", rest.to_string_lossy()))
        .unwrap_or_else(|_| path.to_string_lossy().into_owned())
}

fn mix_srgb(first: gpui::Hsla, second: gpui::Hsla, first_weight: f32) -> gpui::Hsla {
    let first = first.to_rgb();
    let second = second.to_rgb();
    let second_weight = 1. - first_weight;
    gpui::Hsla::from(gpui::Rgba {
        r: first.r * first_weight + second.r * second_weight,
        g: first.g * first_weight + second.g * second_weight,
        b: first.b * first_weight + second.b * second_weight,
        a: first.a * first_weight + second.a * second_weight,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_paths_are_shown_relative_to_home() {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        assert_eq!(
            display_path(&home.join("Code/solo/RustIdea")),
            "~/Code/solo/RustIdea"
        );
        assert_eq!(display_path(Path::new("/outside")), "/outside");
    }

    #[test]
    fn welcome_version_is_the_pinned_product_version() {
        assert_eq!(OPENIDEA_VERSION, "0.1.54");
    }
}
