//! The trigr desktop UI — sidebar navigation + views, wired to trigr-engine.
//! Ported from the legacy Tauri React frontend (`legacy/src/**`) at design
//! parity: same layout (sidebar ~220px + content), same palette (variables.css,
//! violet #8b5cf6 accent), same i18n strings.

use crate::docs::{DOC_SECTIONS, QUICK_EXAMPLES};
use crate::i18n::t;
use crate::settings::AppSettings;
use crate::updater::{self, UPDATER_ENDPOINT};
use crate::widgets::{
    btn_ghost, btn_pill, btn_primary, btn_secondary, code_badge, edit_shell, hex_to_rgb,
    icon_btn, mix_over, toggle, BG_CARD, BG_HOVER, BG_INPUT, BG_PRIMARY, BG_SIDEBAR,
    BG_TERTIARY, BORDER, DANGER, DANGER_MUTED, LineEditor, RADIUS_LG, RADIUS_MD, RADIUS_SM,
    SUCCESS, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use gpui::{
    actions, div, prelude::*, px, rgb, rgba, Context, Entity, SharedString, Window,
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
            accent: hex_to_rgb(&settings.theme_color),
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
        icon: &'static str,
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
            .child(div().w(px(16.)).text_sm().text_color(rgb(icon_fg)).child(icon.to_string()));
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
            "✦",
            t(&lang, "sidebar.triggers"),
            self.view == View::Triggers,
            Some(self.triggers.len()),
            View::Triggers,
        );
        let nav_vars = self.nav_item(
            cx,
            "nav-vars",
            "#",
            t(&lang, "sidebar.variables"),
            self.view == View::GlobalVars,
            Some(self.gvars.len()),
            View::GlobalVars,
        );
        let nav_docs = self.nav_item(cx, "nav-docs", "ƒ", t(&lang, "sidebar.script"), self.view == View::ScriptLang, None, View::ScriptLang);
        let nav_runner = self.nav_item(cx, "nav-runner", ">_", t(&lang, "sidebar.scriptrunner"), self.view == View::ScriptRunner, None, View::ScriptRunner);
        let nav_pkgs = self.nav_item(cx, "nav-pkgs", "▣", t(&lang, "sidebar.packages"), self.view == View::Packages || self.view == View::PackageDetail, None, View::Packages);
        let nav_settings = self.nav_item(cx, "nav-settings", "⚙", t(&lang, "sidebar.settings"), self.view == View::Settings, None, View::Settings);

        // Update banner (legacy sidebar footer).
        let update_banner = match &self.upd {
            UpdateState::Available(_) => Some(("↥", "Update Available", accent)),
            UpdateState::Downloading => Some(("↓", "Downloading...", TEXT_MUTED)),
            UpdateState::Error => Some(("↺", "Update failed - try again", DANGER)),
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
                                div()
                                    .size(px(26.))
                                    .rounded(px(8.))
                                    .bg(rgb(mix_over(accent, 0.25, BG_SIDEBAR)))
                                    .text_color(rgb(accent))
                                    .text_sm()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child("✦"),
                            )
                            .when(!collapsed, |el| {
                                el.child(
                                    div().text_base().child("trigr"),
                                )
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
                                .text_color(rgb(TEXT_MUTED))
                                .text_sm()
                                .cursor_pointer()
                                .hover(|style| style.bg(rgb(BG_TERTIARY)))
                                .child("‹")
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
                    .child(glyph.to_string())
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
                        .child("↓")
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
                        .child("↑")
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
                    .child("›")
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

    fn view_header(&self, title: String, subtitle: String, actions: Option<impl IntoElement>) -> gpui::Div {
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
                    .child(div().text_xl().child(title))
                    .child(div().text_sm().text_color(rgb(TEXT_SECONDARY)).child(subtitle)),
            );
        if let Some(a) = actions {
            header = header.child(
                div().flex().flex_row().items_center().gap(px(8.)).child(a),
            );
        }
        header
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

        let new_btn = btn_primary("btn-new-trigger", &t(&lang, "triggers.new"), accent).on_click(
            cx.listener(|this, _, window, cx| this.open_trigger_form(None, window, cx)),
        );

        let mut col = div()
            .flex()
            .flex_col()
            .child(self.view_header(t(&lang, "triggers.title"), t(&lang, "triggers.subtitle"), Some(new_btn)));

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
                .child(edit_shell(self.search.clone(), search_focused, accent)),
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
                        .child(if is_collapsed { "▸".to_string() } else { "▾".to_string() })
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
                    .child("●")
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
                        icon_btn(SharedString::from(format!("ed-{}", id)), "✎", TEXT_SECONDARY, false)
                            .on_click(cx.listener({
                                let id = id.clone();
                                move |this, _, window, cx| this.open_trigger_form(Some(id.clone()), window, cx)
                            })),
                    )
                    .child(
                        icon_btn(SharedString::from(format!("del-{}", id)), "✕", DANGER, true).on_click(
                            cx.listener({
                                let id = id.clone();
                                move |this, _, _, cx| this.delete_trigger(&id, cx)
                            }),
                        ),
                    ),
            )
            .child(
                div()
                    .mt(px(6.))
                    .text_sm()
                    .text_color(rgb(TEXT_SECONDARY))
                    .truncate()
                    .child(t.replacement.clone()),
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

        // existing categories as quick-chips (subset of the legacy dropdown)
        let cat_q = form.category.read(cx).text().trim().to_lowercase();
        let chips: Vec<String> = {
            let mut out = Vec::new();
            for t in &self.triggers {
                if !t.category.is_empty()
                    && !out.contains(&t.category)
                    && (cat_q.is_empty() || t.category.to_lowercase().contains(&cat_q))
                {
                    out.push(t.category.clone());
                }
                if out.len() >= 8 {
                    break;
                }
            }
            out
        };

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
                        icon_btn("form-close", "✕", TEXT_MUTED, false).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.trigger_form = None;
                                cx.notify();
                            },
                        )),
                    ),
            )
            // fields row
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap(px(6.))
                            .child(field_label(t(&lang, "trigger.text")))
                            .child(edit_shell(form.text.clone(), text_focused, accent)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap(px(6.))
                            .child(field_label(t(&lang, "trigger.category")))
                            .child(edit_shell(form.category.clone(), cat_focused, accent)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(6.))
                    .flex_wrap()
                    .mt(px(8.))
                    .children(chips.into_iter().map(move |c| {
                        let id = SharedString::from(format!("chip-{}", c));
                        div()
                            .id(id)
                            .px(px(7.))
                            .py(px(2.))
                            .rounded(RADIUS_SM)
                            .text_sm()
                            .bg(rgb(mix_over(accent, 0.12, BG_CARD)))
                            .text_color(rgb(accent))
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(mix_over(accent, 0.25, BG_CARD))))
                            .child(c.clone())
                            .on_click(cx.listener({
                                let c = c.clone();
                                move |this, _, _, cx| {
                                    if let Some(f) = this.trigger_form.as_ref() {
                                        let text = c.clone();
                                        f.category.update(cx, |e, cx| {
                                            e.set_text(&text);
                                            cx.notify();
                                        });
                                    }
                                }
                            }))
                    })),
            )
            // replacement
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .mt(px(10.))
                    .child(field_label(t(&lang, "trigger.replacement")))
                    .child(edit_shell(form.replacement.clone(), repl_focused, accent)),
            )
            // per-trigger vars editor (task addition over legacy pass-through)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .mt(px(12.))
                    .child(div().text_sm().child("Variables"))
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
                                icon_btn(SharedString::from(format!("var-del-{}", i)), "✕", DANGER, true)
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
                                    .child(
                                        div()
                                            .text_sm()
                                            .child(t(&lang, "trigger.args_mode")),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(TEXT_MUTED))
                                            .child(format!(
                                                "{} {}",
                                                t(&lang, "trigger.args_desc"),
                                                this_ender(self)
                                            )),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                btn_secondary("form-preview", &t(&lang, "trigger.preview")).on_click(
                                    cx.listener(|this, _, _, cx| this.preview_trigger_form(cx)),
                                ),
                            )
                            .child(
                                btn_primary("form-save", &save_label, accent).on_click(cx.listener(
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

    // ------------------------------------------------------------------
    // Global vars view
    // ------------------------------------------------------------------

    fn view_global_vars(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.settings.language.clone();
        let accent = self.accent;

        let new_btn = btn_primary("btn-new-gvar", &t(&lang, "variables.new"), accent).on_click(
            cx.listener(|this, _, window, cx| this.open_gvar_form(None, window, cx)),
        );

        let mut col = div()
            .flex()
            .flex_col()
            .child(self.view_header(
                t(&lang, "variables.title"),
                t(&lang, "variables.subtitle"),
                Some(new_btn),
            ));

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
                                    icon_btn(SharedString::from(format!("gved-{}", id)), "✎", TEXT_SECONDARY, false)
                                        .on_click(cx.listener({
                                            let id = id.clone();
                                            move |this, _, window, cx| this.open_gvar_form(Some(id.clone()), window, cx)
                                        })),
                                )
                                .child(
                                    icon_btn(SharedString::from(format!("gvdel-{}", id)), "✕", DANGER, true).on_click(
                                        cx.listener({
                                            let id = id.clone();
                                            move |this, _, _, cx| this.delete_gvar(&id, cx)
                                        }),
                                    ),
                                ),
                        )
                        .child(
                            div()
                                .mt(px(6.))
                                .text_sm()
                                .text_color(rgb(TEXT_SECONDARY))
                                .truncate()
                                .child(v.script.clone()),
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
                        icon_btn("gform-close", "✕", TEXT_MUTED, false).on_click(cx.listener(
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
                    .gap(px(6.))
                    .child(field_label(t(&lang, "variables.name")))
                    .child(edit_shell(form.name.clone(), name_focused, accent)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .mt(px(10.))
                    .child(field_label(t(&lang, "variables.script")))
                    .child(edit_shell(form.script.clone(), script_focused, accent)),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .mt(px(14.))
                    .child(
                        btn_secondary("gform-preview", &t(&lang, "variable.preview"))
                            .on_click(cx.listener(|this, _, _, cx| this.preview_gvar_form(cx))),
                    )
                    .child(
                        btn_primary("gform-save", &save_label, accent)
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
            None::<gpui::Div>,
        ));

        let search_focused = self.search.read(cx).is_focused(window);
        col = col.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .mb(px(14.))
                .child(edit_shell(self.search.clone(), search_focused, accent)),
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
                                .text_color(rgb(accent))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child("▣"),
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
                                    btn_ghost(SharedString::from(format!("pkgview-{}", pid)), &t(&lang, "packages.view"))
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
                                        btn_pill(SharedString::from(format!("pkgun-{}", pid)), &t(&lang, "packages.uninstall"), accent, true)
                                            .on_click(cx.listener({
                                                let pid = pid.clone();
                                                move |this, _, _, cx| this.uninstall_package(&pid, cx)
                                            }))
                                            .into_any_element()
                                    } else {
                                        btn_pill(SharedString::from(format!("pkgin-{}", pid)), &t(&lang, "packages.install"), accent, false)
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
                Some(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            btn_ghost("pkg-back", &t(&lang, "packages.back")).on_click(cx.listener(
                                |this, _, _, cx| this.set_view(View::Packages, cx),
                            )),
                        )
                        .child(if installed {
                            btn_pill("pkgdetail-un", &t(&lang, "packages.uninstall"), accent, true)
                                .on_click(cx.listener({
                                    let pid = pid.clone();
                                    move |this, _, _, cx| this.uninstall_package(&pid, cx)
                                }))
                                .into_any_element()
                        } else {
                            btn_pill("pkgdetail-in", &t(&lang, "packages.install"), accent, false)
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
                    .child(div().text_sm().text_color(rgb(TEXT_MUTED)).child("→"))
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
        let col = div().flex().flex_col().child(self.view_header(
            t(&lang, "script.title"),
            t(&lang, "script.subtitle"),
            Some(btn_secondary("docs-runner", &t(&lang, "sidebar.scriptrunner")).on_click(
                cx.listener(|this, _, _, cx| this.set_view(View::ScriptRunner, cx)),
            )),
        ));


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

        let run_btn = btn_primary("runner-run", "Run", accent).on_click(cx.listener(
            |this, _ev, window, cx| {
                TrigrApp::run(this, &RunScript, window, cx);
            },
        ));
        let docs_btn = btn_secondary("runner-docs", "Docs").on_click(cx.listener(|this, _, _, cx| {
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
                    Some(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
                            .child(run_btn)
                            .child(docs_btn),
                    ),
                ),
            );

        // quick examples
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
                        .child(name.to_string())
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
                        btn_secondary("arg-add", "+ Add").on_click(cx.listener(|this, _, _, cx| {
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
                        icon_btn(SharedString::from(format!("arg-del-{}", i)), "✕", TEXT_MUTED, false)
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
            let (label, body, color, mark) = match out {
                Ok(v) => ("Output", v.clone(), TEXT_PRIMARY, "▸"),
                Err(e) => ("Error", e.clone(), DANGER, "✗"),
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
                                    btn_ghost("copy-output", "Copy result")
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
                                    btn_ghost("clear-output", "Clear")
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
                            .child(mark.to_string())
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
                            .child(if self.recents_open { "▾" } else { "▸" })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.recents_open = !this.recents_open;
                                cx.notify();
                            })),
                    )
                    .child(div().text_sm().child("Recent Scripts"))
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
                None::<gpui::Div>,
            ),
        );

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
                        .child("✓")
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
                    .rounded(RADIUS_SM)
                    .bg(rgb(c))
                    .border_1()
                    .border_color(rgb(if is_current { TEXT_PRIMARY } else { BORDER }))
                    .cursor_pointer()
                    .hover(|style| style.border_color(rgb(TEXT_PRIMARY)))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_theme_color(c, cx))),
            );
        }
        col = col.child(
            settings_card("Appearance").child(
                settings_row(
                    t(&lang, "settings.theme_color"),
                    t(&lang, "settings.theme_color_desc"),
                    swatches,
                ),
            )
            .child(settings_row(
                t(&lang, "settings.font_size"),
                t(&lang, "settings.font_size_desc"),
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        icon_btn("font-minus", "−", TEXT_SECONDARY, false).on_click(cx.listener(
                            |this, _, _, cx| this.step_font_size(-1, cx),
                        )),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(TEXT_PRIMARY))
                            .w(px(44.))
                            .text_center()
                            .child(format!("{}", self.settings.font_size)),
                    )
                    .child(
                        icon_btn("font-plus", "+", TEXT_SECONDARY, false).on_click(cx.listener(
                            |this, _, _, cx| this.step_font_size(1, cx),
                        )),
                    )
                    .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child("px")),
            )),
        );

        // --- Behavior card
        col = col.child(
            settings_card("Behavior").child(settings_row(
                t(&lang, "settings.ender_char"),
                t(&lang, "settings.ender_char_desc"),
                edit_shell(self.ender_edit.clone(), ender_focused, accent).max_w(px(72.)),
            ))
            .child(settings_row(
                t(&lang, "settings.language"),
                t(&lang, "settings.language_desc"),
                div().flex().flex_row().items_center().gap(px(4.)).children(
                    crate::i18n::LANGUAGES
                        .iter()
                        .map(|(code, label)| {
                            let active = self.settings.language == *code;
                            div()
                                .id(SharedString::from(format!("lang-{}", code)))
                                .px(px(12.))
                                .py(px(6.))
                                .rounded(RADIUS_SM)
                                .text_sm()
                                .bg(rgb(if active { accent } else { BG_TERTIARY }))
                                .text_color(rgb(if active { 0xffffff } else { TEXT_SECONDARY }))
                                .cursor_pointer()
                                .hover(|style| style.text_color(rgb(TEXT_PRIMARY)))
                                .child(label.to_string())
                                .on_click(cx.listener({
                                    let code = code.to_string();
                                    move |this, _, _, cx| this.set_language(&code, cx)
                                }))
                        }),
                ),
            )),
        );

        // --- Updates card
        let upd_widget: gpui::AnyElement = match &self.upd {
            UpdateState::Idle => btn_secondary("upd-check", &t(&lang, "settings.check"))
                .on_click(cx.listener(|this, _, _, cx| this.check_updates(cx)))
                .into_any_element(),
            UpdateState::Checking => div()
                .text_sm()
                .text_color(rgb(TEXT_MUTED))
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
                    btn_secondary("upd-install", &t(&lang, "settings.install")).on_click(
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
                .child("✓")
                .child(t(&lang, "settings.uptodate"))
                .into_any_element(),
            UpdateState::Downloading => div()
                .text_sm()
                .text_color(rgb(TEXT_MUTED))
                .child(t(&lang, "settings.downloading"))
                .into_any_element(),
            UpdateState::Error => div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(DANGER))
                        .child(t(&lang, "settings.update_error")),
                )
                .child(
                    btn_secondary("upd-check-again", &t(&lang, "settings.check_again")).on_click(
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
                    upd_widget,
                ))
                .child(settings_row(
                    "Current Version".to_string(),
                    env!("CARGO_PKG_VERSION").to_string(),
                    div().child(""),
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

    fn step_font_size(&mut self, dir: i32, cx: &mut Context<Self>) {
        let v = (self.settings.font_size as i32 + dir).clamp(12, 20) as u32;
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

fn this_ender(app: &TrigrApp) -> String {
    format!("'{}'", app.settings.ender_char)
}

impl Render for TrigrApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.render_frame(window, cx)
    }
}

fn field_label(text: String) -> gpui::Div {
    div().text_xs().text_color(rgb(TEXT_MUTED)).child(text)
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

fn settings_row(title: String, desc: String, control: impl IntoElement) -> gpui::Div {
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
                .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child(desc)),
        )
        .child(control)
}
