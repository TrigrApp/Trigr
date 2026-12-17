use crate::launcher::{RecordOutcome, launcher_combo_chips};
use crate::docs::{CODE_TEXT, DOC_SECTIONS, QUICK_EXAMPLES, trill_spans};
use crate::i18n::{t, t_with};
use crate::images::{copy_image_file, image_mime, save_image_bytes};
use crate::integrate::{self, ShortcutSite};
use crate::rules_view::RulesView;
use crate::settings::AppSettings;
use crate::stats_view::StatsView;
use crate::tray;
use crate::trainer_view::TrainerView;
use crate::updater::{self, UPDATER_ENDPOINT};
use crate::widgets::{
    anchor_tracker, btn_ghost, btn_ghost_ic, btn_pill_ic, btn_primary_ic, btn_secondary,
    btn_secondary_ic, category_combo, circular_badge, code_badge, contain_scroll, content_scroll,
    edit_shell, enter_row, fade_in, field_help, field_label, filter_app_rows, fuzzy_search_categories,
    icon, icon_btn_svg, mix_over, on_accent, page_root, parse_hex_color, popup_select, pulse,
    rotating_icon, search_shell, spinner, toggle, AnchorTracker, AppRow, app_picker, BadgeTone,
    CategorySuggestion, SelectOption, BG_CARD, BG_HOVER, BG_INPUT, BG_PRIMARY,
    BG_SIDEBAR, BG_TERTIARY, BORDER, CODE_BG, CODE_FONT, DANGER, DANGER_MUTED, GAP_BLOCK,
    GAP_CONTROL, GAP_FIELD, GAP_HEADER, GAP_LIST, GAP_SECTION, LineEditor, PAD_CARD_X,
    PAD_CARD_Y, PAD_FORM, PAD_PANEL_X, PAD_PANEL_Y, RADIUS_LG, RADIUS_MD, RADIUS_PILL,
    RADIUS_SM, SPRING_MOVE, SUCCESS, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use gpui::{
    actions, div, ease_out_quint, img, prelude::*, px, rgb, rgba, Animation, AnimationExt, App,
    Context, ElementId, Entity, HighlightStyle, Keystroke, MouseButton, SharedString,
    SpringAnimation, StyledText, Window,
};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};
use trigr_engine::{
    package::Package, script, Expander, GlobalVar, PackageManager, RuleManager, Trigger,
    TriggerManager, TriggerVar, list_running_apps,
};

actions!(runner, [RunScript]);
actions!(trigr, [AddQuietApp, QuietPickClose, QuietPickConfirm]);

const SIDEBAR_W: f32 = 220.0;
const SIDEBAR_W_COLLAPSED: f32 = 64.0;
const DEFAULT_ENDER: &str = "!";
const RAIL_MX: f32 = 8.0;
const RAIL_ITEM_W: f32 = SIDEBAR_W_COLLAPSED - 2.0 * RAIL_MX;
const RAIL_ICON_W: f32 = 16.0;

const SWATCHES: [u32; 10] = [
    0x8b5cf6, 0xa78bfa, 0x6366f1, 0x3b82f6, 0x06b6d4, 0x10b981, 0x22c55e, 0xf59e0b, 0xf97316,
    0xef4444,
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Triggers,
    GlobalVars,
    Rules,
    Trainer,
    Stats,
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
    Available(String),
    Downloading,
    Error,
}

struct Flash {
    msg: String,
    at: Instant,
}

enum RecordResult {
    Accept(u32),
    Cancelled,
    None,
}

struct HotkeyRecording {
    _sub: gpui::Subscription,
}

struct HotkeyNotice {
    text: String,
    danger: bool,
    at: Instant,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TriggerMode {
    Text,
    Script,
    Image,
}

struct TriggerFormState {
    id: Option<String>,
    text: Entity<LineEditor>,
    replacement: Entity<LineEditor>,
    category: Entity<LineEditor>,
    mode: TriggerMode,
    vars: Vec<TriggerVar>,
    var_name: Entity<LineEditor>,
    var_script: Entity<LineEditor>,
    image_path: Entity<LineEditor>,
    mode_open: bool,
    mode_anchor: AnchorTracker,
    pending_image: Option<(Vec<u8>, &'static str)>,
    image_message: Option<Result<String, String>>,
    preview: Option<Result<String, String>>,
}

fn mode_value(mode: TriggerMode) -> &'static str {
    match mode {
        TriggerMode::Text => "text",
        TriggerMode::Script => "script",
        TriggerMode::Image => "image",
    }
}

fn mode_label_key(mode: TriggerMode) -> &'static str {
    match mode {
        TriggerMode::Text => "trigger.mode_text",
        TriggerMode::Script => "trigger.mode_script",
        TriggerMode::Image => "trigger.mode_image",
    }
}

fn mode_of_trigger(t: &Trigger) -> TriggerMode {
    if t.image
        .as_ref()
        .map(|path| !path.trim().is_empty())
        .unwrap_or(false)
    {
        TriggerMode::Image
    } else if t.args_mode {
        TriggerMode::Script
    } else {
        TriggerMode::Text
    }
}

fn mode_options(lang: &str) -> Vec<SelectOption> {
    vec![
        SelectOption {
            value: "text".into(),
            label: t(lang, "trigger.mode_text"),
            icon: Some("Type"),
            desc: Some(t(lang, "trigger.mode_text_desc")),
        },
        SelectOption {
            value: "script".into(),
            label: t(lang, "trigger.mode_script"),
            icon: Some("Code"),
            desc: Some(t(lang, "trigger.mode_script_desc")),
        },
        SelectOption {
            value: "image".into(),
            label: t(lang, "trigger.mode_image"),
            icon: Some("Image"),
            desc: Some(t(lang, "trigger.mode_image_desc")),
        },
    ]
}

fn form_image_message(form: &TriggerFormState, _lang: &str) -> Option<gpui::AnyElement> {
    let message = form.image_message.as_ref()?;
    let (text, color) = match message {
        Ok(text) => (text.clone(), SUCCESS),
        Err(text) => (text.clone(), DANGER),
    };
    Some(
        div()
            .text_xs()
            .text_color(rgb(color))
            .child(text)
            .into_any_element(),
    )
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
    shortcuts: integrate::IntegrationStatus,
    accent: u32,
    view: View,
    collapsed: bool,
    triggers: Vec<Trigger>,
    gvars: Vec<GlobalVar>,
    rules_view: Entity<RulesView>,
    trainer_view: Entity<TrainerView>,
    stats_view: Entity<StatsView>,
    packages: Vec<Package>,
    installed: Vec<String>,
    pkg_flash: Option<(String, bool, Instant)>,
    collapsed_cats: HashSet<String>,
    search: Entity<LineEditor>,
    ender_edit: Entity<LineEditor>,
    quiet_input: Entity<LineEditor>,
    trigger_form: Option<TriggerFormState>,
    gvar_form: Option<GVarFormState>,
    detail: Option<Package>,
    code: Entity<LineEditor>,
    arg_edits: Vec<Entity<LineEditor>>,
    run_out: Option<Result<String, String>>,
    recents: Vec<String>,
    recents_open: bool,
    upd: UpdateState,
    upd_checked: bool,
    flash_seq: usize,
    flash: Option<Flash>,
    show_help: bool,
    cat_pick_open: bool,
    lang_pick_open: bool,
    font_pick_open: bool,
    font_pick_anchor: AnchorTracker,
    lang_pick_anchor: AnchorTracker,
    cat_combo_anchor: AnchorTracker,
    quiet_pick_open: bool,
    quiet_pick_anchor: AnchorTracker,
    quiet_pick_rows: Vec<AppRow>,
    quiet_pick_hidden: usize,
    quiet_pick_filter: Entity<LineEditor>,
    quiet_pick_filter_focus: bool,
    hotkey_focus: gpui::FocusHandle,
    hotkey_rec: Option<HotkeyRecording>,
    hotkey_notice: Option<HotkeyNotice>,
}

impl TrigrApp {
    pub fn build(
        cx: &mut Context<Self>,
        manager: TriggerManager,
        package_mgr: PackageManager,
        rule_mgr: RuleManager,
        expander: Arc<Expander>,
        settings: AppSettings,
    ) -> Self {
        let lang = settings.language.clone();

        let rules_view = cx.new(|_| {
            RulesView::build(
                rule_mgr,
                Arc::clone(&expander),
                &lang,
                parse_hex_color(&settings.theme_color),
                &settings.ender_char,
            )
        });

        let trainer_view = cx.new(|cx| {
            TrainerView::build(
                manager.clone(),
                &lang,
                parse_hex_color(&settings.theme_color),
                &settings.ender_char,
                settings.best_streak,
                cx,
            )
        });
        let stats_view = cx.new(|_| {
            StatsView::build(
                &lang,
                parse_hex_color(&settings.theme_color),
            )
        });

        let search = LineEditor::entity(
            false,
            &t(&lang, "triggers.search"),
            "",
            1,
            cx,
        );
        let ender_edit = LineEditor::entity(false, &settings.ender_char.clone(), &settings.ender_char, 1, cx);
        let quiet_input = LineEditor::entity(false, &t(&lang, "settings.quiet_placeholder"), "", 1, cx);
        let quiet_pick_filter = LineEditor::entity(
            false,
            &t(&lang, "settings.quiet_pick_search"),
            "",
            1,
            cx,
        );
        let code = LineEditor::entity(true, "", "", 6, cx);
        // Script Runner's code input is the only Trill-highlighted editor;
        // trigger-form and other fields stay plain.
        code.update(cx, |ed, _| ed.trill_highlight = true);
        let arg_edits = vec![LineEditor::entity(false, "arg[0]", "", 1, cx)];

        let mut app = Self {
            manager,
            package_mgr,
            expander,
            settings: settings.clone(),
            shortcuts: integrate::current_status(),
            accent: parse_hex_color(&settings.theme_color),
            view: View::Triggers,
            collapsed: false,
            triggers: vec![],
            gvars: vec![],
            rules_view,
            trainer_view,
            stats_view,
            packages: vec![],
            installed: vec![],
            pkg_flash: None,
            collapsed_cats: HashSet::new(),
            search,
            ender_edit,
            quiet_input,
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
            flash_seq: 0,
            flash: None,
            show_help: false,
            cat_pick_open: false,
            lang_pick_open: false,
            font_pick_open: false,
            font_pick_anchor: anchor_tracker(),
            lang_pick_anchor: anchor_tracker(),
            cat_combo_anchor: anchor_tracker(),
            quiet_pick_open: false,
            quiet_pick_anchor: anchor_tracker(),
            quiet_pick_rows: vec![],
            quiet_pick_hidden: 0,
            quiet_pick_filter,
            quiet_pick_filter_focus: false,
            hotkey_focus: cx.focus_handle(),
            hotkey_rec: None,
            hotkey_notice: None,
        };
        app.reload_data();

        cx.observe(&app.search, |_, _, cx| cx.notify()).detach();
        cx.observe(&app.ender_edit, |this, e, cx| this.on_ender_change(&e, cx))
            .detach();
        cx.observe(&app.quiet_pick_filter, |_, _, cx| cx.notify())
            .detach();
        app
    }

    pub fn accent(&self) -> u32 {
        self.accent
    }

    fn start_hotkey_record(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.hotkey_rec.is_some() {
            return;
        }
        window.focus(&self.hotkey_focus, cx);
        self.hotkey_notice = None;
        let entity = cx.entity();
        let entity_id = entity.entity_id();
        let expander = Arc::clone(&self.expander);
        let sub = cx.intercept_keystrokes(move |event, window, app| {
            let stroke = event.keystroke.clone();
            match entity
                .update(app, |this, app| this.record_keystroke(&stroke, entity_id, app))
            {
                RecordResult::Accept(packed) => {
                    window.blur(app);
                    let expander = expander.clone();
                    let task = app
                        .background_executor()
                        .spawn(async move { expander.try_set_launcher_combo(packed) });
                    let entity = entity.clone();
                    app.spawn(async move |cx| {
                        let res = task.await;
                        entity.update(cx, |this, cx| this.finish_hotkey_swap(packed, res, cx));
                    })
                    .detach();
                }
                RecordResult::Cancelled => {
                    window.blur(app);
                }
                RecordResult::None => {}
            }
            app.notify(entity_id);
            app.stop_propagation();
        });
        self.hotkey_rec = Some(HotkeyRecording { _sub: sub });
        cx.notify();
    }

    fn record_keystroke(
        &mut self,
        stroke: &Keystroke,
        entity_id: gpui::EntityId,
        cx: &mut App,
    ) -> RecordResult {
        if self.hotkey_rec.is_none() {
            return RecordResult::None;
        }
        let modifiers = &stroke.modifiers;
        match crate::launcher::record_outcome(
            modifiers.control,
            modifiers.alt,
            modifiers.shift,
            modifiers.platform,
            &stroke.key,
        ) {
            RecordOutcome::Cancelled => {
                self.hotkey_rec = None;
                cx.notify(entity_id);
                RecordResult::Cancelled
            }
            RecordOutcome::Ignored => RecordResult::None,
            RecordOutcome::Combo(packed) => {
                self.hotkey_rec = None;
                cx.notify(entity_id);
                RecordResult::Accept(packed)
            }
        }
    }

    fn finish_hotkey_swap(&mut self, packed: u32, res: Option<bool>, cx: &mut Context<Self>) {
        let lang = self.settings.language.clone();
        match res {
            Some(true) => {
                let label = trigr_engine::launcher::launcher_combo_label(packed);
                if !label.is_empty() {
                    self.settings.launcher_hotkey = label.clone();
                    self.settings.save();
                }
                self.hotkey_notice = None;
                self.flash(
                    t_with(&lang, "settings.launcher_registered", &[("combo", &label)]),
                    cx,
                );
            }
            Some(false) => {
                self.hotkey_notice = Some(HotkeyNotice {
                    text: t(&lang, "settings.launcher_taken"),
                    danger: true,
                    at: Instant::now(),
                });
                cx.notify();
            }
            None => {
                self.hotkey_notice = Some(HotkeyNotice {
                    text: t(&lang, "settings.launcher_regfail"),
                    danger: true,
                    at: Instant::now(),
                });
                cx.notify();
            }
        }
        if self.hotkey_notice.is_some() {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(4200))
                    .await;
                this.update(cx, |this, cx| {
                    if let Some(notice) = this.hotkey_notice.as_ref()
                        && notice.at.elapsed() > Duration::from_millis(4000)
                    {
                        this.hotkey_notice = None;
                        cx.notify();
                    }
                })
                .ok();
            })
            .detach();
        }
    }

    fn cancel_hotkey_record(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.hotkey_rec.take().is_some() {
            window.blur(cx);
            cx.notify();
        }
    }


    fn reload_data(&mut self) {
        self.triggers = self.manager.get_triggers();
        self.gvars = self.manager.get_global_vars();
        self.packages = self.package_mgr.get_available_packages();
        self.installed = self.package_mgr.get_installed_packages();
    }

    fn after_mutation(&mut self, cx: &mut Context<Self>) {
        self.expander.refresh();
        self.reload_data();
        cx.notify();
    }

    fn set_view(&mut self, view: View, cx: &mut Context<Self>) {
        self.view = view;
        self.refresh_shortcuts(cx);
        self.trigger_form = None;
        self.gvar_form = None;
        if view == View::Rules {
            self.rules_view.update(cx, |v, _| {
                v.sync_view(&self.settings.language, self.accent, &self.settings.ender_char)
            });
        }
        if view == View::Trainer {
            self.trainer_view.update(cx, |v, _| {
                v.sync_view(&self.settings.language, self.accent, &self.settings.ender_char)
            });
        }
        if view == View::Stats {
            let names = self.stats_names(cx);
            self.stats_view.update(cx, |v, _| {
                v.refresh(&self.settings.language, self.accent, names)
            });
        }
        self.show_help = false;
        self.cat_pick_open = false;
        self.lang_pick_open = false;
        self.font_pick_open = false;
        if self.quiet_pick_open {
            self.quiet_pick_open = false;
            self.quiet_pick_filter_focus = false;
            self.quiet_pick_anchor = anchor_tracker();
            self.reset_quiet_filter(cx);
        }
        if view != View::PackageDetail {
            self.detail = None;
        }
        self.search.update(cx, |e, cx| {
            e.set_text("");
            cx.notify();
        });
        cx.notify();
    }

    fn stats_names(&self, cx: &Context<Self>) -> HashMap<String, String> {
        let mut names = HashMap::new();
        for trigger in self.manager.get_triggers() {
            names.insert(
                format!("t:{}", trigger.id),
                trigger.trigger_text.clone(),
            );
        }
        for package in self.package_mgr.get_available_packages() {
            for trigger in &package.triggers {
                names.insert(
                    format!("t:{}", trigger.id),
                    trigger.trigger_text.clone(),
                );
            }
        }
        for rule in self.rules_view.read(cx).rules_list() {
            names.insert(format!("r:{}", rule.id), rule.name.clone());
        }
        names
    }

    fn flash(&mut self, msg: String, cx: &mut Context<Self>) {
        self.flash_seq += 1;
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


    pub fn render_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_rem_size(px(self.settings.font_size as f32));

        if !self.upd_checked {
            self.upd_checked = true;
            self.check_updates(cx);
        }

        if self.quiet_pick_filter_focus && self.quiet_pick_open && self.view == View::Settings {
            self.quiet_pick_filter_focus = false;
            let fh = self.quiet_pick_filter.read(cx).handle();
            window.focus(&fh, cx);
        }

        let sidebar = self.render_sidebar(window, cx);
        let content = self.render_content(window, cx);

        div()
            .flex()
            .flex_row()
            .size_full()
            .bg(rgb(BG_PRIMARY))
            .text_color(rgb(TEXT_PRIMARY))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                if this.hotkey_rec.is_some() {
                    this.cancel_hotkey_record(window, cx);
                }
            }))
            .child(sidebar)
            .child(content)
    }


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
            .gap(px(if collapsed { 8. } else { 12. }))
            .px(if collapsed {
                px((RAIL_ITEM_W - RAIL_ICON_W) / 2.)
            } else {
                px(11.)
            })
            .py(px(9.))
            .rounded(RADIUS_SM)
            .bg(if active { rgb(bg) } else { rgba(((0) << 8) | 0) })
            .text_sm()
            .text_color(rgb(fg))
            .cursor_pointer()
            .hover(move |style| style.bg(rgb(hover_bg)))
            .child(div().w(px(16.)).flex().justify_center().child(icon(icon_name, 16, icon_fg)));
        if collapsed {
            if badge.is_some() {
                item = item.child(div().w(px(5.)).h(px(5.)).rounded_full().bg(rgb(accent)));
            }
        } else {
            item = item.child(
                div()
                    .flex_1()
                    .truncate()
                    .with_animation("lbl", fade_in(150), |el, delta| el.opacity(delta))
                    .child(label),
            );
            if let Some(n) = badge {
                let tone = if active {
                    crate::widgets::BadgeTone::Accent
                } else {
                    crate::widgets::BadgeTone::Muted
                };
                item = item.child(
                    circular_badge(n, tone, accent)
                        .with_animation("bdg", fade_in(150), |el, delta| el.opacity(delta)),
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
        let nav_rules = self.nav_item(
            cx,
            "nav-rules",
            "Wand2",
            t(&lang, "sidebar.rules"),
            self.view == View::Rules,
            Some(self.rules_view.read(cx).rules_count()),
            View::Rules,
        );
        let nav_trainer = self.nav_item(
            cx,
            "nav-trainer",
            "Target",
            t(&lang, "sidebar.trainer"),
            self.view == View::Trainer,
            None,
            View::Trainer,
        );
        let nav_stats = self.nav_item(
            cx,
            "nav-stats",
            "BarChart3",
            t(&lang, "sidebar.stats"),
            self.view == View::Stats,
            None,
            View::Stats,
        );
        let nav_docs = self.nav_item(cx, "nav-docs", "BookOpen", t(&lang, "sidebar.script"), self.view == View::ScriptLang, None, View::ScriptLang);
        let nav_runner = self.nav_item(cx, "nav-runner", "Terminal", t(&lang, "sidebar.scriptrunner"), self.view == View::ScriptRunner, None, View::ScriptRunner);
        let nav_pkgs = self.nav_item(cx, "nav-pkgs", "Package", t(&lang, "sidebar.packages"), self.view == View::Packages || self.view == View::PackageDetail, None, View::Packages);
        let nav_settings = self.nav_item(cx, "nav-settings", "Settings", t(&lang, "sidebar.settings"), self.view == View::Settings, None, View::Settings);

        let update_banner = match &self.upd {
            UpdateState::Available(_) => Some((1u64, "ArrowUpFromLine", "Update Available", accent)),
            UpdateState::Downloading => Some((2u64, "Loader", "Downloading...", TEXT_MUTED)),
            UpdateState::Error => Some((3u64, "RefreshCw", "Update failed - try again", DANGER)),
            _ => None,
        };

        let header = if collapsed {
            div()
                .flex()
                .flex_row()
                .pt(px(14.))
                .pb(px(10.))
                .child(
                    div()
                        .mx(px(RAIL_MX))
                        .w(px(RAIL_ITEM_W))
                        .h(px(28.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(img("logo.svg").size(px(28.)).flex_shrink_0()),
                )
        } else {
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
                            img("logo.svg")
                                .size(px(22.))
                                .flex_shrink_0(),
                        )
                        .child(
                            div()
                                .text_base()
                                .with_animation("brand-lbl", fade_in(150), |el, delta| {
                                    el.opacity(delta)
                                })
                                .child("trigr"),
                        ),
                )
                .child(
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
                        .child(rotating_icon(
                            "ChevronLeft",
                            14,
                            TEXT_MUTED,
                            180.,
                            collapsed,
                            ElementId::NamedInteger("sb-chev-head".into(), collapsed as u64),
                        ))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.collapsed = true;
                            cx.notify();
                        })),
                )
        };

        div()
            .flex()
            .flex_col()
            .bg(rgb(BG_SIDEBAR))
            .overflow_hidden()
            .h_full()
            .with_spring("sidebar-w", SpringAnimation::new(SPRING_MOVE).to(self.width()), |el, w| {
                el.w(w)
            })
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .mt(px(6.))
                    .px(px(8.))
                    .child(nav_trigger)
                    .child(nav_vars)
                    .child(nav_rules)
                    .child(nav_trainer)
                    .child(nav_stats)
                    .child(nav_docs)
                    .child(nav_runner)
                    .child(nav_pkgs)
                    .child(nav_settings),
            )
            .child(Self::render_sidebar_footer(self, update_banner, cx))
    }

    fn render_sidebar_footer(
        &self,
        update_banner: Option<(u64, &str, &str, u32)>,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let lang = self.settings.language.clone();
        let accent = self.accent;
        let collapsed = self.collapsed;
        let mut footer = div().flex().flex_col().gap(px(2.)).px(px(8.)).pb(px(10.)).mt_auto();
        if let Some((ix, glyph, label, color)) = update_banner {
            let banner = div()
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
                .child(if glyph == "Loader" {
                    spinner(14, color).into_any_element()
                } else {
                    icon(glyph, 14, color).into_any_element()
                })
                .when(!collapsed, |el| el.child(div().truncate().child(label.to_string())))
                .on_click(cx.listener(|this, _, _, cx| this.on_update_banner_clicked(cx)));
            footer = footer.child(
                banner.with_animation(
                    ElementId::NamedInteger("updbnr".into(), ix),
                    fade_in(150),
                    |el, delta| el.opacity(delta),
                ),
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
                        .on_click(cx.listener(|this, _, _, cx| this.export_data(cx)))
                        .with_animation("ftr-xp", fade_in(150), |el, delta| el.opacity(delta)),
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
                        .on_click(cx.listener(|this, _, _, cx| this.import_data(cx)))
                        .with_animation("ftr-im", fade_in(150), |el, delta| el.opacity(delta)),
                );
        }
        if collapsed {
            footer = footer.child(
                div()
                    .id("sidebar-expand")
                    .flex()
                    .items_center()
                    .justify_center()
                    .w_full()
                    .h(px(30.))
                    .rounded(RADIUS_SM)
                    .text_color(rgb(TEXT_MUTED))
                    .text_sm()
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(BG_TERTIARY)))
                    .child(rotating_icon(
                        "ChevronLeft",
                        14,
                        TEXT_MUTED,
                        180.,
                        true,
                        "sb-chev-foot",
                    ))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.collapsed = false;
                        cx.notify();
                    }))
                    .with_animation("ftr-xp-and", fade_in(150), |el, delta| el.opacity(delta)),
            );
        }
        footer
    }


    fn render_content(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let inner = match self.view {
            View::Triggers => self.view_triggers(window, cx).into_any_element(),
            View::GlobalVars => self.view_global_vars(window, cx).into_any_element(),
            View::Rules => self.rules_view.clone().into_any_element(),
            View::Trainer => self.trainer_view.clone().into_any_element(),
            View::Stats => self.stats_view.clone().into_any_element(),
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
            .child(
                div()
                    .flex()
                    .flex_col()
                    .size_full()
                    .with_animation(
                        ElementId::NamedInteger("view-fade".into(), self.view as u64),
                        fade_in(130),
                        |el, delta| el.opacity(delta),
                    )
                    .child(inner),
            )
    }

    fn view_header(
        &self,
        title: String,
        subtitle: String,
        ic: Option<&'static str>,
        actions: Option<impl IntoElement>,
    ) -> gpui::Div {
        div()
            .flex()
            .flex_row()
            .items_start()
            .justify_between()
            .mb(GAP_HEADER)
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
                            .min_w_0()
                            .gap(px(10.))
                            .children(ic.map(|ic| icon(ic, 18, self.accent)))
                            .child(div().text_xl().min_w_0().truncate().child(title)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(TEXT_SECONDARY))
                            .child(subtitle),
                    ),
            )
            .when_some(actions, |hdr, a| {
                hdr.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(GAP_CONTROL)
                        .child(a),
                )
            })
    }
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

    fn help_box(&self, lang: &str, key: &str) -> Option<gpui::AnimationElement<gpui::Div>> {
        if !self.show_help {
            return None;
        }
        Some(
            div()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(10.))
                .mb(GAP_SECTION)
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
                )
                .with_animation("help-slide", fade_in(160), |el, delta| {
                    el.opacity(delta).mt(px(-3. * (1.0 - delta)))
                }),
        )
    }

    fn empty_state(&self, ic: &str, title: String, hint: String) -> gpui::Div {
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .w_full()
            .py(px(48.))
            .child(
                div()
                    .w(px(48.))
                    .h(px(48.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(RADIUS_MD)
                    .bg(rgb(BG_TERTIARY))
                    .child(icon(ic, 20, TEXT_MUTED)),
            )
            .child(div().text_base().child(title))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(TEXT_MUTED))
                    .max_w(px(340.))
                    .child(hint),
            )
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
            .px(PAD_CARD_X)
            .py(PAD_CARD_Y)
    }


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

        let head = div()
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

        let mut body = div().flex().flex_col();

        if self.trigger_form.is_some() {
            body = body.child(self.render_trigger_form(window, cx));
        }

        let search_focused = self.search.read(cx).is_focused(window);
        body = body.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .mb(GAP_SECTION)
                .child(search_shell(self.search.clone(), search_focused, accent)),
        );

        if self.triggers.is_empty() {
            body = body.child(self.empty_state("Zap", t(&lang, "triggers.empty"), t(&lang, "triggers.empty_hint")));
        } else if filtered.is_empty() {
            body = body.child(self.empty_state("Search", "No matches".into(), "Try a different search term".into()));
        } else {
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
                let mut group = div().flex().flex_col().mb(GAP_LIST).child(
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
                        .child(rotating_icon(
                            "ChevronRight",
                            14,
                            TEXT_MUTED,
                            90.,
                            !is_collapsed,
                            ElementId::NamedInteger(
                                SharedString::from(format!("chev-{cat}")),
                                (!is_collapsed) as u64,
                            ),
                        ))
                        .child(div().child(cat.clone()))
                        .child(circular_badge(items.len(), BadgeTone::Muted, accent))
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
                    for (ti, t) in items.iter().enumerate() {
                        group = group.child(self.trigger_card(t, ti, cx));
                    }
                }
                body = body.child(group);
            }

            for (ti, t) in filtered.iter().filter(|t| t.category.is_empty()).enumerate() {
                body = body.child(self.trigger_card(t, ti, cx));
            }
        }

        page_root()
            .child(head)
            .child(content_scroll("scroll-triggers").child(body))
    }

    fn trigger_card(&self, t: &Trigger, idx: usize, cx: &Context<Self>) -> impl IntoElement {
        let accent = self.accent;
        let id = t.id.clone();
        let args_badge = if t.args_mode && t.image.is_none() {
            Some(
                div()
                    .flex()
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(4.))
                    .pl(px(6.))
                    .pr(px(9.))
                    .py(px(1.))
                    .rounded(RADIUS_PILL)
                    .text_xs()
                    .text_color(rgb(accent))
                    .bg(rgb(mix_over(accent, 0.15, BG_CARD)))
                    .child(icon("Workflow", 12, accent))
                    .child("args"),
            )
        } else {
            None
        };

        let image_source = t
            .image
            .as_ref()
            .map(|path| path.trim().to_string())
            .filter(|path| !path.is_empty());
        let image_chip_label = crate::i18n::t(&self.settings.language, "trigger.image_chip");
        let image_badge = image_source.as_ref().map(|_| {
            div()
                .flex()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .gap(px(4.))
                .pl(px(6.))
                .pr(px(9.))
                .py(px(1.))
                .rounded(RADIUS_PILL)
                .text_xs()
                .text_color(rgb(accent))
                .bg(rgb(mix_over(accent, 0.15, BG_CARD)))
                .child(icon("Image", 12, accent))
                .child(image_chip_label)
        });
        let image_preview = image_source
            .as_ref()
            .and_then(|path| {
                let file = std::path::PathBuf::from(path);
                file.is_file().then_some(file)
            })
            .map(|file| {
                div()
                    .flex_shrink_0()
                    .w(px(24.))
                    .h(px(24.))
                    .rounded(RADIUS_SM)
                    .overflow_hidden()
                    .child(img(file).size(px(24.)))
                    .into_any_element()
            });

        let card = self
            .card_base()
            .opacity(if t.enabled { 1.0 } else { 0.45 })
            .mb(GAP_LIST)
            .hover(move |style| style.border_color(rgb(mix_over(accent, 0.35, BORDER))))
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
                            .min_w_0()
                            .child(code_badge(t.trigger_text.clone(), accent))
                            .children(args_badge)
                            .children(image_badge),
                    )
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
                    .min_w_0()
                    .child(icon("ArrowRight", 12, TEXT_MUTED))
                    .children(image_preview)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_sm()
                            .text_color(rgb(TEXT_SECONDARY))
                            .truncate()
                            .child(
                                image_source
                                    .clone()
                                    .unwrap_or_else(|| t.replacement.clone()),
                            ),
                    ),
            );
        enter_row(card, idx, ElementId::NamedInteger("trow".into(), idx as u64))
    }


    fn open_trigger_form(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let tr = id.as_ref().and_then(|id| self.triggers.iter().find(|t| &t.id == id));
        let (text, replacement, category, mode, vars, image_path_value) = match tr {
            Some(t) => (
                t.trigger_text.clone(),
                t.replacement.clone(),
                t.category.clone(),
                mode_of_trigger(t),
                t.vars.clone(),
                t.image.clone().unwrap_or_default(),
            ),
            None => (
                String::new(),
                String::new(),
                String::new(),
                TriggerMode::Text,
                vec![],
                String::new(),
            ),
        };
        let trigger_text = LineEditor::entity(false, "e.g. ;email", &text, 1, cx);
        let replacement_ed = LineEditor::entity(true, "Use {{expression}} for inline Trill", &replacement, 3, cx);
        let category_ed = LineEditor::entity(false, "e.g. work, email", &category, 1, cx);
        let var_name = LineEditor::entity(false, "name", "", 1, cx);
        let var_script = LineEditor::entity(false, "e.g. date('%Y-%m-%d')", "", 1, cx);
        let image_path_ed = LineEditor::entity(
            false,
            r"C:\path\to\image.png",
            &image_path_value,
            1,
            cx,
        );
        self.trigger_form = Some(TriggerFormState {
            id,
            text: trigger_text.clone(),
            replacement: replacement_ed,
            category: category_ed.clone(),
            mode,
            vars,
            var_name,
            var_script,
            image_path: image_path_ed,
            mode_open: false,
            mode_anchor: anchor_tracker(),
            pending_image: None,
            image_message: None,
            preview: None,
        });
        cx.observe(&category_ed, |_, _, cx| cx.notify()).detach();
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

        let cat_selected = form.category.read(cx).text().trim().to_string();
        let cat_suggestions: Vec<CategorySuggestion> = {
            let mut counts: HashMap<String, usize> = HashMap::new();
            for tr in &self.triggers {
                if !tr.category.is_empty() {
                    *counts.entry(tr.category.clone()).or_default() += 1;
                }
            }
            let all: Vec<CategorySuggestion> = counts
                .into_iter()
                .map(|(name, count)| CategorySuggestion { name, count })
                .collect();
            fuzzy_search_categories(&all, &cat_selected, 3)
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
            .mb(GAP_SECTION)
            .rounded(RADIUS_LG)
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .p(PAD_FORM)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .mb(GAP_BLOCK)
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
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(GAP_FIELD)
                    .child(field_label(&lang, "trigger.text", "Zap"))
                    .child(edit_shell(cx, form.text.clone(), text_focused, accent, "tform-text"))
                    .children(field_help(&lang, "trigger.help.text")),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(GAP_FIELD)
                    .mt(GAP_BLOCK)
                    .child(field_label(&lang, "trigger.category", "Hash"))
                    .child(category_combo(
                        "cat-pick",
                        form.category.clone(),
                        cat_focused,
                        this_cat_open,
                        &self.cat_combo_anchor,
                        &cat_selected,
                        cat_suggestions,
                        t(&lang, "trigger.category_none").to_string(),
                        accent,
                        |this: &mut Self, _w: &mut Window, cx: &mut Context<Self>| {
                            if this.trigger_form.is_some() && !this.cat_pick_open {
                                this.cat_pick_open = true;
                                cx.notify();
                            }
                        },
                        |this: &mut Self, cat: &CategorySuggestion, _w: &mut Window, cx: &mut Context<Self>| {
                            if let Some(f) = this.trigger_form.as_ref() {
                                let name = cat.name.clone();
                                f.category.update(cx, |e, cx| {
                                    e.set_text(&name);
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
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(GAP_FIELD)
                    .mt(GAP_BLOCK)
                    .child(field_label(&lang, "trigger.mode", "Code"))
                    .child(popup_select(
                        "mode-pick",
                        t(&lang, mode_label_key(form.mode)),
                        None,
                        mode_options(&lang),
                        mode_value(form.mode),
                        form.mode_open,
                        px(160.),
                        &form.mode_anchor,
                        accent,
                        |this: &mut Self, _w: &mut Window, cx: &mut Context<Self>| {
                            if let Some(f) = this.trigger_form.as_mut() {
                                if !f.mode_open {
                                    f.mode_open = true;
                                    cx.notify();
                                }
                            }
                        },
                        |this: &mut Self, picked: &SelectOption, _w: &mut Window, cx: &mut Context<Self>| {
                            if let Some(f) = this.trigger_form.as_mut() {
                                f.mode = match picked.value.as_ref() {
                                    "script" => TriggerMode::Script,
                                    "image" => TriggerMode::Image,
                                    _ => TriggerMode::Text,
                                };
                                f.mode_open = false;
                                f.image_message = None;
                            }
                            cx.notify();
                        },
                        |this: &mut Self, _w: &mut Window, cx: &mut Context<Self>| {
                            if let Some(f) = this.trigger_form.as_mut() {
                                f.mode_open = false;
                            }
                            cx.notify();
                        },
                        cx,
                    )),
            )
            .when(form.mode != TriggerMode::Image, |section| {
                section.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(GAP_FIELD)
                        .mt(GAP_BLOCK)
                        .child(field_label(&lang, "trigger.replacement", "Code"))
                        .child(edit_shell(cx, form.replacement.clone(), repl_focused, accent, "tform-repl"))
                        .children(field_help(&lang, "trigger.help.replacement"))
                        .children(field_help(&lang, "trigger.help.stops"))
                        .children(field_help(&lang, "trigger.help.stops_end")),
                )
            })
            .when(form.mode == TriggerMode::Image, |section| {
                section.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(GAP_FIELD)
                        .mt(GAP_BLOCK)
                        .child(field_label(&lang, "trigger.image_path", "Image"))
                        .child(
                            btn_secondary_ic(
                                "btn-clip-image",
                                &t(&lang, "trigger.image_use_clipboard"),
                                "Copy",
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.capture_clipboard_image(cx)
                            })),
                        )
                        .children(form_image_message(form, &lang))
                        .child(edit_shell(cx, form.image_path.clone(), false, accent, "tform-image"))
                        .children(field_help(&lang, "trigger.image_help")),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .mt(GAP_BLOCK)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
                            .child(icon("Variable", 12, TEXT_MUTED))
                            .child(div().text_sm().child("Variables")),
                    )
                    .children(field_help(&lang, "trigger.help.vars"))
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
                            .child(
                                edit_shell(cx, form.var_name.clone(), false, accent, "tform-vname")
                                    .map_element(|el| el.max_w(px(160.))),
                            )
                            .child(edit_shell(cx, form.var_script.clone(), false, accent, "tform-vscript"))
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
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .mt(GAP_SECTION)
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
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .text_sm()
                                            .child(t(
                                                &lang,
                                                mode_label_key(form.mode),
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(TEXT_MUTED))
                                            .child(t(
                                                &lang,
                                                match form.mode {
                                                    TriggerMode::Text => "trigger.mode_text_desc",
                                                    TriggerMode::Script => "trigger.mode_script_desc",
                                                    TriggerMode::Image => "trigger.mode_image_desc",
                                                },
                                            )),
                                    )
                                    .when(form.mode == TriggerMode::Script, |el| {
                                        el.child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(mix_over(accent, 0.65, TEXT_PRIMARY)))
                                                .child(t_with(
                                                    &lang,
                                                    "trigger.args_hint",
                                                    &[("ender", &self.settings.ender_char)],
                                                )),
                                        )
                                    })
                                    .when(form.mode == TriggerMode::Script, |el| {
                                        el.children(field_help(&lang, "trigger.args_help"))
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
                            .when(form.mode != TriggerMode::Image, |row| {
                                row.child(
                                    btn_secondary_ic("form-preview", &t(&lang, "trigger.preview"), "Eye")
                                        .on_click(cx.listener(|this, _, _, cx| this.preview_trigger_form(cx))),
                                )
                            })
                            .child(
                                btn_primary_ic("form-save", &save_label, "Check", accent).on_click(cx.listener(
                                    |this, _, _, cx| this.save_trigger_form(cx),
                                )),
                            ),
                    ),
            );

        let mut out = div().flex().flex_col().child(
            panel.with_animation("form-fade", fade_in(160), |el, delta| el.opacity(delta)),
        );
        if let Some(preview) = &form.preview {
            let (label, body, color) = match preview {
                Ok(v) => (t(&lang, "trigger.preview"), v.clone(), TEXT_SECONDARY),
                Err(e) => ("Error".to_string(), e.clone(), DANGER),
            };
            out = out.child(
                div()
                    .flex()
                    .flex_col()
                    .mt(GAP_BLOCK)
                    .rounded(RADIUS_MD)
                    .bg(rgb(BG_INPUT))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .px(PAD_PANEL_X)
                    .py(PAD_PANEL_Y)
                    .with_animation("form-preview-fade", fade_in(150), |el, delta| {
                        el.opacity(delta)
                    })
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



    fn view_global_vars(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.settings.language.clone();
        let accent = self.accent;

        let new_btn = btn_primary_ic("btn-new-gvar", &t(&lang, "variables.new"), "Plus", accent).on_click(
            cx.listener(|this, _, window, cx| this.open_gvar_form(None, window, cx)),
        );

        let head = div()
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

        let mut body = div().flex().flex_col();

        if self.gvar_form.is_some() {
            body = body.child(self.render_gvar_form(window, cx));
        }

        if self.gvars.is_empty() {
            body = body.child(self.empty_state("Variable", t(&lang, "variables.empty"), t(&lang, "variables.empty_hint")));
        } else {
            for (gi, v) in self.gvars.iter().enumerate() {
                let id = v.id.clone();
                let card = self
                    .card_base()
                        .opacity(if v.enabled { 1.0 } else { 0.45 })
                        .mb(GAP_LIST)
                        .hover(move |style| style.border_color(rgb(mix_over(accent, 0.35, BORDER))))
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
                        )
                ;
                body = body.child(enter_row(
                    card,
                    gi,
                    ElementId::NamedInteger("gvrow".into(), gi as u64),
                ));
            }
        }

        page_root()
            .child(head)
            .child(content_scroll("scroll-gvars").child(body))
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
            .mb(GAP_SECTION)
            .rounded(RADIUS_LG)
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .p(PAD_FORM)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .mb(GAP_BLOCK)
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
                    .flex_row()
                    .gap(px(12.))
                    .items_start()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap(GAP_FIELD)
                            .child(field_label(&lang, "variables.name", "Braces"))
                            .child(edit_shell(cx, form.name.clone(), name_focused, accent, "gform-name")),
                    )
                    .child(div().flex_1()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(GAP_FIELD)
                    .mt(GAP_BLOCK)
                    .child(field_label(&lang, "variables.script", "Code"))
                    .child(edit_shell(cx, form.script.clone(), script_focused, accent, "gform-script"))
                    .children(field_help(&lang, "help.variables")),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(GAP_CONTROL)
                    .mt(GAP_SECTION)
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

        let mut out = div().flex().flex_col().child(
            panel.with_animation("gform-fade", fade_in(160), |el, delta| el.opacity(delta)),
        );
        if let Some(preview) = &form.preview {
            let (body, color) = match preview {
                Ok(v) => (v.clone(), TEXT_SECONDARY),
                Err(e) => (e.clone(), DANGER),
            };
            out = out.child(
                div()
                    .flex()
                    .flex_col()
                    .mt(GAP_BLOCK)
                    .rounded(RADIUS_MD)
                    .bg(rgb(BG_INPUT))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .px(PAD_PANEL_X)
                    .py(PAD_PANEL_Y)
                    .with_animation("gform-preview-fade", fade_in(150), |el, delta| {
                        el.opacity(delta)
                    })
                    .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child(t(&lang, "variable.preview")))
                    .child(div().mt(px(4.)).text_sm().text_color(rgb(color)).child(body)),
            );
        }
        out.into_any_element()
    }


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


        let body = div().flex().flex_col().child(self.view_header(
            t(&lang, "packages.title"),
            t(&lang, "packages.subtitle"),
            Some("Package"),
            Some(self.help_toggle(&lang, cx)),
        ))
        .children(self.help_box(&lang, "help.packages"));
        let head = body;

        let mut body = div().flex().flex_col();

        let search_focused = self.search.read(cx).is_focused(window);
        body = body.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .mb(GAP_SECTION)
                .child(search_shell(self.search.clone(), search_focused, accent)),
        );

        if filtered.is_empty() {
            body = body.child(self.empty_state("Package", "No packages found".into(), "Check back later for new packages".into()));
        } else {
            for (pi, p) in filtered.into_iter().enumerate() {
                let installed = self.is_installed(&p.id);
                let pid = p.id.clone();
                let triggers_word = t(&lang, "packages.triggers");
                let card = self
                    .card_base()
                        .flex_row()
                        .items_center()
                        .gap(px(12.))
                        .mb(GAP_LIST)
                        .hover(move |style| style.border_color(rgb(mix_over(accent, 0.35, BORDER))))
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
                                                .min_w_0()
                                                .truncate()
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
                                )
                                .children(self.pkg_flash_chip(&pid))
                        )
        ;
                body = body.child(enter_row(
                    card,
                    pi,
                    ElementId::NamedInteger("pkgrow".into(), pi as u64),
                ));
            }
        }

        page_root()
            .child(head)
            .child(content_scroll("scroll-packages").child(body))
    }

    fn view_package_detail(&self, _window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.settings.language.clone();
        let accent = self.accent;
        let Some(p) = self.detail.as_ref() else {
            return div().into_any_element();
        };
        let installed = self.is_installed(&p.id);
        let pid = p.id.clone();

        let head = div().flex().flex_col().child(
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

        let mut body = div().flex().flex_col().child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.))
                .mb(GAP_BLOCK)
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

        body = body.child(div().text_sm().mb(px(6.)).child("Triggers"));
        for (di, tr) in p.triggers.iter().enumerate() {
            let row = div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .px(PAD_PANEL_X)
                .py(px(8.))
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
                );
            body = body.child(enter_row(
                row,
                di,
                ElementId::NamedInteger("pdrow".into(), di as u64),
            ));
        }

        page_root().child(head).child(
            content_scroll("scroll-pkgdetail").child(body),
        )
        .into_any_element()
    }


    fn view_script_lang(&self, _window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.settings.language.clone();
        let head = div().flex().flex_col()
            .child(self.view_header(
                t(&lang, "script.title"),
                t(&lang, "script.subtitle"),
                Some("BookOpen"),
                Some(self.help_toggle(&lang, cx)),
            ))
            .children(self.help_box(&lang, "help.docs"));

        let mut sections = div().flex().flex_col().gap(GAP_BLOCK);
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
                .mt(GAP_BLOCK)
                .children(s.cards.iter().enumerate().map(|(ci, c)| {
                    let code_id = SharedString::from(format!(
                        "doc-{}-{ci}-code",
                        s.title.to_lowercase().replace(' ', "-")
                    ));
                    div()
                        .flex()
                        .flex_col()
                        .w(px(280.))
                        .max_w_full()
                        .rounded(RADIUS_MD)
                        .bg(rgb(BG_INPUT))
                        .border_1()
                        .border_color(rgb(BORDER))
                        .px(PAD_PANEL_X)
                        .py(PAD_PANEL_Y)
                        .gap(GAP_FIELD)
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
                                .id(code_id)
                                .max_w_full()
                                .overflow_x_scroll()
                                .rounded(RADIUS_SM)
                                .bg(rgb(CODE_BG))
                                .px(px(10.))
                                .py(px(8.))
                                .mt(px(2.))
                                .children(c.code.split('\n').map(|line| {
                                    let base = div()
                                        .whitespace_nowrap()
                                        .text_sm()
                                        .text_color(rgb(CODE_TEXT))
                                        .font_family(CODE_FONT);
                                    if line.is_empty() {
                                        return base.child(" ".to_string());
                                    }
                                    base.child(
                                        StyledText::new(line).with_highlights(
                                            trill_spans(line).into_iter().map(|s| {
                                                (
                                                    s.range(),
                                                    HighlightStyle {
                                                        color: Some(rgb(s.color).into()),
                                                        ..Default::default()
                                                    },
                                                )
                                            }),
                                        ),
                                    )
                                })),
                        )
                }));
            sec = sec.child(cards);
            sections = sections.child(sec);
        }

        page_root().child(head).child(
            content_scroll("scroll-docs").child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        btn_secondary_ic("docs-runner", &t(&lang, "sidebar.scriptrunner"), "Terminal").on_click(
                            cx.listener(|this, _, _, cx| this.set_view(View::ScriptRunner, cx)),
                        ),
                    )
                    .child(sections),
            ),
        )
    }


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

        let head = div()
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

        let mut body = div().flex().flex_col();

        body = body.child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(6.))
                .mb(GAP_BLOCK)
                .children(QUICK_EXAMPLES.iter().map(|(name, code)| {
                    div()
                        .id(SharedString::from(format!("quick-{}", name)))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.))
                        .pl(px(10.))
                        .pr(px(13.))
                        .py(px(5.))
                        .rounded(RADIUS_PILL)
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
                                .min_w_0()
                                .truncate()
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
            .px(PAD_PANEL_X)
            .py(PAD_PANEL_Y)
            .mb(GAP_BLOCK)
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
                    .child(edit_shell(cx, edit.clone(), focused, accent, SharedString::from(format!("arg-{i}"))))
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
        body = body.child(args_panel);

        body = body.child(
            div()
                .mb(GAP_BLOCK)
                .child(edit_shell(cx, self.code.clone(), code_focused, accent, "runner-code")),
        );

        if let Some(out) = &self.run_out {
            let (label, body_text, color) = match out {
                Ok(v) => ("Output", v.clone(), TEXT_PRIMARY),
                Err(e) => ("Error", e.clone(), DANGER),
            };
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .rounded(RADIUS_MD)
                    .bg(rgb(BG_INPUT))
                    .border_1()
                    .border_color(rgb(if out.is_ok() { BORDER } else { DANGER_MUTED }))
                    .px(PAD_PANEL_X)
                    .py(PAD_PANEL_Y)
                    .mb(GAP_BLOCK)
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
                                    .flex_1()
                                    .min_w_0()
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
                            .items_start()
                            .gap(px(8.))
                            .mt(px(4.))
                            .child(icon(
                                if out.is_ok() { "ArrowRight" } else { "X" },
                                13,
                                color,
                            ))
                            .child(contain_scroll(
                                div()
                                    .id("run-out-text")
                                    .flex_1()
                                    .min_w_0()
                                    .max_h(px(160.))
                                    .overflow_y_scroll()
                                    .text_sm()
                                    .text_color(rgb(color))
                                    .child(body_text),
                            )),
                    ),
            );
        }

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
                            .child(rotating_icon(
                                "ChevronRight",
                                12,
                                TEXT_MUTED,
                                90.,
                                self.recents_open,
                                "recents-chev",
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
                    .child(circular_badge(self.recents.len(), BadgeTone::Muted, accent))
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
            body = body.child(recent);
        }

        page_root().child(head).child(content_scroll("scroll-runner").child(body))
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
        self.recents.retain(|s| s != &source);
        self.recents.insert(0, source);
        self.recents.truncate(20);
        self.run_out = Some(result);
        cx.notify();
    }


    fn view_settings(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.settings.language.clone();
        let accent = self.accent;
        let ender_focused = self.ender_edit.read(cx).is_focused(window);

        let mut head = div().flex().flex_col().child(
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
                head = head.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.))
                        .text_xs()
                        .text_color(rgb(SUCCESS))
                        .mb(GAP_LIST)
                        .child(icon("Check", 13, SUCCESS))
                        .child(f.msg.clone())
                        .with_animation(
                            ElementId::NamedInteger("flash-fade".into(), self.flash_seq as u64),
                            fade_in(150),
                            |el, delta| el.opacity(delta),
                        ),
                );
            }
        }

        let mut body = div().flex().flex_col();

        body = body
            .children(self.setup_banner(&lang, accent, cx))
            .child(
                settings_card(&t(&lang, "settings.setup"))
                    .child(self.shortcut_row(ShortcutSite::StartMenu, &lang, accent, cx))
                    .child(self.shortcut_row(ShortcutSite::Desktop, &lang, accent, cx)),
            );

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
                    .cursor_pointer()
                    .hover(|style| style.border_color(rgb(TEXT_PRIMARY)))
                    .when(is_current, |el| el.child(icon("Check", 13, on_accent(c))))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_theme_color(c, cx)))
                    .with_animation(
                        ElementId::NamedInteger(
                            SharedString::from(format!("swring-{:06x}", c)),
                            is_current as u64,
                        ),
                        Animation::new(Duration::from_millis(150)).with_easing(ease_out_quint()),
                        move |el, delta| {
                            let t = if is_current { delta } else { 1.0 - delta };
                            el.border_color(rgb(mix_over(TEXT_PRIMARY, t, BORDER)))
                        },
                    ),
            );
        }

        let font_size = self.settings.font_size;
        let font_options = (12..=20u32)
            .map(|v| SelectOption {
                value: format!("{v}").into(),
                label: format!("{v} px"),
                icon: None,
                desc: None,
            })
            .collect::<Vec<_>>();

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

        body = body.child(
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
                        &self.font_pick_anchor,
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

        body = body.child(
            settings_card("Behavior")
                .child(settings_row(
                    t(&lang, "settings.ender_char"),
                    t(&lang, "settings.ender_char_desc"),
                    Some(t(&lang, "settings.ender_help")),
                    div()
                        .id("ender-ctl")
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .cursor_pointer()
                        .child(icon("Keyboard", 14, TEXT_MUTED))
                        .child(
                            edit_shell(cx, self.ender_edit.clone(), ender_focused, accent, "ender-shell")
                                .map_element(|el| el.max_w(px(72.))),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            let fh = this.ender_edit.read(cx).handle();
                            window.focus(&fh, cx);
                        })),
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
                        &self.lang_pick_anchor,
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

        let launcher_combo = self.expander.launcher_hotkey();
        let launcher_control = if self.hotkey_rec.is_some() {
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .w(px(8.))
                        .h(px(8.))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(rgb(DANGER))
                        .with_animation("hotkey-rec-dot", pulse(1100), |el, delta| {
                            el.opacity(delta)
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .child(div().text_sm().child(t(&lang, "settings.launcher_recording")))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(TEXT_MUTED))
                                .child(t(&lang, "settings.launcher_recording_hint")),
                        ),
                )
        } else {
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.))
                .child(
                    toggle("launcher-toggle", self.settings.launcher_enabled, accent).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.set_launcher_on(!this.settings.launcher_enabled, cx)
                        }),
                    ),
                )
                .children(if launcher_combo.is_empty() {
                    Some(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(t(&lang, "settings.launcher_combo_none")),
                    )
                } else {
                    Some(kbd_chips(&launcher_combo_chips(&lang, &launcher_combo)))
                })
                .child(
                    btn_secondary_ic(
                        "launcher-hotkey-change",
                        &t(&lang, "settings.launcher_hotkey_change"),
                        "Keyboard",
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.start_hotkey_record(window, cx)
                    })),
                )
        };
        let mut launcher_card = settings_card(&t(&lang, "settings.launcher")).child(settings_row(
            t(&lang, "settings.launcher"),
            t(&lang, "settings.launcher_desc"),
            Some(t(&lang, "settings.launcher_help")),
            launcher_control,
        ));
        if let Some(notice) = self
            .hotkey_notice
            .as_ref()
            .filter(|n| n.at.elapsed() <= Duration::from_millis(4000))
        {
            launcher_card = launcher_card.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .py(px(8.))
                    .child(
                        div()
                            .px(px(10.))
                            .py(px(6.))
                            .rounded(RADIUS_SM)
                            .text_sm()
                            .bg(rgb(if notice.danger {
                                DANGER_MUTED
                            } else {
                                mix_over(accent, 0.14, BG_CARD)
                            }))
                            .text_color(rgb(if notice.danger { DANGER } else { accent }))
                            .child(notice.text.clone()),
                    ),
            );
        }
        body = body.child(launcher_card);

        let quiet_focused = self.quiet_input.read(cx).is_focused(window);
        let quiet_toggle = toggle("quiet-toggle", self.settings.quiet_enabled, accent).on_click(
            cx.listener(|this, _, _, cx| {
                this.set_quiet_enabled(!this.settings.quiet_enabled, cx)
            }),
        );
        let quiet_card = settings_card(&t(&lang, "settings.quiet_apps")).child(settings_row(
            t(&lang, "settings.quiet_enable"),
            t(&lang, "settings.quiet_enable_desc"),
            Some(t(&lang, "settings.quiet_apps_help")),
            quiet_toggle,
        ));

        let mut quiet_rows = div().flex().flex_col().gap(px(2.)).w_full().min_w_0();
        if self.settings.quiet_apps.is_empty() {
            quiet_rows = quiet_rows.child(
                div()
                    .text_xs()
                    .text_color(rgb(TEXT_MUTED))
                    .py(px(6.))
                    .child(t(&lang, "settings.quiet_empty")),
            );
        } else {
            let icons_dir = crate::app_icons::icons_dir();
            for (i, exe) in self.settings.quiet_apps.iter().enumerate() {
                let icon_path = icons_dir
                    .as_ref()
                    .and_then(|dir| crate::app_icons::cached_icon_path(dir, exe));
                let mut row = div()
                    .id(SharedString::from(format!("quiet-row-{i}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(9.))
                    .px(px(10.))
                    .py(px(5.))
                    .rounded(RADIUS_SM)
                    .bg(rgb(BG_INPUT))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .hover(|style| style.bg(rgb(BG_HOVER)))
                    .min_w_0();
                row = match icon_path {
                    Some(path) => row.child(
                        img(path)
                            .size(px(16.))
                            .flex_shrink_0()
                            .rounded(px(3.)),
                    ),
                    None => row.child(icon("Terminal", 14, TEXT_MUTED)),
                };
                quiet_rows = quiet_rows.child(
                    row.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_sm()
                            .truncate()
                            .child(exe.clone()),
                    )
                    .child(
                        icon_btn_svg(
                            SharedString::from(format!("quiet-del-{i}")),
                            "X",
                            DANGER,
                            false,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.remove_quiet_app(i, cx)
                        })),
                    ),
                );
            }
        }

        let quiet_filter_focused = self.quiet_pick_filter.read(cx).is_focused(window);
        let quiet_filter_text = self.quiet_pick_filter.read(cx).text().trim().to_string();
        let quiet_filtered = filter_app_rows(&self.quiet_pick_rows, &quiet_filter_text);
        let hidden_note = if self.quiet_pick_hidden > 0 {
            Some(t_with(
                &lang,
                "settings.quiet_pick_hidden",
                &[("n", &self.quiet_pick_hidden.to_string())],
            ))
        } else {
            None
        };
        let filter_note = if self.quiet_pick_rows.is_empty() {
            t(&lang, "settings.quiet_pick_none")
        } else {
            t(&lang, "settings.quiet_pick_filter_none")
        };

        let quiet_card = quiet_card.child(
            div()
                .key_context("QuietPick")
                .on_action(cx.listener(Self::on_quiet_pick_close))
                .on_action(cx.listener(Self::confirm_quiet_pick))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(GAP_CONTROL)
                        .w_full()
                        .min_w_0()
                        .py(GAP_BLOCK)
                        .key_context("QuietInput")
                        .on_action(cx.listener(Self::add_quiet_from_input))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(GAP_CONTROL)
                                .child(app_picker(
                                    "quiet-app-pick",
                                    t(&lang, "settings.quiet_pick"),
                                    quiet_filtered,
                                    &self.quiet_pick_filter,
                                    quiet_filter_focused,
                                    self.quiet_pick_open,
                                    &self.quiet_pick_anchor,
                                    accent,
                                    hidden_note,
                                    filter_note,
                                    |this: &mut Self, _w: &mut Window, cx: &mut Context<Self>| {
                                        this.toggle_quiet_picker(cx);
                                    },
                                    |this: &mut Self, row: &AppRow, _w: &mut Window, cx: &mut Context<Self>| {
                                        this.pick_quiet_app(&row.exe, cx);
                                    },
                                    |this: &mut Self, _w: &mut Window, cx: &mut Context<Self>| {
                                        this.quiet_pick_open = false;
                                        this.quiet_pick_filter_focus = false;
                                        this.quiet_pick_anchor = anchor_tracker();
                                        this.reset_quiet_filter(cx);
                                        cx.notify();
                                    },
                                    cx,
                                ))
                                .child(
                                    edit_shell(
                                        cx,
                                        self.quiet_input.clone(),
                                        quiet_focused,
                                        accent,
                                        "quiet-input-shell",
                                    )
                                    .map_element(|el| el.flex_1().min_w_0()),
                                )
                                .child(
                                    icon_btn_svg("quiet-add", "Plus", TEXT_SECONDARY, false)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.add_quiet_from_input_box(cx)
                                        })),
                                ),
                        )
                        .child(
                            content_scroll("quiet-list")
                                .rounded(RADIUS_MD)
                                .bg(rgb(BG_TERTIARY))
                                .p(px(6.))
                                .w_full()
                                .min_w_0()
                                .max_h(px(190.))
                                .child(quiet_rows),
                        ),
                ),
        );
        body = body.child(quiet_card);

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
                .child(spinner(13, TEXT_MUTED))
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

        body = body.child(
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

        page_root()
            .child(head)
            .child(content_scroll("scroll-settings").child(body))
    }


    fn set_theme_color(&mut self, c: u32, cx: &mut Context<Self>) {
        self.accent = c;
        self.settings.theme_color = format!("#{:06x}", c);
        self.settings.save();
        self.flash("Saved".to_string(), cx);
    }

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
        let target = ender_target(&text, DEFAULT_ENDER);
        if self.settings.ender_char != target {
            self.settings.ender_char = target.clone();
            self.settings.save();
            if let Some(ch) = target.chars().next() {
                self.expander.set_ender(ch);
            }
            self.flash("Saved".to_string(), cx);
        }
        if text != target {
            entity.update(cx, |e, cx| {
                e.set_text(&target);
                cx.notify();
            });
        }
    }


    pub(crate) fn language(&self) -> &str {
        &self.settings.language
    }

    pub(crate) fn refresh_shortcuts(&mut self, cx: &mut Context<Self>) {
        self.shortcuts = integrate::current_status();
        tray::sync_start_menu_item(self.shortcuts.start_menu);
        cx.notify();
    }

    fn set_shortcut(&mut self, site: ShortcutSite, want_present: bool, cx: &mut Context<Self>) {
        let task = cx
            .background_executor()
            .spawn(async move { integrate::apply_site(site, want_present) });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            this.update(cx, |this, cx| {
                let lang = this.settings.language.clone();
                let msg = match res {
                    Ok(()) => match (site, want_present) {
                        (ShortcutSite::StartMenu, true) => t(&lang, "settings.flash_startmenu_added"),
                        (ShortcutSite::StartMenu, false) => t(&lang, "settings.flash_startmenu_removed"),
                        (ShortcutSite::Desktop, true) => t(&lang, "settings.flash_desktop_added"),
                        (ShortcutSite::Desktop, false) => t(&lang, "settings.flash_desktop_removed"),
                    },
                    Err(_) => t(&lang, "settings.flash_shortcut_fail"),
                };
                this.refresh_shortcuts(cx);
                this.flash(msg, cx);
            })
            .ok();
        })
        .detach();
    }

    fn add_all_shortcuts(&mut self, cx: &mut Context<Self>) {
        let task = cx
            .background_executor()
            .spawn(async move { integrate::add_all() });
        cx.spawn(async move |this, cx| {
            let res = task.await;
            this.update(cx, |this, cx| {
                let lang = this.settings.language.clone();
                let msg = match res {
                    Ok(()) => t(&lang, "settings.flash_setup_added"),
                    Err(_) => t(&lang, "settings.flash_shortcut_fail"),
                };
                this.refresh_shortcuts(cx);
                this.flash(msg, cx);
            })
            .ok();
        })
        .detach();
    }

    fn dismiss_setup_hint(&mut self, cx: &mut Context<Self>) {
        if !self.settings.setup_hint_dismissed {
            self.settings.setup_hint_dismissed = true;
            self.settings.save();
            cx.notify();
        }
    }

    fn set_launcher_on(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.settings.launcher_enabled == on {
            return;
        }
        self.settings.launcher_enabled = on;
        cx.notify();
        let saved = self.settings.clone();
        let exp = Arc::clone(&self.expander);
        let task = cx.background_executor().spawn(async move {
            exp.set_launcher_enabled(on);
            saved.save();
        });
        cx.spawn(async move |this, cx| {
            task.await;
            this.update(cx, |this, cx| {
                let lang = this.settings.language.clone();
                this.flash(t(&lang, "settings.launcher_flash"), cx);
            })
            .ok();
        })
        .detach();
    }

    fn set_quiet_enabled(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.settings.quiet_enabled == on {
            return;
        }
        self.settings.quiet_enabled = on;
        cx.notify();
        trigr_engine::quiet::set_quiet_enabled(on);
        let saved = self.settings.clone();
        let task = cx.background_executor().spawn(async move { saved.save() });
        cx.spawn(async move |this, cx| {
            task.await;
            this.update(cx, |this, cx| {
                let lang = this.settings.language.clone();
                this.flash(t(&lang, "settings.quiet_flash"), cx);
            })
            .ok();
        })
        .detach();
    }

    fn add_quiet_from_input(&mut self, _: &AddQuietApp, _: &mut Window, cx: &mut Context<Self>) {
        self.add_quiet_from_input_box(cx);
    }

    fn on_quiet_pick_close(
        &mut self,
        _: &QuietPickClose,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.quiet_pick_open {
            self.quiet_pick_open = false;
            self.quiet_pick_filter_focus = false;
            self.reset_quiet_filter(cx);
            self.quiet_pick_anchor = anchor_tracker();
            cx.notify();
        }
    }

    fn confirm_quiet_pick(
        &mut self,
        _: &QuietPickConfirm,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.quiet_pick_open {
            return;
        }
        let query = self.quiet_pick_filter.read(cx).text().trim().to_string();
        let Some(row) = filter_app_rows(&self.quiet_pick_rows, &query).into_iter().next() else {
            return;
        };
        self.pick_quiet_app(&row.exe, cx);
    }

    fn reset_quiet_filter(&mut self, cx: &mut Context<Self>) {
        self.quiet_pick_filter.update(cx, |e, cx| {
            e.set_text("");
            cx.notify();
        });
    }

    fn pick_quiet_app(&mut self, exe: &str, cx: &mut Context<Self>) {
        self.quiet_pick_open = false;
        self.quiet_pick_filter_focus = false;
        self.quiet_pick_anchor = anchor_tracker();
        self.reset_quiet_filter(cx);
        if exe.is_empty() {
            cx.notify();
            return;
        }
        self.add_quiet_app(exe.to_string(), cx);
    }

    fn toggle_quiet_picker(&mut self, cx: &mut Context<Self>) {
        if self.quiet_pick_open {
            self.quiet_pick_open = false;
            self.quiet_pick_filter_focus = false;
            self.quiet_pick_anchor = anchor_tracker();
            self.reset_quiet_filter(cx);
            cx.notify();
            return;
        }
        cx.spawn(async move |this, cx| {
            let (rows, hidden) = cx
                .background_executor()
                .spawn(async move {
                    let scan = list_running_apps();
                    let rows = scan
                        .apps
                        .iter()
                        .map(|app| AppRow {
                            exe: app.exe.clone(),
                            title: app.title.clone(),
                            icon_path: crate::app_icons::extract_app_icon(&app.path, &app.exe),
                        })
                        .collect();
                    (rows, scan.hidden_quiet)
                })
                .await;
            this.update(cx, |this, cx| {
                this.quiet_pick_rows = rows;
                this.quiet_pick_hidden = hidden;
                this.quiet_pick_anchor = anchor_tracker();
                this.quiet_pick_filter_focus = true;
                this.quiet_pick_open = true;
                this.reset_quiet_filter(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn add_quiet_from_input_box(&mut self, cx: &mut Context<Self>) {
        let name = self.quiet_input.read(cx).text().trim().to_string();
        if name.is_empty() {
            return;
        }
        self.quiet_input.update(cx, |e, cx| {
            e.set_text("");
            cx.notify();
        });
        self.add_quiet_app(name, cx);
    }

    fn add_quiet_app(&mut self, name: String, cx: &mut Context<Self>) {
        let mut apps = self.settings.quiet_apps.clone();
        apps.push(name);
        self.commit_quiet_apps(apps, cx);
    }

    fn remove_quiet_app(&mut self, index: usize, cx: &mut Context<Self>) {
        let mut apps = self.settings.quiet_apps.clone();
        if index < apps.len() {
            apps.remove(index);
            self.commit_quiet_apps(apps, cx);
        }
    }

    fn commit_quiet_apps(&mut self, apps: Vec<String>, cx: &mut Context<Self>) {
        let normalized = trigr_engine::quiet::normalize_quiet_list(&apps);
        if normalized == self.settings.quiet_apps {
            return;
        }
        self.settings.quiet_apps = normalized.clone();
        cx.notify();
        trigr_engine::quiet::set_quiet_apps(&normalized);
        let saved = self.settings.clone();
        let task = cx.background_executor().spawn(async move { saved.save() });
        cx.spawn(async move |this, cx| {
            task.await;
            this.update(cx, |this, cx| {
                let lang = this.settings.language.clone();
                this.flash(t(&lang, "settings.quiet_flash"), cx);
            })
            .ok();
        })
        .detach();
    }

    fn setup_banner(&self, lang: &str, accent: u32, cx: &Context<Self>) -> Option<gpui::AnyElement> {
        if self.settings.setup_hint_dismissed || self.shortcuts.start_menu {
            return None;
        }
        Some(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.))
                .w_full()
                .px(px(12.))
                .py(px(10.))
                .rounded(RADIUS_MD)
                .mb(GAP_SECTION)
                .bg(rgb(mix_over(accent, 0.12, BG_CARD)))
                .child(icon("Info", 15, accent))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .text_sm()
                        .text_color(rgb(TEXT_PRIMARY))
                        .child(t(lang, "settings.setup_banner")),
                )
                .child(
                    btn_pill_ic(
                        "banner-add-shortcuts",
                        &t(lang, "settings.setup_banner_add"),
                        "Plus",
                        accent,
                        false,
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.add_all_shortcuts(cx))),
                )
                .child(
                    icon_btn_svg("banner-dismiss", "X", TEXT_MUTED, false)
                        .on_click(cx.listener(|this, _, _, cx| this.dismiss_setup_hint(cx))),
                )
                .with_animation("setup-banner", fade_in(150), |el, delta| el.opacity(delta))
                .into_any_element(),
        )
    }

    fn shortcut_row(
        &self,
        site: ShortcutSite,
        lang: &str,
        accent: u32,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let (present, title, desc) = match site {
            ShortcutSite::StartMenu => (
                self.shortcuts.start_menu,
                t(lang, "settings.startmenu"),
                t(lang, "settings.startmenu_desc"),
            ),
            ShortcutSite::Desktop => (
                self.shortcuts.desktop,
                t(lang, "settings.desktop"),
                t(lang, "settings.desktop_desc"),
            ),
        };
        let status = if present {
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.))
                .text_sm()
                .text_color(rgb(SUCCESS))
                .child(icon("Check", 13, SUCCESS))
                .child(t(lang, "settings.shortcut_present"))
        } else {
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.))
                .text_sm()
                .text_color(rgb(TEXT_MUTED))
                .child(icon("Minus", 13, TEXT_MUTED))
                .child(t(lang, "settings.shortcut_missing"))
        };
        let action = if present {
            btn_pill_ic(
                SharedString::from(format!("shortcut-{site:?}-remove")),
                &t(lang, "settings.shortcut_remove"),
                "Trash",
                accent,
                true,
            )
            .on_click(cx.listener(move |this, _, _, cx| this.set_shortcut(site, false, cx)))
            .into_any_element()
        } else {
            btn_secondary_ic(
                SharedString::from(format!("shortcut-{site:?}-add")),
                &t(lang, "settings.shortcut_add"),
                "Plus",
            )
            .on_click(cx.listener(move |this, _, _, cx| this.set_shortcut(site, true, cx)))
            .into_any_element()
        };
        settings_row(
            title,
            desc,
            None,
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.))
                .child(status)
                .child(action),
        )
    }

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
        let mode = form.mode;
        let args_mode = mode == TriggerMode::Script;
        let vars = form.vars.clone();
        if text.is_empty() {
            return;
        }
        if mode != TriggerMode::Image && replacement.trim().is_empty() {
            return;
        }
        let image_failure = match &form.id {
            Some(id) => {
                let updated = self
                    .manager
                    .update_trigger(
                        id.clone(),
                        Some(text),
                        if mode == TriggerMode::Image {
                            None
                        } else {
                            Some(replacement)
                        },
                        Some(category),
                        Some(args_mode),
                        None,
                        Some(vars),
                    )
                    .is_ok();
                if !updated {
                    None
                } else {
                    self.apply_trigger_image(id, mode, cx)
                }
            }
            None => {
                let created = self
                    .manager
                    .add_trigger(
                        text.clone(),
                        replacement.clone(),
                        category.clone(),
                        args_mode,
                        vars,
                    )
                    .ok();
                match created {
                    Some(trigger) => self.apply_trigger_image(&trigger.id, mode, cx),
                    None => None,
                }
            }
        };
        self.trigger_form = None;
        self.after_mutation(cx);
        if let Some(failure_message) = image_failure {
            self.flash(failure_message, cx);
        }
    }

    fn apply_trigger_image(
        &self,
        trigger_id: &str,
        mode: TriggerMode,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let form = self.trigger_form.as_ref()?;
        let stored: Result<Option<String>, ()> = match mode {
            TriggerMode::Image => match &form.pending_image {
                Some((bytes, mime)) => {
                    save_image_bytes(trigger_id, &bytes.clone(), mime)
                        .map(|path| Some(path.to_string_lossy().to_string()))
                }
                None => {
                    let path_text = form.image_path.read(cx).text().trim().to_string();
                    if path_text.is_empty() {
                        Ok(None)
                    } else {
                        copy_image_file(trigger_id, std::path::Path::new(&path_text))
                            .map(|path| Some(path.to_string_lossy().to_string()))
                    }
                }
            },
            _ => Ok(None),
        };
        match stored {
            Ok(path) => {
                let _ = self
                    .manager
                    .set_trigger_image(trigger_id.to_string(), path);
                None
            }
            Err(()) => Some(t(
                &self.settings.language.clone(),
                "trigger.image_save_failed",
            )),
        }
    }

    fn capture_clipboard_image(&mut self, cx: &mut Context<Self>) {
        let lang = self.settings.language.clone();
        let grabbed = cx.read_from_clipboard().and_then(|item| {
            item.entries().iter().find_map(|entry| match entry {
                gpui::ClipboardEntry::Image(image) => Some(image_mime(image.format).map(|mime| {
                    (image.bytes.clone(), mime)
                })),
                _ => None,
            })
        });
        let message = match grabbed {
            Some(Some((bytes, mime))) => {
                if let Some(form) = self.trigger_form.as_mut() {
                    form.pending_image = Some((bytes, mime));
                }
                Ok(t(&lang, "trigger.image_captured"))
            }
            Some(None) => Err(t(&lang, "trigger.image_error_format")),
            None => Err(t(&lang, "trigger.image_error_no_image")),
        };
        if let Some(form) = self.trigger_form.as_mut() {
            form.image_message = Some(message);
        }
        cx.notify();
    }

    fn preview_trigger_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.trigger_form.as_ref() else { return };
        if form.mode == TriggerMode::Image {
            return;
        }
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
            args_mode: form.mode == TriggerMode::Script,
            vars: form.vars.clone(),
            image: None,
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
        self.pkg_flash = Some((id.to_string(), true, Instant::now()));
        self.clear_pkg_flash_soon(cx);
    }

    fn uninstall_package(&mut self, id: &str, cx: &mut Context<Self>) {
        self.package_mgr.uninstall_package(id.to_string()).ok();
        self.after_mutation(cx);
        self.pkg_flash = Some((id.to_string(), false, Instant::now()));
        self.clear_pkg_flash_soon(cx);
    }

    fn clear_pkg_flash_soon(&self, cx: &Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1400))
                .await;
            this.update(cx, |this, cx| {
                this.pkg_flash = None;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn pkg_flash_chip(&self, pid: &str) -> Option<gpui::AnyElement> {
        let (flash_pid, installed, at) = self.pkg_flash.as_ref()?;
        if flash_pid != pid || at.elapsed() >= Duration::from_millis(1400) {
            return None;
        }
        let (bg, fg) = if *installed {
            (SUCCESS, on_accent(SUCCESS))
        } else {
            (DANGER_MUTED, DANGER)
        };
        Some(
            div()
                .w(px(18.))
                .h(px(18.))
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(rgb(bg))
                .child(icon("Check", 11, fg))
                .with_animation("pkg-flash-pulse", pulse(900), |el, delta| el.opacity(delta))
                .into_any_element(),
        )
    }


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


fn ender_target(text: &str, default: &str) -> String {
    text.chars()
        .last()
        .map(|c| c.to_string())
        .unwrap_or_else(|| default.to_string())
}

#[cfg(test)]
mod ender_tests {
    use super::ender_target;

    #[test]
    fn ender_commits_last_typed_character() {
        assert_eq!(ender_target("!c", "!"), "c");
        assert_eq!(ender_target("abc", "!"), "c");
    }

    #[test]
    fn ender_backspace_to_empty_restores_default() {
        assert_eq!(ender_target("", "!"), "!");
    }

    #[test]
    fn ender_no_change_when_editor_matches() {
        assert_eq!(ender_target("c", "c"), "c");
        assert_eq!(ender_target("!", "!"), "!");
    }
}

impl Render for TrigrApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.render_frame(window, cx)
    }
}

fn kbd_chips(chips: &[String]) -> gpui::Div {
    let mut row = div().flex().flex_row().items_center().gap(px(4.));
    for (i, chip) in chips.iter().enumerate() {
        if i > 0 {
            row = row.child(div().text_xs().text_color(rgb(TEXT_MUTED)).child("+"));
        }
        row = row.child(
            div()
                .px(px(6.))
                .py(px(2.))
                .rounded(px(6.))
                .bg(rgb(BG_TERTIARY))
                .text_xs()
                .text_color(rgb(TEXT_PRIMARY))
                .child(chip.clone()),
        );
    }
    row
}

fn settings_card(title: &str) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .mb(GAP_SECTION)
        .rounded(RADIUS_LG)
        .bg(rgb(BG_CARD))
        .border_1()
        .border_color(rgb(BORDER))
        .px(PAD_CARD_X)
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
        .py(GAP_BLOCK)
        .border_b_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(px(2.))
                .child(div().text_sm().child(title))
                .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child(desc))
                .children(help.map(|h| {
                    div().text_xs().text_color(rgb(TEXT_MUTED)).child(h)
                })),
        )
        .child(control)
}
