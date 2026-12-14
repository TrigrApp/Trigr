//! The trigr desktop UI — sidebar navigation + views, wired to trigr-engine.
//! Ported from the legacy Tauri React frontend (`legacy/src/**`) at design
//! parity: same layout (sidebar ~220px + content), same palette (variables.css,
//! violet #8b5cf6 accent), same i18n strings.

use crate::docs::{DOC_SECTIONS, QUICK_EXAMPLES};
use crate::i18n::t;
use crate::settings::AppSettings;
use crate::updater::{self, UPDATER_ENDPOINT};
use crate::widgets::{
    btn_ghost, btn_ghost_ic, btn_pill_ic, btn_primary_ic, btn_secondary, btn_secondary_ic,
    code_badge, edit_shell, icon, icon_btn_svg, mix_over, on_accent, parse_hex_color,
    popup_select, search_shell, toggle, SelectOption, BG_CARD, BG_HOVER, BG_INPUT, BG_PRIMARY,
    BG_SIDEBAR, BG_TERTIARY, BORDER, DANGER, DANGER_MUTED, LineEditor, RADIUS_LG, RADIUS_MD,
    RADIUS_SM, SUCCESS, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use gpui::{
    actions, div, img, prelude::*, px, rgb, rgba, Context, Entity, SharedString, Window,
};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};
use trigr_engine::{
    package::Package, script, Expander, GlobalVar, PackageManager, Trigger, TriggerManager,
    TriggerVar,
};

actions!(runner, [RunScript]);

const SIDEBAR_W: f32 = 220.0;
const SIDEBAR_W_COLLAPSED: f32 = 56.0;

/// Preset theme colors (legacy uses a blossom picker; we offer swatches).
const SWATCHES: [u32; 10] = [
    0x8b5cf6, 0xa78bfa, 0x6366f1, 0x3b82f6, 0x06b6d4, 0x10b981, 0x22c55e, 0xf59e0b, 0xf97316,
    0xef4444,
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Triggers,
    GlobalVars,
    ScriptLang,
    ScriptRunner,
    Packages,
    PackageDetail,
    Settings,
}

enum UpdateState {
    Idle,
    Checking,
    UpToDate,
    /// Newer feed version found (not Clone — the updater feeds own it).
    Available(String),
    Downloading,
    Error,
}

struct Flash {
    msg: String,
    at: Instant,
}

struct TriggerFormState {
    id: Option<String>,
    text: Entity<LineEditor>,
    replacement: Entity<LineEditor>,
    category: Entity<LineEditor>,
    args_mode: bool,
    vars: Vec<TriggerVar>,
    var_name: Entity<LineEditor>,
    var_script: Entity<LineEditor>,
    preview: Option<Result<String, String>>,
}

struct GVarFormState {
    id: Option<String>,
    name: Entity<LineEditor>,
    script: Entity<LineEditor>,
    preview: Option<Result<String, String>>,
}

pub struct TrigrApp {
    manager: TriggerManager,
    package_mgr: PackageManager,
    expander: Arc<Expander>,
    settings: AppSettings,
    accent: u32,
    view: View,
    collapsed: bool,
    triggers: Vec<Trigger>,
    gvars: Vec<GlobalVar>,
    packages: Vec<Package>,
    installed: Vec<String>,
    collapsed_cats: HashSet<String>,
    search: Entity<LineEditor>,
    ender_edit: Entity<LineEditor>,
    trigger_form: Option<TriggerFormState>,
    gvar_form: Option<GVarFormState>,
    detail: Option<Package>,
    // script runner
    code: Entity<LineEditor>,
    arg_edits: Vec<Entity<LineEditor>>,
    run_out: Option<Result<String, String>>,
    recents: Vec<String>,
    recents_open: bool,
    // updater
    upd: UpdateState,
    upd_checked: bool,
    flash: Option<Flash>,
    // explanations & popup controls
    show_help: bool,
    cat_pick_open: bool,
    lang_pick_open: bool,
    font_pick_open: bool,
}

impl TrigrApp {
    pub fn build(
        cx: &mut Context<Self>,
        manager: TriggerManager,
        package_mgr: PackageManager,
        expander: Arc<Expander>,
        settings: AppSettings,
    ) -> Self {
        let lang = settings.language.clone();

        let search = LineEditor::entity(
            false,
            &t(&lang, "triggers.search"),
            "",
            1,
            cx,
        );
        let ender_edit = LineEditor::entity(false, &settings.ender_char.clone(), &settings.ender_char, 1, cx);
        let code = LineEditor::entity(true, "", "", 6, cx);
        let arg_edits = vec![LineEditor::entity(false, "arg[0]", "", 1, cx)];

        let mut app = Self {
            manager,
            package_mgr,
            expander,
            settings: settings.clone(),
            accent: parse_hex_color(&settings.theme_color),
            view: View::Triggers,
            collapsed: false,
            triggers: vec![],
            gvars: vec![],
            packages: vec![],
            installed: vec![],
            collapsed_cats: HashSet::new(),
            search,
            ender_edit,
            trigger_form: None,
            gvar_form: None,
            detail: None,
            code,
            arg_edits,
            run_out: None,
            recents: vec![],
            recents_open: true,
            upd: UpdateState::Idle,
            upd_checked: false,
            flash: None,
            show_help: false,
            cat_pick_open: false,
            lang_pick_open: false,
            font_pick_open: false,
        };
        app.reload_data();

        // live search filtering + ender-char commit (typed chars -> !/other)
        cx.observe(&app.search, |_, _, cx| cx.notify()).detach();
        cx.observe(&app.ender_edit, |this, e, cx| this.on_ender_change(&e, cx))
            .detach();
        app
    }

    // ------------------------------------------------------------------
    // Data plumbing
    // ------------------------------------------------------------------

    fn reload_data(&mut self) {
        self.triggers = self.manager.get_triggers();
        self.gvars = self.manager.get_global_vars();
        self.packages = self.package_mgr.get_available_packages();
        self.installed = self.package_mgr.get_installed_packages();
    }

    /// Call after ANY trigger/var/package mutation: rebuilds the keystroke
    /// matcher and re-renders (legacy: same refresh contract).
    fn after_mutation(&mut self, cx: &mut Context<Self>) {
        self.expander.refresh();
        self.reload_data();
        cx.notify();
    }

    fn set_view(&mut self, view: View, cx: &mut Context<Self>) {
        self.view = view;
        self.trigger_form = None;
        self.gvar_form = None;
        self.show_help = false;
        self.cat_pick_open = false;
        self.lang_pick_open = false;
        self.font_pick_open = false;
        if view != View::PackageDetail {
            self.detail = None;
        }
        // legacy search state is view-local; reset the shared box on switch
        self.search.update(cx, |e, cx| {
            e.set_text("");
            cx.notify();
        });
        cx.notify();
    }

    fn flash(&mut self, msg: String, cx: &mut Context<Self>) {
        self.flash = Some(Flash {
            msg,
            at: Instant::now(),
        });
        cx.notify();
    }

    fn flash_active(&self) -> bool {
        self.flash
            .as_ref()
            .map(|f| f.at.elapsed() < Duration::from_millis(2000))
            .unwrap_or(false)
    }

    fn is_installed(&self, id: &str) -> bool {
        self.installed.iter().any(|i| i == id)
    }

    // ------------------------------------------------------------------
    // Render root
    // ------------------------------------------------------------------

    pub fn render_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_rem_size(px(self.settings.font_size as f32));

        // Sidebar auto-checks for updates on start (legacy behavior).
        if !self.upd_checked {
            self.upd_checked = true;
            self.check_updates(cx);
        }

        let sidebar = self.render_sidebar(window, cx);
        let content = self.render_content(window, cx);

        div()
            .flex()
            .flex_row()
            .size_full()
            .bg(rgb(BG_PRIMARY))
            .text_color(rgb(TEXT_PRIMARY))
            .child(sidebar)
            .child(content)
    }

    // ------------------------------------------------------------------
    // Sidebar
    // ------------------------------------------------------------------

    fn nav_item(
        &self,
        cx: &Context<Self>,
        id: &'static str,
        icon_name: &str,
        label: String,
        active: bool,
        badge: Option<usize>,
        target: View,
    ) -> gpui::Stateful<gpui::Div> {
        let accent = self.accent;
        let (bg, hover_bg, fg, icon_fg) = if active {
            (mix_over(accent, 0.15, BG_SIDEBAR), mix_over(accent, 0.25, BG_SIDEBAR), TEXT_PRIMARY, accent)
        } else {
            (0u32, BG_TERTIARY, TEXT_SECONDARY, TEXT_MUTED)
        };
        let collapsed = self.collapsed;

        let mut item = div()
            .id(id)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(12.))
            .px(px(11.))
            .py(px(9.))
            .mx(px(8.))
            .rounded(RADIUS_SM)
            .w_full()
            .w(self.width() - px(16.))
            .bg(if active { rgb(bg) } else { rgba(((0) << 8) | 0) })
            .text_sm()
            .text_color(rgb(fg))
            .cursor_pointer()
            .hover(move |style| style.bg(rgb(hover_bg)))
            .child(div().w(px(16.)).flex().justify_center().child(icon(icon_name, 16, icon_fg)));
        if !collapsed {
            item = item.child(
                div()
                    .flex_1()
                    .truncate()
                    .child(label),
            );
            if let Some(n) = badge {
                item = item.child(
                    div()
                        .px(px(6.))
                        .rounded(px(12.))
                        .text_xs()
                        .bg(rgb(if active { mix_over(accent, 0.3, BG_SIDEBAR) } else { BG_TERTIARY }))
                        .text_color(rgb(if active { accent } else { TEXT_MUTED }))
                        .child(n.to_string()),
                );
            }
        }
        item.on_click(cx.listener(move |this, _, _, cx| this.set_view(target, cx)))
    }

    fn width(&self) -> gpui::Pixels {
        if self.collapsed {
            px(SIDEBAR_W_COLLAPSED)
        } else {
            px(SIDEBAR_W)
        }
    }

    fn render_sidebar(&self, _window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.settings.language.clone();
        let accent = self.accent;
        let collapsed = self.collapsed;

        let nav_trigger = self.nav_item(
            cx,
            "nav-triggers",
            "Zap",
            t(&lang, "sidebar.triggers"),
            self.view == View::Triggers,
            Some(self.triggers.len()),
            View::Triggers,
        );
        let nav_vars = self.nav_item(
            cx,
            "nav-vars",
            "Hash",
            t(&lang, "sidebar.variables"),
            self.view == View::GlobalVars,
            Some(self.gvars.len()),
            View::GlobalVars,
        );
        let nav_docs = self.nav_item(cx, "nav-docs", "BookOpen", t(&lang, "sidebar.script"), self.view == View::ScriptLang, None, View::ScriptLang);
        let nav_runner = self.nav_item(cx, "nav-runner", "Terminal", t(&lang, "sidebar.scriptrunner"), self.view == View::ScriptRunner, None, View::ScriptRunner);
        let nav_pkgs = self.nav_item(cx, "nav-pkgs", "Package", t(&lang, "sidebar.packages"), self.view == View::Packages || self.view == View::PackageDetail, None, View::Packages);
        let nav_settings = self.nav_item(cx, "nav-settings", "Settings", t(&lang, "sidebar.settings"), self.view == View::Settings, None, View::Settings);

        // Update banner (legacy sidebar footer).
        let update_banner = match &self.upd {
            UpdateState::Available(_) => Some(("ArrowUpFromLine", "Update Available", accent)),
            UpdateState::Downloading => Some(("Loader", "Downloading...", TEXT_MUTED)),
            UpdateState::Error => Some(("RefreshCw", "Update failed - try again", DANGER)),
            _ => None,
        };

        let mut sidebar = div()
            .flex()
            .flex_col()
            .bg(rgb(BG_SIDEBAR))
            .w(self.width())
            .h_full()
            .child(
                // header: logo + collapse button
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .px(px(12.))
                    .pt(px(14.))
                    .pb(px(10.))
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                // Brand logo (full-color SVG via img; rasterizes
                                // through the asset source's embedded logo.svg).
                                img("logo.svg")
                                    .size(px(22.))
                                    .flex_shrink_0(),
                            )
                            .when(!collapsed, |el| {
                                el.child(div().text_base().child("trigr"))
                            }),
                    )
                    .when(!collapsed, |el| {
                        el.child(
                            div()
                                .id("sidebar-collapse")
                                .w(px(26.))
                                .h(px(26.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(RADIUS_SM)
                                .cursor_pointer()
                                .hover(|style| style.bg(rgb(BG_TERTIARY)))
                                .child(icon("ChevronLeft", 14, TEXT_MUTED))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.collapsed = true;
                                    cx.notify();
                                })),
                        )
                    }),
            )
            .child(
                div().flex().flex_col().gap(px(2.)).mt(px(6.)).child(nav_trigger).child(nav_vars).child(nav_docs).child(nav_runner).child(nav_pkgs).child(nav_settings),
            );

        // footer
        let mut footer = div().flex().flex_col().gap(px(2.)).px(px(8.)).pb(px(10.)).mt_auto();
        if let Some((glyph, label, color)) = update_banner {
            footer = footer.child(
                div()
                    .id("update-banner")
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(RADIUS_SM)
                    .bg(rgb(mix_over(accent, 0.12, BG_SIDEBAR)))
                    .text_xs()
                    .text_color(rgb(color))
                    .cursor_pointer()
                    .child(icon(glyph, 14, color))
                    .when(!collapsed, |el| el.child(div().truncate().child(label.to_string())))
                    .on_click(cx.listener(|this, _, _, cx| this.on_update_banner_clicked(cx))),
            );
        }
        if !collapsed {
            footer = footer
                .child(
                    div()
                        .id("btn-export")
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.))
                        .px(px(11.))
                        .py(px(8.))
                        .rounded(RADIUS_SM)
                        .text_sm()
                        .text_color(rgb(TEXT_SECONDARY))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(BG_TERTIARY)))
                        .child(icon("Download", 14, TEXT_SECONDARY))
                        .child(t(&lang, "sidebar.export"))
                        .on_click(cx.listener(|this, _, _, cx| this.export_data(cx))),
                )
                .child(
                    div()
                        .id("btn-import")
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.))
                        .px(px(11.))
                        .py(px(8.))
                        .rounded(RADIUS_SM)
                        .text_sm()
                        .text_color(rgb(TEXT_SECONDARY))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(BG_TERTIARY)))
                        .child(icon("Upload", 14, TEXT_SECONDARY))
                        .child(t(&lang, "sidebar.import"))
                        .on_click(cx.listener(|this, _, _, cx| this.import_data(cx))),
                );
        }
        if collapsed {
            footer = footer.child(
                div()
                    .id("sidebar-expand")
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(30.))
                    .rounded(RADIUS_SM)
                    .text_color(rgb(TEXT_MUTED))
                    .text_sm()
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(BG_TERTIARY)))
                    .child(icon("ChevronRight", 14, TEXT_MUTED))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.collapsed = false;
                        cx.notify();
                    })),
            );
        }
        sidebar = sidebar.child(footer);

        sidebar
    }

    // ------------------------------------------------------------------
    // Content dispatch + shared bits
    // ------------------------------------------------------------------

    fn render_content(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let inner = match self.view {
            View::Triggers => self.view_triggers(window, cx).into_any_element(),
            View::GlobalVars => self.view_global_vars(window, cx).into_any_element(),
            View::ScriptLang => self.view_script_lang(window, cx).into_any_element(),
            View::ScriptRunner => self.view_runner(window, cx).into_any_element(),
            View::Packages => self.view_packages(window, cx).into_any_element(),
            View::PackageDetail => self.view_package_detail(window, cx).into_any_element(),
            View::Settings => self.view_settings(window, cx).into_any_element(),
        };
        div()
            .flex_1()
            .h_full()
            .min_w_0()
            .overflow_hidden()
            .child(inner)
    }

    fn view_header(
        &self,
        title: String,
        subtitle: String,
        ic: Option<&'static str>,
        actions: Option<impl IntoElement>,
    ) -> gpui::Div {
        let mut header = div()
            .flex()
            .flex_row()
            .items_start()
            .justify_between()
            .mb(px(18.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.))
                            .children(ic.map(|ic| icon(ic, 18, self.accent)))
                            .child(div().text_xl().child(title)),
                    )
                    .child(div().text_sm().text_color(rgb(TEXT_SECONDARY)).child(subtitle)),
            );
        if let Some(a) = actions {
            header = header.child(
                div().flex().flex_row().items_center().gap(px(8.)).child(a),
            );
        }
        header
    }

    /// The Info toggle placed next to view headers — reveals the per-view
    /// "how this works" panel (`help_box`).
    fn help_toggle(&self, lang: &str, cx: &Context<Self>) -> gpui::Stateful<gpui::Div> {
        div()
            .id("help-toggle")
            .flex()
            .flex_row()
            .items_center()
            .gap(px(5.))
            .px(px(8.))
            .py(px(5.))
            .rounded(RADIUS_SM)
            .text_xs()
            .text_color(rgb(if self.show_help { self.accent } else { TEXT_MUTED }))
            .bg(rgb(if self.show_help {
                mix_over(self.accent, 0.14, BG_CARD)
            } else {
                BG_TERTIARY
            }))
            .cursor_pointer()
            .hover(|style| style.text_color(rgb(TEXT_PRIMARY)))
            .child(icon("Info", 13, if self.show_help { self.accent } else { TEXT_MUTED }))
            .child(t(
                lang,
                if self.show_help { "help.hide" } else { "help.show" },
            ))
            .on_click(cx.listener(|this, _, _, cx| {
                this.show_help = !this.show_help;
                cx.notify();
            }))
    }

    /// The "how this works" panel for the current view (None when collapsed).
    fn help_box(&self, lang: &str, key: &str) -> Option<gpui::Div> {
        if !self.show_help {
            return None;
        }
        Some(
            div()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(10.))
                .mb(px(14.))
                .px(px(12.))
                .py(px(9.))
                .rounded(RADIUS_MD)
                .bg(rgb(mix_over(self.accent, 0.08, BG_CARD)))
                .border_1()
                .border_color(rgb(mix_over(self.accent, 0.25, BG_CARD)))
                .child(icon("Info", 14, self.accent))
                .child(
                    div()
                        .flex_1()
                        .text_xs()
                        .text_color(rgb(TEXT_SECONDARY))
                        .child(t(lang, key)),
                ),
        )
    }

    fn empty_state(&self, title: String, hint: String) -> gpui::Div {
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .py(px(48.))
            .child(div().text_lg().child(title))
            .child(div().text_sm().text_color(rgb(TEXT_MUTED)).child(hint))
    }

    fn card_base(&self) -> gpui::Div {
        div()
            .flex()
            .flex_col()
            .w_full()
            .rounded(RADIUS_LG)
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .px(px(16.))
            .py(px(12.))
    }

    // ------------------------------------------------------------------
    // Triggers view
    // ------------------------------------------------------------------

    fn filtered_triggers(&self, cx: &Context<Self>) -> Vec<Trigger> {
        let q = self.search.read(cx).text().trim().to_lowercase();
        if q.is_empty() {
            self.triggers.clone()
        } else {
            self.triggers
                .iter()
                .filter(|t| {
                    t.trigger_text.to_lowercase().contains(&q)
                        || t.replacement.to_lowercase().contains(&q)
                        || t.category.to_lowercase().contains(&q)
                })
                .cloned()
                .collect()
        }
    }

    fn view_triggers(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.settings.language.clone();
        let accent = self.accent;
        let filtered = self.filtered_triggers(cx);

        let new_btn = btn_primary_ic("btn-new-trigger", &t(&lang, "triggers.new"), "Plus", accent).on_click(
            cx.listener(|this, _, window, cx| this.open_trigger_form(None, window, cx)),
        );

        let mut col = div()
            .flex()
            .flex_col()
            .child(self.view_header(
                t(&lang, "triggers.title"),
                t(&lang, "triggers.subtitle"),
                Some("Zap"),
                Some(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .child(self.help_toggle(&lang, cx))
                        .child(new_btn),
                ),
            ))
            .children(self.help_box(&lang, "help.triggers"));

        // form panel
        if self.trigger_form.is_some() {
            col = col.child(self.render_trigger_form(window, cx));
        }

        // search bar
        let search_focused = self.search.read(cx).is_focused(window);
        col = col.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .mb(px(14.))
                .child(search_shell(self.search.clone(), search_focused, accent)),
        );

        if self.triggers.is_empty() {
            col = col.child(self.empty_state(t(&lang, "triggers.empty"), t(&lang, "triggers.empty_hint")));
        } else if filtered.is_empty() {
            col = col.child(self.empty_state("No matches".into(), "Try a different search term".into()));
        } else {
            // grouped by category (sorted), uncategorized last (plain list)
            let mut categories: Vec<String> = Vec::new();
            for t in &filtered {
                if !t.category.is_empty() && !categories.contains(&t.category) {
                    categories.push(t.category.clone());
                }
            }
            categories.sort();
            for cat in categories {
                let items: Vec<Trigger> = filtered
                    .iter()
                    .filter(|t| t.category == cat)
                    .cloned()
                    .collect();
                let is_collapsed = self.collapsed_cats.contains(&cat);
                let mut group = div().flex().flex_col().mb(px(6.)).child(
                    div()
                        .id(SharedString::from(format!("catgroup-{}", cat)))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .px(px(4.))
                        .py(px(6.))
                        .text_sm()
                        .text_color(rgb(TEXT_SECONDARY))
                        .cursor_pointer()
                        .hover(|style| style.text_color(rgb(TEXT_PRIMARY)))
                        .child(icon(
                            if is_collapsed { "ChevronRight" } else { "ChevronDown" },
                            14,
                            TEXT_MUTED,
                        ))
                        .child(div().child(cat.clone()))
                        .child(
                            div()
                                .px(px(6.))
                                .rounded(px(12.))
                                .text_xs()
                                .bg(rgb(BG_TERTIARY))
                                .text_color(rgb(TEXT_MUTED))
                                .child(items.len().to_string()),
                        )
                        .on_click(cx.listener({
                            let cat = cat.clone();
                            move |this, _, _, cx| {
                                if !this.collapsed_cats.remove(&cat) {
                                    this.collapsed_cats.insert(cat.clone());
                                }
                                cx.notify();
                            }
                        })),
                );
                if !is_collapsed {
                    for t in &items {
                        group = group.child(self.trigger_card(t, cx));
                    }
                }
                col = col.child(group);
            }

            for t in filtered.iter().filter(|t| t.category.is_empty()) {
                col = col.child(self.trigger_card(t, cx));
            }
        }

        div()
            .id("scroll-triggers")
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .p(px(20.))
            .overflow_y_scroll()
            .child(col)
    }

    fn trigger_card(&self, t: &Trigger, cx: &Context<Self>) -> impl IntoElement {
        let accent = self.accent;
        let id = t.id.clone();
        let args_badge = if t.args_mode {
            Some(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.))
                    .px(px(6.))
                    .py(px(1.))
                    .rounded(px(10.))
                    .text_xs()
                    .text_color(rgb(accent))
                    .bg(rgb(mix_over(accent, 0.15, BG_CARD)))
                    .child(icon("Workflow", 12, accent))
                    .child("args"),
            )
        } else {
            None
        };

        self.card_base()
            .opacity(if t.enabled { 1.0 } else { 0.45 })
            .mb(px(8.))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.))
                            .child(code_badge(t.trigger_text.clone(), accent))
                            .children(args_badge),
                    )
                    // spacer
                    .child(div().flex_1())
                    .child(toggle(SharedString::from(format!("tg-{}", id)), t.enabled, accent).on_click(
                        cx.listener({
                            let id = id.clone();
                            move |this, _, _, cx| this.toggle_trigger(&id, cx)
                        }),
                    ))
                    .child(
                        icon_btn_svg(SharedString::from(format!("ed-{}", id)), "Edit2", TEXT_SECONDARY, false)
                            .on_click(cx.listener({
                                let id = id.clone();
                                move |this, _, window, cx| this.open_trigger_form(Some(id.clone()), window, cx)
                            })),
                    )
                    .child(
                        icon_btn_svg(SharedString::from(format!("del-{}", id)), "Trash", DANGER, true).on_click(
                            cx.listener({
                                let id = id.clone();
                                move |this, _, _, cx| this.delete_trigger(&id, cx)
                            }),
                        ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.))
                    .mt(px(6.))
                    .child(icon("ArrowRight", 12, TEXT_MUTED))
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(TEXT_SECONDARY))
                            .truncate()
                            .child(t.replacement.clone()),
                    ),
            )
    }

    // ------------------------------------------------------------------
    // Trigger form
    // ------------------------------------------------------------------

    fn open_trigger_form(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let tr = id.as_ref().and_then(|id| self.triggers.iter().find(|t| &t.id == id));
        let (text, replacement, category, args_mode, vars) = match tr {
            Some(t) => (
                t.trigger_text.clone(),
                t.replacement.clone(),
                t.category.clone(),
                t.args_mode,
                t.vars.clone(),
            ),
            None => (String::new(), String::new(), String::new(), false, vec![]),
        };
        let trigger_text = LineEditor::entity(false, "e.g. ;email", &text, 1, cx);
        let replacement_ed = LineEditor::entity(true, "Use {{expression}} for inline Trill", &replacement, 3, cx);
        let category_ed = LineEditor::entity(false, "e.g. work, email", &category, 1, cx);
        let var_name = LineEditor::entity(false, "name", "", 1, cx);
        let var_script = LineEditor::entity(false, "e.g. date('%Y-%m-%d')", "", 1, cx);
        self.trigger_form = Some(TriggerFormState {
            id,
            text: trigger_text.clone(),
            replacement: replacement_ed,
            category: category_ed,
            args_mode,
            vars,
            var_name,
            var_script,
            preview: None,
        });
        cx.notify();
        let fh = trigger_text.read(cx).handle();
        window.focus(&fh, cx);
    }

    fn render_trigger_form(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let Some(form) = self.trigger_form.as_ref() else {
            return div().into_any_element();
        };
        let lang = self.settings.language.clone();
        let accent = self.accent;
        let is_edit = form.id.is_some();
        let save_label = if is_edit {
            t(&lang, "trigger.save")
        } else {
            t(&lang, "trigger.create")
        };

        let text_focused = form.text.read(cx).is_focused(window);
        let cat_focused = form.category.read(cx).is_focused(window);
        let repl_focused = form.replacement.read(cx).is_focused(window);

        // existing categories as PopupSelect options (quick-pick dropdown)
        let cat_selected = form.category.read(cx).text().trim().to_string();
        let cat_pick_label = if cat_selected.is_empty() {
            t(&lang, "trigger.category_pick")
        } else {
            cat_selected.clone()
        };
        let cat_options: Vec<SelectOption> = {
            let mut seen: HashSet<String> = HashSet::new();
            let mut opts = Vec::new();
            for tr in &self.triggers {
                if tr.category.is_empty() || !seen.insert(tr.category.clone()) {
                    continue;
                }
                let n = self
                    .triggers
                    .iter()
                    .filter(|x| x.category == tr.category)
                    .count();
                opts.push(SelectOption {
                    value: tr.category.clone().into(),
                    label: tr.category.clone(),
                    icon: None,
                    desc: Some(format!("{n} {}", t(&lang, "packages.triggers"))),
                });
            }
            opts.sort_by(|a, b| a.label.cmp(&b.label));
            opts.truncate(12);
            opts
        };
        let this_cat_open = self.cat_pick_open;

        let title = if is_edit {
            t(&lang, "trigger.form.edit")
        } else {
            t(&lang, "trigger.form.new")
        };

        let panel = div()
            .flex()
            .flex_col()
            .w_full()
            .mb(px(14.))
            .rounded(RADIUS_LG)
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .p(px(16.))
            // header
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .mb(px(12.))
                    .child(div().text_lg().child(title))
                    .child(
                        icon_btn_svg("form-close", "X", TEXT_MUTED, false).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.trigger_form = None;
                                this.cat_pick_open = false;
                                cx.notify();
                            },
                        )),
                    ),
            )
            // fields row: trigger text + category (free input + existing picks)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(12.))
                    .items_start()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap(px(4.))
                            .child(self.field_label(&lang, "trigger.text", "Zap"))
                            .child(edit_shell(form.text.clone(), text_focused, accent))
                            .children(self.field_help(&lang, "trigger.help.text")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap(px(4.))
                            .items_start()
                            .child(self.field_label(&lang, "trigger.category", "Hash"))
                            .child(edit_shell(form.category.clone(), cat_focused, accent))
                            .child(
                                // quick-pick dropdown over existing categories
                                div()
                                    .flex()
                                    .flex_row()
                                    .justify_start()
                                    .children(Some(popup_select(
                                        "cat-pick",
                                        cat_pick_label,
                                        Some("Hash"),
                                        cat_options,
                                        &cat_selected,
                                        this_cat_open,
                                        px(170.),
                                        accent,
                                        |this: &mut Self, _w: &mut Window, cx: &mut Context<Self>| {
                                            if this.cat_pick_open {
                                                this.cat_pick_open = false;
                                            } else {
                                                this.cat_pick_open = true;
                                            }
                                            cx.notify();
                                        },
                                        |this: &mut Self, opt: &SelectOption, _w: &mut Window, cx: &mut Context<Self>| {
                                            if let Some(f) = this.trigger_form.as_ref() {
                                                let text = opt.value.to_string();
                                                f.category.update(cx, |e, cx| {
                                                    e.set_text(&text);
                                                    cx.notify();
                                                });
                                            }
                                            this.cat_pick_open = false;
                                            cx.notify();
                                        },
                                        |this: &mut Self, _w: &mut Window, cx: &mut Context<Self>| {
                                            this.cat_pick_open = false;
                                            cx.notify();
                                        },
                                        cx,
                                    ))),
                            ),
                    ),
            )
            // replacement
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .mt(px(10.))
                    .child(self.field_label(&lang, "trigger.replacement", "Code"))
                    .child(edit_shell(form.replacement.clone(), repl_focused, accent))
                    .children(self.field_help(&lang, "trigger.help.replacement")),
            )
            // per-trigger vars editor
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .mt(px(12.))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
                            .child(icon("Variable", 12, TEXT_MUTED))
                            .child(div().text_sm().child("Variables")),
                    )
                    .children(self.field_help(&lang, "trigger.help.vars"))
                    .children(form.vars.iter().enumerate().map(|(i, v)| {
                        let name = v.name.clone();
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
                            .child(code_badge(format!("{{{{{}}}}}", name), accent))
                            .child(
                                div()
                                    .flex_1()
                                    .truncate()
                                    .text_sm()
                                    .text_color(rgb(TEXT_SECONDARY))
                                    .child(v.script.clone()),
                            )
                            .child(
                                icon_btn_svg(SharedString::from(format!("var-del-{}", i)), "Trash", DANGER, true)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let Some(f) = this.trigger_form.as_mut() {
                                            f.vars.remove(i);
                                            cx.notify();
                                        }
                                    })),
                            )
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
                            .mt(px(4.))
                            .child(edit_shell(form.var_name.clone(), false, accent).max_w(px(160.)))
                            .child(edit_shell(form.var_script.clone(), false, accent))
                            .child(
                                btn_secondary("var-add", "Add").on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(f) = this.trigger_form.as_mut() {
                                        let name =
                                            f.var_name.read(cx).text().trim().to_string();
                                        let script_ =
                                            f.var_script.read(cx).text().to_string();
                                        if !name.is_empty() {
                                            f.vars.push(TriggerVar { name, script: script_ });
                                            f.var_name.update(cx, |e, cx| {
                                                e.set_text("");
                                                cx.notify();
                                            });
                                            f.var_script.update(cx, |e, cx| {
                                                e.set_text("");
                                                cx.notify();
                                            });
                                            cx.notify();
                                        }
                                    }
                                })),
                            ),
                    ),
            )
            // footer: args toggle + buttons
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .mt(px(14.))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.))
                            .child(
                                toggle(
                                    "args-toggle",
                                    form.args_mode,
                                    accent,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(f) = this.trigger_form.as_mut() {
                                        f.args_mode = !f.args_mode;
                                        cx.notify();
                                    }
                                })),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .text_sm()
                                            .child(t(&lang, "trigger.args_mode")),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(TEXT_MUTED))
                                            .child(t(&lang, "trigger.args_desc")),
                                    )
                                    .when(form.args_mode, |el| {
                                        el.child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(mix_over(accent, 0.65, TEXT_PRIMARY)))
                                                .child(crate::i18n::t_with(
                                                    &lang,
                                                    "trigger.args_hint",
                                                    &[("ender", &self.settings.ender_char)],
                                                )),
                                        )
                                    })
                                    .children(self.field_help(&lang, "trigger.args_help")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                btn_secondary_ic("form-preview", &t(&lang, "trigger.preview"), "Eye")
                                    .on_click(cx.listener(|this, _, _, cx| this.preview_trigger_form(cx))),
                            )
                            .child(
                                btn_primary_ic("form-save", &save_label, "Check", accent).on_click(cx.listener(
                                    |this, _, _, cx| this.save_trigger_form(cx),
                                )),
                            ),
                    ),
            );

        let mut out = div().flex().flex_col().child(panel);
        if let Some(preview) = &form.preview {
            let (label, body, color) = match preview {
                Ok(v) => (t(&lang, "trigger.preview"), v.clone(), TEXT_SECONDARY),
                Err(e) => ("Error".to_string(), e.clone(), DANGER),
            };
            out = out.child(
                div()
                    .flex()
                    .flex_col()
                    .mt(px(10.))
                    .rounded(RADIUS_MD)
                    .bg(rgb(BG_INPUT))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .p(px(10.))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(label),
                    )
                    .child(
                        div()
                            .mt(px(4.))
                            .text_sm()
                            .text_color(rgb(color))
                            .child(body),
                    ),
            );
        }
        out.into_any_element()
    }

    /// A small muted form label with an icon.
    fn field_label(&self, _lang: &str, key: &str, ic: &str) -> gpui::Div {
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(5.))
            .child(icon(ic, 12, TEXT_MUTED))
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(TEXT_MUTED))
                    .child(t(_lang, key)),
            )
    }

    /// One-line muted helper text under a form control (demand: explanations).
    fn field_help(&self, lang: &str, key: &str) -> Option<gpui::Div> {
        Some(
            div()
                .text_xs()
                .text_color(rgb(TEXT_MUTED))
                .child(t(lang, key)),
        )
    }

    // ------------------------------------------------------------------
    // Global vars view
    // ------------------------------------------------------------------

    fn view_global_vars(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.settings.language.clone();
        let accent = self.accent;

        let new_btn = btn_primary_ic("btn-new-gvar", &t(&lang, "variables.new"), "Plus", accent).on_click(
            cx.listener(|this, _, window, cx| this.open_gvar_form(None, window, cx)),
        );

        let mut col = div()
            .flex()
            .flex_col()
            .child(self.view_header(
                t(&lang, "variables.title"),
                t(&lang, "variables.subtitle"),
                Some("Variable"),
                Some(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .child(self.help_toggle(&lang, cx))
                        .child(new_btn),
                ),
            ))
            .children(self.help_box(&lang, "help.variables"));

        if self.gvar_form.is_some() {
            col = col.child(self.render_gvar_form(window, cx));
        }

        if self.gvars.is_empty() {
            col = col.child(self.empty_state(t(&lang, "variables.empty"), t(&lang, "variables.empty_hint")));
        } else {
            for v in &self.gvars {
                let id = v.id.clone();
                col = col.child(
                    self.card_base()
                        .opacity(if v.enabled { 1.0 } else { 0.45 })
                        .mb(px(8.))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.))
                                .child(code_badge(format!("{{{{{}}}}}", v.name), accent))
                                .child(div().flex_1())
                                .child(
                                    toggle(SharedString::from(format!("gvtg-{}", id)), v.enabled, accent)
                                        .on_click(cx.listener({
                                            let id = id.clone();
                                            move |this, _, _, cx| this.toggle_gvar(&id, cx)
                                        })),
                                )
                                .child(
                                    icon_btn_svg(SharedString::from(format!("gved-{}", id)), "Edit2", TEXT_SECONDARY, false)
                                        .on_click(cx.listener({
                                            let id = id.clone();
                                            move |this, _, window, cx| this.open_gvar_form(Some(id.clone()), window, cx)
                                        })),
                                )
                                .child(
                                    icon_btn_svg(SharedString::from(format!("gvdel-{}", id)), "Trash", DANGER, true).on_click(
                                        cx.listener({
                                            let id = id.clone();
                                            move |this, _, _, cx| this.delete_gvar(&id, cx)
                                        }),
                                    ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.))
                                .mt(px(6.))
                                .child(icon("ArrowRight", 12, TEXT_MUTED))
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(rgb(TEXT_SECONDARY))
                                        .truncate()
                                        .child(v.script.clone()),
                                ),
                        ),
                );
            }
        }

        div()
            .id("scroll-gvars")
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .p(px(20.))
            .overflow_y_scroll()
            .child(col)
    }

    fn open_gvar_form(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let (name, script_text) = match id.as_ref().and_then(|id| self.gvars.iter().find(|g| &g.id == id)) {
            Some(v) => (v.name.clone(), v.script.clone()),
            None => (String::new(), String::new()),
        };
        let name_ed = LineEditor::entity(false, &t(&self.settings.language.clone(), "variable.form.name_placeholder"), &name, 1, cx);
        let script_ed = LineEditor::entity(true, &t(&self.settings.language.clone(), "variable.form.script_placeholder"), &script_text, 2, cx);
        self.gvar_form = Some(GVarFormState {
            id,
            name: name_ed.clone(),
            script: script_ed,
            preview: None,
        });
        cx.notify();
        let fh = name_ed.read(cx).handle();
        window.focus(&fh, cx);
    }

    fn render_gvar_form(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let Some(form) = self.gvar_form.as_ref() else {
            return div().into_any_element();
        };
        let lang = self.settings.language.clone();
        let accent = self.accent;
        let is_edit = form.id.is_some();
        let save_label = if is_edit {
            t(&lang, "variable.save")
        } else {
            t(&lang, "variable.create")
        };
        let name_focused = form.name.read(cx).is_focused(window);
        let script_focused = form.script.read(cx).is_focused(window);

        let title = if is_edit {
            t(&lang, "variable.form.edit")
        } else {
            t(&lang, "variable.form.new")
        };

        let panel = div()
            .flex()
            .flex_col()
            .w_full()
            .mb(px(14.))
            .rounded(RADIUS_LG)
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .p(px(16.))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .mb(px(12.))
                    .child(div().text_lg().child(title))
                    .child(
                        icon_btn_svg("gform-close", "X", TEXT_MUTED, false).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.gvar_form = None;
                                cx.notify();
                            },
                        )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(self.field_label(&lang, "variables.name", "Braces"))
                    .child(edit_shell(form.name.clone(), name_focused, accent)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .mt(px(10.))
                    .child(self.field_label(&lang, "variables.script", "Code"))
                    .child(edit_shell(form.script.clone(), script_focused, accent))
                    .children(self.field_help(&lang, "help.variables")),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .mt(px(14.))
                    .child(
                        btn_secondary_ic("gform-preview", &t(&lang, "variable.preview"), "Eye")
                            .on_click(cx.listener(|this, _, _, cx| this.preview_gvar_form(cx))),
                    )
                    .child(
                        btn_primary_ic("gform-save", &save_label, "Check", accent)
                            .on_click(cx.listener(|this, _, _, cx| this.save_gvar_form(cx))),
                    )
                    .child(
                        btn_ghost("gform-cancel", &t(&lang, "variable.cancel")).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.gvar_form = None;
                                cx.notify();
                            },
                        )),
                    ),
            );

        let mut out = div().flex().flex_col().child(panel);
        if let Some(preview) = &form.preview {
            let (body, color) = match preview {
                Ok(v) => (v.clone(), TEXT_SECONDARY),
                Err(e) => (e.clone(), DANGER),
            };
            out = out.child(
                div()
                    .flex()
                    .flex_col()
                    .mt(px(10.))
                    .rounded(RADIUS_MD)
                    .bg(rgb(BG_INPUT))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .p(px(10.))
                    .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child(t(&lang, "variable.preview")))
                    .child(div().mt(px(4.)).text_sm().text_color(rgb(color)).child(body)),
            );
        }
        out.into_any_element()
    }

    // ------------------------------------------------------------------
    // Packages view
    // ------------------------------------------------------------------

    fn view_packages(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.settings.language.clone();
        let accent = self.accent;
        let q = self.search.read(cx).text().trim().to_lowercase();

        let filtered: Vec<&Package> = if q.is_empty() {
            self.packages.iter().collect()
        } else {
            self.packages
                .iter()
                .filter(|p| {
                    p.name.to_lowercase().contains(&q) || p.description.to_lowercase().contains(&q)
                })
                .collect()
        };

        // Reset any trigger-filter text typed while on this view? The shared
        // search box is cleared when switching to packages on first open via
        // the nav click handler below (legacy uses a view-local search).

        let mut col = div().flex().flex_col().child(self.view_header(
            t(&lang, "packages.title"),
            t(&lang, "packages.subtitle"),
            Some("Package"),
            Some(self.help_toggle(&lang, cx)),
        ))
        .children(self.help_box(&lang, "help.packages"));

        let search_focused = self.search.read(cx).is_focused(window);
        col = col.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .mb(px(14.))
                .child(search_shell(self.search.clone(), search_focused, accent)),
        );

        if filtered.is_empty() {
            col = col.child(self.empty_state("No packages found".into(), "Check back later for new packages".into()));
        } else {
            for p in filtered {
                let installed = self.is_installed(&p.id);
                let pid = p.id.clone();
                let triggers_word = t(&lang, "packages.triggers");
                col = col.child(
                    self.card_base()
                        .flex_row()
                        .items_center()
                        .gap(px(12.))
                        .mb(px(8.))
                        .child(
                            div()
                                .size(px(34.))
                                .rounded(RADIUS_MD)
                                .bg(rgb(mix_over(accent, 0.15, BG_CARD)))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon("Package", 18, accent)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .gap(px(2.))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.))
                                        .child(
                                            div()
                                                .text_sm()
                                                .child(p.name.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(TEXT_MUTED))
                                                .child(format!("v{}", p.version)),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(TEXT_MUTED))
                                        .truncate()
                                        .child(p.description.clone()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(accent))
                                        .child(format!("{} {}", p.triggers.len(), triggers_word)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.))
                                .child(
                                    btn_ghost_ic(
                                        SharedString::from(format!("pkgview-{}", pid)),
                                        &t(&lang, "packages.view"),
                                        "ChevronRight",
                                    )
                                    .on_click(cx.listener({
                                        let pid = pid.clone();
                                        move |this, _, _, cx| {
                                            if let Some(p) = this.packages.iter().find(|p| p.id == pid) {
                                                this.detail = Some(p.clone());
                                            }
                                            this.set_view(View::PackageDetail, cx);
                                        }
                                    })),
                                )
                                .child(
                                    if installed {
                                        btn_pill_ic(SharedString::from(format!("pkgun-{}", pid)), &t(&lang, "packages.uninstall"), "Trash", accent, true)
                                            .on_click(cx.listener({
                                                let pid = pid.clone();
                                                move |this, _, _, cx| this.uninstall_package(&pid, cx)
                                            }))
                                            .into_any_element()
                                    } else {
                                        btn_pill_ic(SharedString::from(format!("pkgin-{}", pid)), &t(&lang, "packages.install"), "Download", accent, false)
                                            .on_click(cx.listener({
                                                let pid = pid.clone();
                                                move |this, _, _, cx| this.install_package(&pid, cx)
                                            }))
                                            .into_any_element()
                                    },
                                ),
                        ),
                );
            }
        }

        div()
            .id("scroll-packages")
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .p(px(20.))
            .overflow_y_scroll()
            .child(col)
    }

    fn view_package_detail(&self, _window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.settings.language.clone();
        let accent = self.accent;
        let Some(p) = self.detail.as_ref() else {
            return div().into_any_element();
        };
        let installed = self.is_installed(&p.id);
        let pid = p.id.clone();

        let mut col = div().flex().flex_col().child(
            self.view_header(
                p.name.clone(),
                p.description.clone(),
                Some("Package"),
                Some(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            btn_ghost_ic("pkg-back", &t(&lang, "packages.back"), "ChevronLeft").on_click(cx.listener(
                                |this, _, _, cx| this.set_view(View::Packages, cx),
                            )),
                        )
                        .child(if installed {
                            btn_pill_ic("pkgdetail-un", &t(&lang, "packages.uninstall"), "Trash", accent, true)
                                .on_click(cx.listener({
                                    let pid = pid.clone();
                                    move |this, _, _, cx| this.uninstall_package(&pid, cx)
                                }))
                                .into_any_element()
                        } else {
                            btn_pill_ic("pkgdetail-in", &t(&lang, "packages.install"), "Download", accent, false)
                                .on_click(cx.listener({
                                    let pid = pid.clone();
                                    move |this, _, _, cx| this.install_package(&pid, cx)
                                }))
                                .into_any_element()
                        }),
                ),
            ),
        );

        col = col.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.))
                .mb(px(12.))
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(TEXT_MUTED))
                        .child(format!("v{}", p.version)),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(accent))
                        .child(format!("{} {}", p.triggers.len(), t(&lang, "packages.triggers"))),
                ),
        );

        col = col.child(div().text_sm().mb(px(6.)).child("Triggers"));
        for tr in &p.triggers {
            col = col.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(RADIUS_SM)
                    .bg(rgb(BG_CARD))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .mb(px(4.))
                    .child(code_badge(tr.trigger_text.clone(), accent))
                    .child(icon("ArrowRight", 12, TEXT_MUTED))
                    .child(
                        div()
                            .flex_1()
                            .text_sm()
                            .text_color(rgb(TEXT_SECONDARY))
                            .truncate()
                            .child(tr.replacement.clone()),
                    ),
            );
        }

        div()
            .id("scroll-pkgdetail")
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .p(px(20.))
            .overflow_y_scroll()
            .child(col)
            .into_any_element()
    }

    // ------------------------------------------------------------------
    // Script language docs view
    // ------------------------------------------------------------------

    fn view_script_lang(&self, _window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.settings.language.clone();
        let col = div().flex().flex_col()
            .child(self.view_header(
                t(&lang, "script.title"),
                t(&lang, "script.subtitle"),
                Some("BookOpen"),
                Some(self.help_toggle(&lang, cx)),
            ))
            .children(self.help_box(&lang, "help.docs"))
            .child(
                btn_secondary_ic("docs-runner", &t(&lang, "sidebar.scriptrunner"), "Terminal").on_click(
                    cx.listener(|this, _, _, cx| this.set_view(View::ScriptRunner, cx)),
                ),
            );


        let mut sections = div().flex().flex_col().gap(px(12.));
        for s in DOC_SECTIONS {
            let mut sec = self.card_base().child(
                div()
                    .text_lg()
                    .mb(px(6.))
                    .child(s.title.to_string()),
            );
            sec = sec.child(
                div()
                    .text_sm()
                    .text_color(rgb(TEXT_SECONDARY))
                    .child(s.content.to_string()),
            );
            if !s.note.is_empty() {
                sec = sec.child(
                    div()
                        .text_xs()
                        .text_color(rgb(TEXT_MUTED))
                        .mt(px(4.))
                        .child(s.note.to_string()),
                );
            }
            let cards = div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(8.))
                .mt(px(10.))
                .children(s.cards.iter().map(|c| {
                    div()
                        .flex()
                        .flex_col()
                        .w(px(280.))
                        .rounded(RADIUS_MD)
                        .bg(rgb(BG_INPUT))
                        .border_1()
                        .border_color(rgb(BORDER))
                        .p(px(10.))
                        .gap(px(4.))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(self.accent))
                                .child(c.label.to_string()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(TEXT_MUTED))
                                .child(c.tip.to_string()),
                        )
                        .child(
                            div()
                                .text_sm()
                                .mt(px(2.))
                                .child(c.code.to_string()),
                        )
                }));
            sec = sec.child(cards);
            sections = sections.child(sec);
        }

        div()
            .id("scroll-docs")
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .p(px(20.))
            .overflow_y_scroll()
            .child(col)
            .child(sections)
    }

    // ------------------------------------------------------------------
    // Script runner view
    // ------------------------------------------------------------------

    fn view_runner(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let accent = self.accent;
        let _lang = self.settings.language.clone();

        let run_btn = btn_primary_ic("runner-run", "Run", "Play", accent).on_click(cx.listener(
            |this, _ev, window, cx| {
                TrigrApp::run(this, &RunScript, window, cx);
            },
        ));
        let docs_btn = btn_secondary_ic("runner-docs", "Docs", "BookOpen").on_click(cx.listener(|this, _, _, cx| {
            this.set_view(View::ScriptLang, cx)
        }));

        let code_focused = self.code.read(cx).is_focused(window);

        let mut col = div()
            .flex()
            .flex_col()
            .on_action(cx.listener(TrigrApp::run))
            .child(
                self.view_header(
                    "Script Runner".to_string(),
                    "Test and experiment with Trill expressions in real time".to_string(),
                    Some("Terminal"),
                    Some(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
                            .child(self.help_toggle(&_lang, cx))
                            .child(run_btn)
                            .child(docs_btn),
                    ),
                ),
            )
            .children(self.help_box(&_lang, "help.runner"));

        // quick examples (one-line description under each pill: demand #3)
        col = col.child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(6.))
                .mb(px(12.))
                .children(QUICK_EXAMPLES.iter().map(|(name, code)| {
                    div()
                        .id(SharedString::from(format!("quick-{}", name)))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.))
                        .px(px(10.))
                        .py(px(5.))
                        .rounded(px(16.))
                        .text_xs()
                        .bg(rgb(BG_INPUT))
                        .border_1()
                        .border_color(rgb(BORDER))
                        .text_color(rgb(TEXT_SECONDARY))
                        .cursor_pointer()
                        .hover(|style| {
                            style
                                .text_color(rgb(accent))
                                .bg(rgb(mix_over(accent, 0.1, BG_INPUT)))
                        })
                        .child(icon("Play", 10, TEXT_MUTED))
                        .child(name.to_string())
                        .child(
                            div()
                                .text_color(rgb(TEXT_MUTED))
                                .child(t(&_lang, &format!("runner.example.{}", name.to_lowercase()))),
                        )
                        .on_click(cx.listener({
                            let code = code.to_string();
                            move |this, _, _, cx| {
                                this.code.update(cx, |e, cx| {
                                    e.set_text(&code);
                                    cx.notify();
                                });
                                this.run_out = None;
                                cx.notify();
                            }
                        }))
                })),
        );

        // args panel
        let n_args = self
            .arg_edits
            .iter()
            .filter(|e| !e.read(cx).text().trim().is_empty())
            .count();
        let mut args_panel = div()
            .flex()
            .flex_col()
            .w_full()
            .rounded(RADIUS_MD)
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .p(px(10.))
            .mb(px(10.))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.))
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(format!("Args ({})", n_args)),
                    )
                    .child(
                        btn_secondary_ic("arg-add", "Add", "Plus").on_click(cx.listener(|this, _, _, cx| {
                            let n = this.arg_edits.len();
                            this.arg_edits
                                .push(LineEditor::entity(false, &format!("arg[{}]", n), "", 1, cx));
                            cx.notify();
                        })),
                    ),
            );
        for (i, edit) in self.arg_edits.iter().enumerate() {
            let focused = edit.read(cx).is_focused(window);
            args_panel = args_panel.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .mt(px(6.))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(format!("{}.", i)),
                    )
                    .child(edit_shell(edit.clone(), focused, accent))
                    .child(
                        icon_btn_svg(SharedString::from(format!("arg-del-{}", i)), "X", TEXT_MUTED, false)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if this.arg_edits.len() > 1 {
                                    this.arg_edits.remove(i);
                                    cx.notify();
                                }
                            })),
                    ),
            );
        }
        col = col.child(args_panel);

        // code editor
        col = col.child(
            div()
                .mb(px(10.))
                .child(edit_shell(self.code.clone(), code_focused, accent)),
        );

        // output
        if let Some(out) = &self.run_out {
            let (label, body, color) = match out {
                Ok(v) => ("Output", v.clone(), TEXT_PRIMARY),
                Err(e) => ("Error", e.clone(), DANGER),
            };
            col = col.child(
                div()
                    .flex()
                    .flex_col()
                    .rounded(RADIUS_MD)
                    .bg(rgb(BG_INPUT))
                    .border_1()
                    .border_color(rgb(if out.is_ok() { BORDER } else { DANGER_MUTED }))
                    .p(px(10.))
                    .mb(px(10.))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.))
                                    .text_xs()
                                    .text_color(rgb(if out.is_ok() { TEXT_MUTED } else { DANGER }))
                                    .child(label.to_string()),
                            )
                            .child(
                                if out.is_ok() {
                                    btn_ghost_ic("copy-output", "Copy result", "Copy")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let Some(Ok(v)) = &this.run_out {
                                                cx.write_to_clipboard(
                                                    gpui::ClipboardItem::new_string(v.clone()),
                                                );
                                                this.flash("Copied".to_string(), cx);
                                            }
                                        }))
                                        .into_any_element()
                                } else {
                                    btn_ghost_ic("clear-output", "Clear", "X")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.run_out = None;
                                            cx.notify();
                                        }))
                                        .into_any_element()
                                },
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(8.))
                            .mt(px(4.))
                            .text_sm()
                            .text_color(rgb(color))
                            .child(icon(
                                if out.is_ok() { "ArrowRight" } else { "X" },
                                13,
                                color,
                            ))
                            .child(div().flex_1().min_w_0().child(body)),
                    ),
            );
        }

        // recent scripts
        if !self.recents.is_empty() {
            let mut recent = div().flex().flex_col().child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .py(px(6.))
                    .child(
                        div()
                            .id("recents-toggle")
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .cursor_pointer()
                            .child(icon(
                                if self.recents_open { "ChevronDown" } else { "ChevronRight" },
                                12,
                                TEXT_MUTED,
                            ))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.recents_open = !this.recents_open;
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.))
                            .child(icon("Clock", 12, TEXT_MUTED))
                            .child(div().text_sm().child("Recent Scripts")),
                    )
                    .child(
                        div()
                            .px(px(6.))
                            .rounded(px(12.))
                            .text_xs()
                            .bg(rgb(BG_TERTIARY))
                            .text_color(rgb(TEXT_MUTED))
                            .child(self.recents.len().to_string()),
                    )
                    .child(div().flex_1())
                    .child(
                        btn_ghost("recents-clear", "Clear all").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.recents.clear();
                                cx.notify();
                            },
                        )),
                    ),
            );
            if self.recents_open {
                recent = recent.child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(8.))
                        .children(self.recents.iter().enumerate().map(|(i, script)| {
                            let preview: String = if script.len() > 80 {
                                format!("{}...", &script[..80.min(script.len())])
                            } else {
                                script.clone()
                            };
                            div()
                                .id(SharedString::from(format!("recent-{}", i)))
                                .max_w(px(360.))
                                .px(px(10.))
                                .py(px(6.))
                                .rounded(RADIUS_SM)
                                .bg(rgb(BG_CARD))
                                .border_1()
                                .border_color(rgb(BORDER))
                                .text_xs()
                                .text_color(rgb(TEXT_SECONDARY))
                                .cursor_pointer()
                                .hover(|style| style.bg(rgb(BG_HOVER)))
                                .truncate()
                                .child(preview)
                                .on_click(cx.listener({
                                    let script = script.clone();
                                    move |this, _, _, cx| {
                                        this.code.update(cx, |e, cx| {
                                            e.set_text(&script);
                                            cx.notify();
                                        });
                                        this.run_out = None;
                                        cx.notify();
                                    }
                                }))
                        })),
                );
            }
            col = col.child(recent);
        }

        div()
            .id("scroll-runner")
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .p(px(20.))
            .overflow_y_scroll()
            .child(col)
    }

    fn run(&mut self, _: &RunScript, _window: &mut Window, cx: &mut Context<Self>) {
        let source = self.code.read(cx).text().to_string();
        if source.trim().is_empty() {
            return;
        }
        let args: Vec<String> = self
            .arg_edits
            .iter()
            .map(|e| e.read(cx).text().to_string())
            .filter(|a| !a.trim().is_empty())
            .collect();
        let result = script::evaluate_with_args(&source, &HashMap::new(), &args);
        // keep recents (legacy keeps the 20 most recent)
        self.recents.retain(|s| s != &source);
        self.recents.insert(0, source);
        self.recents.truncate(20);
        self.run_out = Some(result);
        cx.notify();
    }

    // ------------------------------------------------------------------
    // Settings view
    // ------------------------------------------------------------------

    fn view_settings(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.settings.language.clone();
        let accent = self.accent;
        let ender_focused = self.ender_edit.read(cx).is_focused(window);

        let mut col = div().flex().flex_col().child(
            self.view_header(
                t(&lang, "settings.title"),
                t(&lang, "settings.subtitle"),
                Some("Settings"),
                Some(self.help_toggle(&lang, cx)),
            ),
        )
        .children(self.help_box(&lang, "help.settings"));

        if self.flash_active() {
            if let Some(f) = &self.flash {
                col = col.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.))
                        .text_xs()
                        .text_color(rgb(SUCCESS))
                        .mb(px(8.))
                        .child(icon("Check", 13, SUCCESS))
                        .child(f.msg.clone()),
                );
            }
        }

        // --- Appearance card
        let mut swatches = div().flex().flex_row().items_center().gap(px(6.)).flex_wrap();
        for c in SWATCHES {
            let is_current = self.accent == c;
            swatches = swatches.child(
                div()
                    .id(SharedString::from(format!("swatch-{:06x}", c)))
                    .w(px(22.))
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(RADIUS_SM)
                    .bg(rgb(c))
                    .border_1()
                    .border_color(rgb(if is_current { TEXT_PRIMARY } else { BORDER }))
                    .cursor_pointer()
                    .hover(|style| style.border_color(rgb(TEXT_PRIMARY)))
                    .when(is_current, |el| el.child(icon("Check", 13, on_accent(c))))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_theme_color(c, cx))),
            );
        }

        // font-size dropdown options (12..20)
        let font_size = self.settings.font_size;
        let font_options = (12..=20u32)
            .map(|v| SelectOption {
                value: format!("{v}").into(),
                label: format!("{v} px"),
                icon: None,
                desc: None,
            })
            .collect::<Vec<_>>();

        // language dropdown options
        let lang_code = self.settings.language.clone();
        let lang_options: Vec<SelectOption> = crate::i18n::LANGUAGES
            .iter()
            .map(|(code, label)| SelectOption {
                value: (*code).into(),
                label: label.to_string(),
                icon: None,
                desc: None,
            })
            .collect();

        col = col.child(
            settings_card("Appearance")
                .child(settings_row(
                    t(&lang, "settings.theme_color"),
                    t(&lang, "settings.theme_color_desc"),
                    Some(t(&lang, "settings.theme_help")),
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .child(icon("Palette", 14, TEXT_MUTED))
                        .child(swatches),
                ))
                .child(settings_row(
                    t(&lang, "settings.font_size"),
                    t(&lang, "settings.font_size_desc"),
                    Some(t(&lang, "settings.font_help")),
                    popup_select(
                        "font-size-pick",
                        format!("{font_size} px"),
                        None,
                        font_options,
                        &format!("{font_size}"),
                        self.font_pick_open,
                        px(110.),
                        accent,
                        |this: &mut Self, _w: &mut Window, cx: &mut Context<Self>| {
                            this.font_pick_open = !this.font_pick_open;
                            cx.notify();
                        },
                        |this: &mut Self, opt: &SelectOption, _w: &mut Window, cx: &mut Context<Self>| {
                            if let Ok(v) = opt.value.parse::<u32>() {
                                this.set_font_size(v, cx);
                            }
                            this.font_pick_open = false;
                            cx.notify();
                        },
                        |this: &mut Self, _w: &mut Window, cx: &mut Context<Self>| {
                            this.font_pick_open = false;
                            cx.notify();
                        },
                        cx,
                    ),
                )),
        );

        // --- Behavior card
        col = col.child(
            settings_card("Behavior")
                .child(settings_row(
                    t(&lang, "settings.ender_char"),
                    t(&lang, "settings.ender_char_desc"),
                    Some(t(&lang, "settings.ender_help")),
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .child(icon("Keyboard", 14, TEXT_MUTED))
                        .child(edit_shell(self.ender_edit.clone(), ender_focused, accent).max_w(px(72.))),
                ))
                .child(settings_row(
                    t(&lang, "settings.language"),
                    t(&lang, "settings.language_desc"),
                    Some(t(&lang, "settings.language_help")),
                    popup_select(
                        "lang-pick",
                        crate::i18n::LANGUAGES
                            .iter()
                            .find(|(code, _)| *code == lang_code)
                            .map(|(_, label)| label.to_string())
                            .unwrap_or_else(|| lang_code.clone()),
                        None,
                        lang_options,
                        &lang_code,
                        self.lang_pick_open,
                        px(150.),
                        accent,
                        |this: &mut Self, _w: &mut Window, cx: &mut Context<Self>| {
                            this.lang_pick_open = !this.lang_pick_open;
                            cx.notify();
                        },
                        |this: &mut Self, opt: &SelectOption, _w: &mut Window, cx: &mut Context<Self>| {
                            this.set_language(opt.value.as_ref(), cx);
                            this.lang_pick_open = false;
                            cx.notify();
                        },
                        |this: &mut Self, _w: &mut Window, cx: &mut Context<Self>| {
                            this.lang_pick_open = false;
                            cx.notify();
                        },
                        cx,
                    ),
                )),
        );

        // --- Updates card
        let upd_widget: gpui::AnyElement = match &self.upd {
            UpdateState::Idle => btn_secondary_ic("upd-check", &t(&lang, "settings.check"), "RefreshCw")
                .on_click(cx.listener(|this, _, _, cx| this.check_updates(cx)))
                .into_any_element(),
            UpdateState::Checking => div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.))
                .text_sm()
                .text_color(rgb(TEXT_MUTED))
                .child(icon("Loader", 13, TEXT_MUTED))
                .child(t(&lang, "settings.checking"))
                .into_any_element(),
            UpdateState::Available(version) => div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(accent))
                        .child(crate::i18n::t_with(
                            &lang,
                            "settings.update_available",
                            &[("version", version.as_str())],
                        )),
                )
                .child(
                    btn_secondary_ic("upd-install", &t(&lang, "settings.install"), "Download").on_click(
                        cx.listener(|this, _, _, cx| this.install_update(cx)),
                    ),
                )
                .into_any_element(),
            UpdateState::UpToDate => div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.))
                .text_sm()
                .text_color(rgb(SUCCESS))
                .child(icon("Check", 13, SUCCESS))
                .child(t(&lang, "settings.uptodate"))
                .into_any_element(),
            UpdateState::Downloading => div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.))
                .text_sm()
                .text_color(rgb(TEXT_MUTED))
                .child(icon("Download", 13, TEXT_MUTED))
                .child(t(&lang, "settings.downloading"))
                .into_any_element(),
            UpdateState::Error => div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .child(
                    div().text_sm().text_color(rgb(DANGER)).child(t(&lang, "settings.update_error")),
                )
                .child(
                    btn_secondary_ic("upd-check-again", &t(&lang, "settings.check_again"), "RefreshCw").on_click(
                        cx.listener(|this, _, _, cx| this.check_updates(cx)),
                    ),
                )
                .into_any_element(),
        };

        col = col.child(
            settings_card("Updates")
                .child(settings_row(
                    t(&lang, "settings.check_updates"),
                    t(&lang, "settings.check_updates_desc"),
                    None,
                    upd_widget,
                ))
                .child(settings_row(
                    "Current Version".to_string(),
                    env!("CARGO_PKG_VERSION").to_string(),
                    None,
                    icon("GitBranch", 14, TEXT_MUTED),
                )),
        );

        div()
            .id("scroll-settings")
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .p(px(20.))
            .overflow_y_scroll()
            .child(col)
    }

    // ------------------------------------------------------------------
    // Settings mutations
    // ------------------------------------------------------------------

    fn set_theme_color(&mut self, c: u32, cx: &mut Context<Self>) {
        self.accent = c;
        self.settings.theme_color = format!("#{:06x}", c);
        self.settings.save();
        self.flash("Saved".to_string(), cx);
    }

    /// Set the UI font size directly (popup-select path); clamped 12–20.
    fn set_font_size(&mut self, v: u32, cx: &mut Context<Self>) {
        let v = v.clamp(12, 20);
        if v != self.settings.font_size {
            self.settings.font_size = v;
            self.settings.save();
            self.flash("Saved".to_string(), cx);
        }
    }

    fn set_language(&mut self, code: &str, cx: &mut Context<Self>) {
        if self.settings.language != code {
            self.settings.language = code.to_string();
            self.settings.save();
            // update placeholders that carry language-specific strings
            let placeholder = t(code, "triggers.search");
            self.search.update(cx, |e, cx| {
                e.set_placeholder(&placeholder);
                cx.notify();
            });
            self.flash("Saved".to_string(), cx);
        }
    }

    fn on_ender_change(
        &mut self,
        entity: &Entity<LineEditor>,
        cx: &mut Context<Self>,
    ) {
        let text = entity.read(cx).text().to_string();
        let Some(ch) = text.chars().last() else { return };
        if self.settings.ender_char != ch.to_string() {
            self.settings.ender_char = ch.to_string();
            self.settings.save();
            self.expander.set_ender(ch);
            if text.chars().count() != 1 {
                let s = ch.to_string();
                entity.update(cx, |e, cx| {
                    e.set_text(&s);
                    cx.notify();
                });
            }
            self.flash("Saved".to_string(), cx);
        }
    }

    // ------------------------------------------------------------------
    // Trigger / var mutations (engine wiring)
    // ------------------------------------------------------------------

    fn toggle_trigger(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(t) = self.triggers.iter().find(|t| t.id == id) {
            let new_enabled = !t.enabled;
            self.manager
                .update_trigger(id.to_string(), None, None, None, None, Some(new_enabled), None)
                .ok();
            self.after_mutation(cx);
        }
    }

    fn delete_trigger(&mut self, id: &str, cx: &mut Context<Self>) {
        self.manager.delete_trigger(id.to_string()).ok();
        self.after_mutation(cx);
    }

    fn save_trigger_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.trigger_form.as_ref() else { return };
        let text = form.text.read(cx).text().trim().to_string();
        let replacement = form.replacement.read(cx).text().to_string();
        let category = form.category.read(cx).text().trim().to_string();
        let args_mode = form.args_mode;
        let vars = form.vars.clone();
        if text.is_empty() || replacement.trim().is_empty() {
            return;
        }
        match &form.id {
            Some(id) => {
                self.manager
                    .update_trigger(id.clone(), Some(text), Some(replacement), Some(category), Some(args_mode), None, Some(vars))
                    .ok();
            }
            None => {
                self.manager
                    .add_trigger(text, replacement, category, args_mode, vars)
                    .ok();
            }
        }
        self.trigger_form = None;
        self.after_mutation(cx);
    }

    fn preview_trigger_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.trigger_form.as_ref() else { return };
        let text = form.text.read(cx).text().trim().to_string();
        let replacement = form.replacement.read(cx).text().to_string();
        let category = form.category.read(cx).text().trim().to_string();
        if text.is_empty() || replacement.trim().is_empty() {
            return;
        }
        let temp = Trigger {
            id: String::new(),
            trigger_text: text,
            replacement,
            enabled: true,
            category,
            args_mode: form.args_mode,
            vars: form.vars.clone(),
            created_at: String::new(),
            updated_at: String::new(),
        };
        let resolved = self.manager.resolve_replacement_with_args(&temp, &[]);
        if let Some(f) = self.trigger_form.as_mut() {
            f.preview = Some(Ok(resolved));
        }
        cx.notify();
    }

    fn toggle_gvar(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(v) = self.gvars.iter().find(|v| v.id == id) {
            let new_enabled = !v.enabled;
            self.manager
                .update_global_var(id.to_string(), None, None, Some(new_enabled))
                .ok();
            self.after_mutation(cx);
        }
    }

    fn delete_gvar(&mut self, id: &str, cx: &mut Context<Self>) {
        self.manager.delete_global_var(id.to_string()).ok();
        self.after_mutation(cx);
    }

    fn save_gvar_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.gvar_form.as_ref() else { return };
        let name = form.name.read(cx).text().trim().to_string();
        let script_text = form.script.read(cx).text().to_string();
        if name.is_empty() {
            return;
        }
        match &form.id {
            Some(id) => {
                self.manager
                    .update_global_var(id.clone(), Some(name), Some(script_text), None)
                    .ok();
            }
            None => {
                self.manager.add_global_var(name, script_text).ok();
            }
        }
        self.gvar_form = None;
        self.after_mutation(cx);
    }

    fn preview_gvar_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.gvar_form.as_ref() else { return };
        let script_text = form.script.read(cx).text().to_string();
        let result = script::evaluate(&script_text, &HashMap::new());
        if let Some(f) = self.gvar_form.as_mut() {
            f.preview = Some(result);
        }
        cx.notify();
    }

    // ------------------------------------------------------------------
    // Packages mutations (engine wiring)
    // ------------------------------------------------------------------

    fn install_package(&mut self, id: &str, cx: &mut Context<Self>) {
        self.package_mgr.install_package(id.to_string()).ok();
        self.after_mutation(cx);
        let name = self
            .packages
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| id.to_string());
        self.flash(format!("Installed {}", name), cx);
    }

    fn uninstall_package(&mut self, id: &str, cx: &mut Context<Self>) {
        self.package_mgr.uninstall_package(id.to_string()).ok();
        self.after_mutation(cx);
    }

    // ------------------------------------------------------------------
    // Export / import
    // ------------------------------------------------------------------

    fn export_data(&mut self, cx: &mut Context<Self>) {
        let home = std::env::var_os("USERPROFILE")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        let rx = cx.prompt_for_new_path(&home, Some("trigr-export.json"));
        cx.spawn(async move |this, cx| {
            let picked = rx.await.ok().and_then(|r| r.ok()).flatten();
            this.update(cx, |this, cx| {
                let msg = match picked {
                    Some(path) => this.write_export(&path),
                    None => None,
                };
                if let Some(msg) = msg {
                    this.flash(msg, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn write_export(&self, path: &std::path::Path) -> Option<String> {
        let data = serde_json::json!({
            "version": env!("CARGO_PKG_VERSION"),
            "triggers": self.manager.get_triggers(),
            "global_vars": self.manager.get_global_vars(),
        });
        std::fs::write(path, serde_json::to_string_pretty(&data).ok()?)
            .ok()
            .map(|_| format!("Exported to {}", path.display()))
    }

    fn import_data(&mut self, cx: &mut Context<Self>) {
        let options = gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        };
        let rx = cx.prompt_for_paths(options);
        cx.spawn(async move |this, cx| {
            let picked = rx
                .await
                .ok()
                .and_then(|r| r.ok())
                .flatten()
                .and_then(|v| v.into_iter().next());
            this.update(cx, |this, cx| {
                let msg = picked.and_then(|path| this.read_import(&path));
                if let Some(msg) = msg {
                    this.after_mutation(cx);
                    this.flash(msg, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn read_import(&mut self, path: &std::path::Path) -> Option<String> {
        let content = std::fs::read_to_string(path).ok()?;
        let data: serde_json::Value = serde_json::from_str(&content).ok()?;
        let mut n_triggers = 0usize;
        let mut n_vars = 0usize;
        if let Some(vars) = data.get("global_vars").and_then(|v| v.as_array()) {
            for v in vars {
                let name = v.get("name")?.as_str()?.to_string();
                let script_text = v.get("script")?.as_str()?.to_string();
                if self.manager.add_global_var(name, script_text).is_ok() {
                    n_vars += 1;
                }
            }
        }
        if let Some(triggers) = data.get("triggers").and_then(|v| v.as_array()) {
            for t in triggers {
                let text = t.get("trigger_text")?.as_str()?.to_string();
                let repl = t.get("replacement")?.as_str()?.to_string();
                let cat = t
                    .get("category")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let args_mode = t
                    .get("args_mode")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let vars: Vec<TriggerVar> = t
                    .get("vars")
                    .and_then(|v| serde_json::from_value(v.clone()).ok())
                    .unwrap_or_default();
                if self
                    .manager
                    .add_trigger(text, repl, cat, args_mode, vars)
                    .is_ok()
                {
                    n_triggers += 1;
                }
            }
        }
        Some(format!(
            "Imported {} triggers, {} variables",
            n_triggers, n_vars
        ))
    }

    // ------------------------------------------------------------------
    // Updater
    // ------------------------------------------------------------------

    fn on_update_banner_clicked(&mut self, cx: &mut Context<Self>) {
        match self.upd {
            UpdateState::Available(_) => self.install_update(cx),
            UpdateState::Error => self.check_updates(cx),
            _ => {}
        }
    }

    fn check_updates(&mut self, cx: &mut Context<Self>) {
        self.upd = UpdateState::Checking;
        cx.notify();
        let task = cx
            .background_executor()
            .spawn(async move { updater::fetch_feed(UPDATER_ENDPOINT) });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            this.update(cx, |this, cx| {
                this.upd = match res {
                    Ok(feed) if updater::is_newer(&feed.version, env!("CARGO_PKG_VERSION")) => {
                        UpdateState::Available(feed.version.clone())
                    }
                    Ok(_) => UpdateState::UpToDate,
                    Err(_) => UpdateState::Error,
                };
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn install_update(&mut self, cx: &mut Context<Self>) {
        self.upd = UpdateState::Downloading;
        cx.notify();
        let task = cx
            .background_executor()
            .spawn(async move {
                updater::fetch_feed(UPDATER_ENDPOINT).and_then(|feed| {
                    updater::download_verified(&feed).and_then(|(_, bytes)| {
                        updater::apply_update(&bytes).map(|new_path| (new_path, ()))
                    })
                })
            });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            this.update(cx, |this, cx| {
                if let Ok((new_path, ())) = res {
                    let _ = std::process::Command::new(&new_path).spawn();
                    cx.quit();
                } else {
                    this.upd = UpdateState::Error;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}

// ----------------------------------------------------------------------
// Small render helpers
// ----------------------------------------------------------------------

impl Render for TrigrApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.render_frame(window, cx)
    }
}

fn settings_card(title: &str) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .mb(px(14.))
        .rounded(RADIUS_LG)
        .bg(rgb(BG_CARD))
        .border_1()
        .border_color(rgb(BORDER))
        .px(px(16.))
        .py(px(8.))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .py(px(8.))
                .text_sm()
                .child(title.to_string()),
        )
}

fn settings_row(title: String, desc: String, help: Option<String>, control: impl IntoElement) -> gpui::Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(24.))
        .py(px(12.))
        .border_b_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .min_w(px(200.))
                .child(div().text_sm().child(title))
                .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child(desc))
                .children(help.map(|h| {
                    div().mt(px(3.)).text_xs().text_color(rgb(TEXT_MUTED)).child(h)
                })),
        )
        .child(control)
}
