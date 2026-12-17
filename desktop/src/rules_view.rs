use crate::i18n::{t, t_with};
use crate::widgets::{
    anchor_tracker, btn_ghost, btn_primary_ic, btn_secondary_ic, code_badge, contain_scroll,
    content_scroll, edit_shell, enter_row, fade_in, field_help, field_label, icon, icon_btn_svg,
    mix_over, page_root, popup_select, toggle, AnchorTracker, BG_CARD, BG_TERTIARY, BORDER,
    CODE_BG, CODE_FONT, DANGER, GAP_BLOCK, GAP_FIELD, GAP_HEADER, GAP_LIST, GAP_SECTION,
    LineEditor, PAD_CARD_X, PAD_CARD_Y, PAD_FORM, PAD_PANEL_Y, RADIUS_LG, RADIUS_MD, RADIUS_PILL,
    RADIUS_SM, SelectOption, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use gpui::{
    prelude::*, div, px, rgb, AnimationExt, Context, ElementId, Entity, Render, SharedString,
    Window,
};
use std::sync::Arc;
use trigr_engine::{apply_rule, clean_chars_scope, rule_region, Expander, Rule, RuleManager, RuleScope};

const DEFAULT_CHARS_SCOPE: usize = 20;
const CODE_WRAP_TOKEN_MAX: usize = 40;

fn wrap_long_tokens(text: &str) -> String {
    let zws = '\u{200b}';
    let mut out = String::with_capacity(text.len());
    let mut run = 0usize;
    for c in text.chars() {
        if c.is_whitespace() {
            run = 0;
            out.push(c);
        } else {
            if run == CODE_WRAP_TOKEN_MAX {
                out.push(zws);
                run = 0;
            }
            out.push(c);
            run += 1;
        }
    }
    out
}

struct PairRow {
    find: Entity<LineEditor>,
    replace: Entity<LineEditor>,
}

struct RuleFormState {
    id: Option<String>,
    name: Entity<LineEditor>,
    trigger: Entity<LineEditor>,
    scope: RuleScope,
    chars: Entity<LineEditor>,
    case_insensitive: bool,
    auto_fire: bool,
    pairs: Vec<PairRow>,
    test_input: Entity<LineEditor>,
    test_before: Option<String>,
    test_out: Option<Result<String, ()>>,
}

pub struct RulesView {
    mgr: RuleManager,
    expander: Arc<Expander>,
    lang: String,
    accent: u32,
    ender: String,
    rules: Vec<Rule>,
    form: Option<RuleFormState>,
    show_help: bool,
    scope_pick_open: bool,
    scope_anchor: AnchorTracker,
}

fn scope_value(scope: RuleScope) -> &'static str {
    match scope {
        RuleScope::Line => "line",
        RuleScope::Paragraph => "paragraph",
        RuleScope::Chars(_) => "chars",
        RuleScope::All => "all",
    }
}

fn scope_options(lang: &str) -> Vec<SelectOption> {
    vec![
        SelectOption {
            value: "line".into(),
            label: t(lang, "rules.scope_line"),
            icon: None,
            desc: Some(t(lang, "rules.scope_line_desc")),
        },
        SelectOption {
            value: "paragraph".into(),
            label: t(lang, "rules.scope_paragraph"),
            icon: None,
            desc: Some(t(lang, "rules.scope_paragraph_desc")),
        },
        SelectOption {
            value: "chars".into(),
            label: t_with(lang, "rules.scope_chars", &[("n", "N")]),
            icon: None,
            desc: Some(t(lang, "rules.scope_chars_desc")),
        },
        SelectOption {
            value: "all".into(),
            label: t(lang, "rules.scope_all"),
            icon: None,
            desc: Some(t(lang, "rules.scope_all_desc")),
        },
    ]
}

fn scope_select_label(lang: &str, scope: RuleScope, chars_shown: usize) -> String {
    match scope {
        RuleScope::Chars(_) => t_with(
            lang,
            "rules.scope_chars",
            &[("n", &chars_shown.to_string())],
        ),
        RuleScope::Line => t(lang, "rules.scope_line"),
        RuleScope::Paragraph => t(lang, "rules.scope_paragraph"),
        RuleScope::All => t(lang, "rules.scope_all"),
    }
}

fn scope_chip_label(lang: &str, scope: RuleScope) -> String {
    let key = match scope {
        RuleScope::Line => "rules.chip_line",
        RuleScope::Paragraph => "rules.chip_paragraph",
        RuleScope::Chars(_) => "rules.chip_chars",
        RuleScope::All => "rules.chip_all",
    };
    t(lang, key)
}

fn scope_help_label(lang: &str, scope: RuleScope, chars_shown: usize) -> String {
    match scope {
        RuleScope::Line => t(lang, "rules.scope_help_line"),
        RuleScope::Paragraph => t(lang, "rules.scope_help_paragraph"),
        RuleScope::All => t(lang, "rules.scope_help_all"),
        RuleScope::Chars(_) => t_with(
            lang,
            "rules.scope_help_chars",
            &[("n", &chars_shown.to_string())],
        ),
    }
}

fn help_line(text: String) -> Option<gpui::Div> {
    Some(
        div()
            .text_xs()
            .text_color(rgb(TEXT_MUTED))
            .child(text),
    )
}

fn pairs_summary(rule: &Rule) -> String {
    rule.pairs
        .iter()
        .map(|(find, replace)| {
            if replace.is_empty() {
                format!("{find} ->")
            } else {
                format!("{find} -> {replace}")
            }
        })
        .collect::<Vec<_>>()
        .join("  ·  ")
}

fn rules_empty_state(title: &str, hint: &str) -> gpui::Div {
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
                .child(icon("Wand2", 20, TEXT_MUTED)),
        )
        .child(div().text_base().child(title.to_string()))
        .child(
            div()
                .text_sm()
                .text_color(rgb(TEXT_MUTED))
                .max_w(px(340.))
                .child(hint.to_string()),
        )
}

fn code_output(id: &'static str, label: String, text: &str) -> gpui::Stateful<gpui::Div> {
    contain_scroll(
        div()
            .id(id)
            .flex()
            .flex_col()
            .w_full()
            .gap(px(2.))
            .max_h(px(220.))
            .overflow_y_scroll()
            .rounded(RADIUS_SM)
            .bg(rgb(CODE_BG))
            .px(px(10.))
            .py(px(8.))
            .child(div().text_xs().text_color(rgb(TEXT_MUTED)).child(label))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(TEXT_PRIMARY))
                    .font_family(CODE_FONT)
                    .children(text.split('\n').map(|line| {
                        let shown = wrap_long_tokens(line);
                        if shown.is_empty() {
                            div().child(" ".to_string())
                        } else {
                            div().min_w_0().child(shown)
                        }
                    })),
            ),
    )
}

impl RulesView {
    pub fn build(
        mgr: RuleManager,
        expander: Arc<Expander>,
        lang: &str,
        accent: u32,
        ender: &str,
    ) -> Self {
        let mut view = Self {
            mgr,
            expander,
            lang: lang.to_string(),
            accent,
            ender: ender.to_string(),
            rules: Vec::new(),
            form: None,
            show_help: false,
            scope_pick_open: false,
            scope_anchor: anchor_tracker(),
        };
        view.rules = view.mgr.get_rules();
        view
    }

    pub fn sync_view(&mut self, lang: &str, accent: u32, ender: &str) {
        self.lang = lang.to_string();
        self.accent = accent;
        self.ender = ender.to_string();
    }

    pub fn rules_count(&self) -> usize {
        self.rules.len()
    }

    pub fn rules_list(&self) -> Vec<Rule> {
        self.rules.clone()
    }

    fn after_mutation(&mut self, cx: &mut Context<Self>) {
        self.expander.refresh();
        self.rules = self.mgr.get_rules();
        cx.notify();
    }

    fn chars_shown(&self, scope: RuleScope, cx: &Context<Self>) -> usize {
        match scope {
            RuleScope::Chars(n) => self
                .form
                .as_ref()
                .map(|f| {
                    f.chars
                        .read(cx)
                        .text()
                        .trim()
                        .parse::<usize>()
                        .map(clean_chars_scope)
                        .unwrap_or(n)
                })
                .unwrap_or(n),
            _ => DEFAULT_CHARS_SCOPE,
        }
    }

    fn scope_label_text(&self, scope: RuleScope, cx: &Context<Self>) -> String {
        scope_select_label(&self.lang, scope, self.chars_shown(scope, cx))
    }

    fn scope_chip_text(&self, scope: RuleScope) -> String {
        scope_chip_label(&self.lang, scope)
    }

    fn scope_help_text(&self, scope: RuleScope, cx: &Context<Self>) -> String {
        scope_help_label(&self.lang, scope, self.chars_shown(scope, cx))
    }

    fn draft_rule(form: &RuleFormState, cx: &Context<RulesView>) -> Rule {
        let scope = match form.scope {
            RuleScope::Chars(current) => {
                let parsed = form
                    .chars
                    .read(cx)
                    .text()
                    .trim()
                    .parse::<usize>()
                    .unwrap_or(current.max(DEFAULT_CHARS_SCOPE));
                RuleScope::Chars(clean_chars_scope(parsed))
            }
            other => other,
        };
        let pairs: Vec<(String, String)> = form
            .pairs
            .iter()
            .map(|row| {
                (
                    row.find.read(cx).text().to_string(),
                    row.replace.read(cx).text().to_string(),
                )
            })
            .collect();
        Rule {
            id: form.id.clone().unwrap_or_default(),
            name: form.name.read(cx).text().trim().to_string(),
            enabled: true,
            trigger: form.trigger.read(cx).text().trim().to_string(),
            scope,
            pairs,
            case_insensitive: form.case_insensitive,
            auto_fire: form.auto_fire,
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    fn open_form(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let existing = id.as_ref().and_then(|id| self.rules.iter().find(|r| &r.id == id));
        let (name, trigger, scope, case_insensitive, auto_fire, pairs) = match existing {
            Some(r) => (
                r.name.clone(),
                r.trigger.clone(),
                r.scope,
                r.case_insensitive,
                r.auto_fire,
                {
                    let mut p = r.pairs.clone();
                    if p.is_empty() {
                        p.push((String::new(), String::new()));
                    }
                    p
                },
            ),
            None => (
                String::new(),
                String::new(),
                RuleScope::Line,
                false,
                true,
                vec![(String::new(), String::new())],
            ),
        };
        let name_ed = LineEditor::entity(false, "", &name, 1, cx);
        let trigger_ed = LineEditor::entity(false, "e.g. .frx", &trigger, 1, cx);
        let chars_text = match scope {
            RuleScope::Chars(n) => n.to_string(),
            _ => String::new(),
        };
        let chars_ed = LineEditor::entity(
            false,
            &t(&self.lang, "rules.scope_chars_hint"),
            &chars_text,
            1,
            cx,
        );
        let pair_rows: Vec<PairRow> = pairs
            .into_iter()
            .map(|(find, replace)| PairRow {
                find: LineEditor::entity(
                    false,
                    &t(&self.lang, "rules.find"),
                    &find.replace(['\n', '\r'], " "),
                    1,
                    cx,
                ),
                replace: LineEditor::entity(
                    false,
                    &t(&self.lang, "rules.replace"),
                    &replace.replace(['\n', '\r'], " "),
                    1,
                    cx,
                ),
            })
            .collect();
        let test_input = LineEditor::entity(true, "", "", 3, cx);
        self.form = Some(RuleFormState {
            id,
            name: name_ed.clone(),
            trigger: trigger_ed,
            scope,
            chars: chars_ed,
            case_insensitive,
            auto_fire,
            pairs: pair_rows,
            test_input,
            test_before: None,
            test_out: None,
        });
        self.scope_pick_open = false;
        cx.notify();
        let fh = name_ed.read(cx).handle();
        window.focus(&fh, cx);
    }

    fn save_form(&mut self, cx: &mut Context<Self>) {
        let Some(form) = self.form.as_ref() else {
            return;
        };
        let draft = Self::draft_rule(form, cx);
        if draft.name.is_empty() || draft.trigger.is_empty() {
            return;
        }
        let pairs: Vec<(String, String)> = draft
            .pairs
            .iter()
            .filter(|(find, _)| !find.trim().is_empty())
            .cloned()
            .collect();
        if pairs.is_empty() {
            return;
        }
        match &form.id {
            Some(id) => {
                let saved = self
                    .mgr
                    .update_rule(
                        id.clone(),
                        Some(draft.name),
                        Some(draft.trigger),
                        Some(draft.scope),
                        Some(pairs),
                        Some(draft.case_insensitive),
                        None,
                    )
                    .and_then(|r| self.mgr.set_rule_auto_fire(&r.id, draft.auto_fire));
                let _ = saved;
            }
            None => {
                let created = self
                    .mgr
                    .add_rule(draft.name, draft.trigger, draft.scope, pairs, draft.case_insensitive)
                    .and_then(|r| self.mgr.set_rule_auto_fire(&r.id, draft.auto_fire));
                let _ = created;
            }
        }
        self.form = None;
        self.after_mutation(cx);
    }

    fn run_test(&mut self, cx: &mut Context<Self>) {
        let form = self.form.as_ref();
        let Some(form) = form else {
            return;
        };
        let draft = Self::draft_rule(form, cx);
        let input = form.test_input.read(cx).text().to_string();
        let region = rule_region(&input, &draft.scope, &draft.trigger);
        let body = region
            .strip_suffix(&draft.trigger)
            .unwrap_or(&region)
            .to_string();
        let out = apply_rule(&draft, &body);
        let Some(form) = self.form.as_mut() else {
            return;
        };
        form.test_before = Some(body);
        form.test_out = Some(match out {
            Some(after) => Ok(after),
            None => Err(()),
        });
        cx.notify();
    }

    fn toggle_rule(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(rule) = self.rules.iter().find(|r| r.id == id) {
            let want = !rule.enabled;
            self.mgr
                .update_rule(id.to_string(), None, None, None, None, None, Some(want))
                .ok();
            self.after_mutation(cx);
        }
    }

    fn delete_rule(&mut self, id: &str, cx: &mut Context<Self>) {
        self.mgr.delete_rule(id.to_string()).ok();
        self.after_mutation(cx);
    }

    fn add_pair_row(&mut self, cx: &mut Context<Self>) {
        if let Some(form) = self.form.as_mut() {
            form.pairs.push(PairRow {
                find: LineEditor::entity(false, &t(&self.lang, "rules.find"), "", 1, cx),
                replace: LineEditor::entity(false, &t(&self.lang, "rules.replace"), "", 1, cx),
            });
            cx.notify();
        }
    }

    fn remove_pair_row(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(form) = self.form.as_mut() {
            form.pairs.remove(index);
            cx.notify();
        }
    }

    fn render_rule_card(
        &self,
        rule: &Rule,
        idx: usize,
        cx: &Context<Self>,
    ) -> gpui::AnimationElement<gpui::Div> {
        let accent = self.accent;
        let id = rule.id.clone();
        let card = div()
            .flex()
            .flex_col()
            .w_full()
            .rounded(RADIUS_LG)
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .px(PAD_CARD_X)
            .py(PAD_CARD_Y)
            .mb(GAP_LIST)
            .opacity(if rule.enabled { 1.0 } else { 0.45 })
            .hover(move |style| style.border_color(rgb(mix_over(accent, 0.35, BORDER))))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .child(code_badge(rule.trigger.clone(), accent))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_sm()
                            .child(rule.name.clone()),
                    )
                    .child(
                        toggle(
                            SharedString::from(format!("rule-tg-{id}")),
                            rule.enabled,
                            accent,
                        )
                        .on_click(cx.listener({
                            let id = id.clone();
                            move |this, _, _, cx| this.toggle_rule(&id, cx)
                        })),
                    )
                    .child(
                        icon_btn_svg(
                            SharedString::from(format!("rule-ed-{id}")),
                            "Edit2",
                            TEXT_SECONDARY,
                            false,
                        )
                        .on_click(cx.listener({
                            let id = id.clone();
                            move |this, _, window, cx| this.open_form(Some(id.clone()), window, cx)
                        })),
                    )
                    .child(
                        icon_btn_svg(
                            SharedString::from(format!("rule-del-{id}")),
                            "Trash",
                            DANGER,
                            true,
                        )
                        .on_click(cx.listener({
                            let id = id.clone();
                            move |this, _, _, cx| this.delete_rule(&id, cx)
                        })),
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
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_sm()
                            .text_color(rgb(TEXT_SECONDARY))
                            .child(pairs_summary(rule)),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .pl(px(7.))
                            .pr(px(9.))
                            .py(px(1.))
                            .rounded(RADIUS_PILL)
                            .text_xs()
                            .bg(rgb(BG_TERTIARY))
                            .text_color(rgb(TEXT_MUTED))
                            .child(self.scope_chip_text(rule.scope)),
                    ),
            );
        enter_row(card, idx, ElementId::NamedInteger("rulerow".into(), idx as u64))
    }

    fn render_form(&self, window: &Window, cx: &Context<Self>) -> gpui::AnyElement {
        let Some(form) = self.form.as_ref() else {
            return div().into_any_element();
        };
        let lang = self.lang.clone();
        let accent = self.accent;
        let is_edit = form.id.is_some();
        let save_label = t(&lang, if is_edit { "rules.save" } else { "rules.create" });
        let title = t(&lang, if is_edit { "rules.form.edit" } else { "rules.form.new" });

        let name_focused = form.name.read(cx).is_focused(window);
        let trigger_focused = form.trigger.read(cx).is_focused(window);
        let chars_focused = form.chars.read(cx).is_focused(window);
        let test_focused = form.test_input.read(cx).is_focused(window);
        let scope_label = self.scope_label_text(form.scope, cx);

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
                        icon_btn_svg("rule-form-close", "X", TEXT_MUTED, false).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.form = None;
                                this.scope_pick_open = false;
                                cx.notify();
                            }),
                        ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(GAP_FIELD)
                    .child(field_label(&lang, "rules.name", "Edit2"))
                    .child(edit_shell(cx, form.name.clone(), name_focused, accent, "rule-form-name")),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(GAP_FIELD)
                    .mt(GAP_BLOCK)
                    .child(field_label(&lang, "rules.trigger", "Zap"))
                    .child(edit_shell(
                        cx,
                        form.trigger.clone(),
                        trigger_focused,
                        accent,
                        "rule-form-trigger",
                    ))
                    .children(help_line(t_with(
                        &lang,
                        "rules.trigger_help",
                        &[("ender", &self.ender)],
                    ))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(GAP_FIELD)
                    .mt(GAP_BLOCK)
                    .child(field_label(&lang, "rules.scope", "Layers"))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_start()
                            .gap(px(8.))
                            .child(popup_select(
                                "rule-scope-pick",
                                scope_label,
                                Some("Layers"),
                                scope_options(&lang),
                                scope_value(form.scope),
                                self.scope_pick_open,
                                px(200.),
                                &self.scope_anchor,
                                accent,
                                |this: &mut RulesView,
                                 _w: &mut Window,
                                 cx: &mut Context<RulesView>| {
                                    if this.form.is_some() {
                                        this.scope_pick_open = !this.scope_pick_open;
                                        cx.notify();
                                    }
                                },
                                |this: &mut RulesView,
                                 opt: &SelectOption,
                                 _w: &mut Window,
                                 cx: &mut Context<RulesView>| {
                                    if let Some(f) = this.form.as_mut() {
                                        let fallback = match f.scope {
                                            RuleScope::Chars(n) => clean_chars_scope(n),
                                            _ => DEFAULT_CHARS_SCOPE,
                                        };
                                        let current = f
                                            .chars
                                            .read(cx)
                                            .text()
                                            .trim()
                                            .parse::<usize>()
                                            .unwrap_or(fallback);
                                        f.scope = match opt.value.as_ref() {
                                            "chars" => {
                                                if f.chars.read(cx).text().trim().is_empty() {
                                                    f.chars.update(cx, |e, cx| {
                                                        e.set_text(&current.to_string());
                                                        cx.notify();
                                                    });
                                                }
                                                RuleScope::Chars(clean_chars_scope(current))
                                            }
                                            "paragraph" => RuleScope::Paragraph,
                                            "all" => RuleScope::All,
                                            _ => RuleScope::Line,
                                        };
                                    }
                                    this.scope_pick_open = false;
                                    cx.notify();
                                },
                                |this: &mut RulesView,
                                 _w: &mut Window,
                                 cx: &mut Context<RulesView>| {
                                    this.scope_pick_open = false;
                                    cx.notify();
                                },
                                cx,
                            ))
                            .when(matches!(form.scope, RuleScope::Chars(_)), |el| {
                                el.child(
                                    div()
                                        .flex_1()
                                        .w_full()
                                        .child(edit_shell(
                                            cx,
                                            form.chars.clone(),
                                            chars_focused,
                                            accent,
                                            "rule-form-chars",
                                        )),
                                )
                            }),
                    )
                    .children(help_line(self.scope_help_text(form.scope, cx))),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .mt(GAP_BLOCK)
                    .child(
                        toggle("rule-ci-toggle", form.case_insensitive, accent).on_click(
                            cx.listener(|this, _, _, cx| {
                                if let Some(f) = this.form.as_mut() {
                                    f.case_insensitive = !f.case_insensitive;
                                    cx.notify();
                                }
                            }),
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(div().text_sm().child(t(&lang, "rules.case_insensitive")))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child(t(&lang, "rules.case_insensitive_desc")),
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
                    .mt(GAP_BLOCK)
                    .child(
                        toggle("rule-autofire-toggle", form.auto_fire, accent).on_click(
                            cx.listener(|this, _, _, cx| {
                                if let Some(f) = this.form.as_mut() {
                                    f.auto_fire = !f.auto_fire;
                                    cx.notify();
                                }
                            }),
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(div().text_sm().child(t(&lang, "rules.auto_fire")))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(TEXT_MUTED))
                                    .child(t(&lang, "rules.auto_fire_desc")),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(GAP_FIELD)
                    .mt(GAP_BLOCK)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
                            .child(icon("Workflow", 12, TEXT_MUTED))
                            .child(div().text_sm().child(t(&lang, "rules.pairs"))),
                    )
                    .children(field_help(&lang, "rules.pairs_help"))
                    .children(form.pairs.iter().enumerate().map(|(i, row)| {
                        let find_focused = row.find.read(cx).is_focused(window);
                        let repl_focused = row.replace.read(cx).is_focused(window);
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.))
                            .child(edit_shell(
                                cx,
                                row.find.clone(),
                                find_focused,
                                accent,
                                SharedString::from(format!("rule-find-{i}")),
                            ))
                            .child(icon("ArrowRight", 12, TEXT_MUTED))
                            .child(edit_shell(
                                cx,
                                row.replace.clone(),
                                repl_focused,
                                accent,
                                SharedString::from(format!("rule-rep-{i}")),
                            ))
                            .child(
                                icon_btn_svg(
                                    SharedString::from(format!("rule-pair-del-{i}")),
                                    "X",
                                    TEXT_MUTED,
                                    false,
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.remove_pair_row(i, cx)
                                })),
                            )
                    }))
                    .child(
                        div().mt(px(4.)).child(
                            btn_secondary_ic("rule-pairs-add", &t(&lang, "rules.add_pair"), "Plus")
                                .on_click(cx.listener(|this, _, _, cx| this.add_pair_row(cx))),
                        ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(GAP_FIELD)
                    .mt(GAP_BLOCK)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
                            .child(icon("Eye", 12, TEXT_MUTED))
                            .child(div().text_sm().child(t(&lang, "rules.test"))),
                    )
                    .children(field_help(&lang, "rules.test_hint"))
                    .child(edit_shell(
                        cx,
                        form.test_input.clone(),
                        test_focused,
                        accent,
                        "rule-test-input",
                    ))
                    .child(
                        div().mt(px(4.)).child(
                            btn_secondary_ic("rule-test-run", &t(&lang, "rules.test_run"), "Play")
                                .on_click(cx.listener(|this, _, _, cx| this.run_test(cx))),
                        ),
                    )
                    .children(self.render_test_out(form)),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .mt(GAP_SECTION)
                    .child(
                        btn_primary_ic("rule-form-save", &save_label, "Check", accent).on_click(
                            cx.listener(|this, _, _, cx| this.save_form(cx)),
                        ),
                    )
                    .child(
                        btn_ghost("rule-form-cancel", &t(&lang, "variable.cancel")).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.form = None;
                                this.scope_pick_open = false;
                                cx.notify();
                            }),
                        ),
                    ),
            );

        panel
            .with_animation("rule-form-fade", fade_in(160), |el, delta| el.opacity(delta))
            .into_any_element()
    }

    fn render_test_out(&self, form: &RuleFormState) -> Vec<gpui::AnyElement> {
        let mut out: Vec<gpui::AnyElement> = Vec::new();
        let Some(before) = form.test_before.as_ref() else {
            return out;
        };
        out.push(
            code_output(
                "rule-test-before",
                t(&self.lang, "rules.test_before"),
                before,
            )
            .mt(GAP_BLOCK)
            .into_any_element(),
        );
        match form.test_out.as_ref() {
            Some(Ok(after)) => out.push(
                code_output(
                    "rule-test-after",
                    t(&self.lang, "rules.test_after"),
                    after,
                )
                .into_any_element(),
            ),
            Some(Err(())) => out.push(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.))
                    .rounded(RADIUS_SM)
                    .bg(rgb(BG_TERTIARY))
                    .px(px(10.))
                    .py(PAD_PANEL_Y)
                    .text_xs()
                    .text_color(rgb(TEXT_MUTED))
                    .child(icon("Minus", 12, TEXT_MUTED))
                    .child(t(&self.lang, "rules.test_nomatch"))
                    .into_any_element(),
            ),
            None => {}
        }
        out
    }
}

impl Render for RulesView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang.clone();
        let accent = self.accent;

        let create_btn = btn_primary_ic("btn-new-rule", &t(&lang, "rules.new"), "Plus", accent)
            .on_click(cx.listener(|this, _, window, cx| this.open_form(None, window, cx)));

        let help_toggle = div()
            .id("rules-help-toggle")
            .flex()
            .flex_row()
            .items_center()
            .gap(px(5.))
            .px(px(8.))
            .py(px(5.))
            .rounded(RADIUS_SM)
            .text_xs()
            .text_color(rgb(if self.show_help { accent } else { TEXT_MUTED }))
            .bg(rgb(if self.show_help {
                mix_over(accent, 0.14, BG_CARD)
            } else {
                BG_TERTIARY
            }))
            .cursor_pointer()
            .hover(|style| style.text_color(rgb(TEXT_PRIMARY)))
            .child(icon("Info", 13, if self.show_help { accent } else { TEXT_MUTED }))
            .child(t(
                &lang,
                if self.show_help { "help.hide" } else { "help.show" },
            ))
            .on_click(cx.listener(|this, _, _, cx| {
                this.show_help = !this.show_help;
                cx.notify();
            }));

        let mut head = div()
            .flex()
            .flex_col()
            .child(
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
                                    .child(icon("Wand2", 18, accent))
                                    .child(
                                        div()
                                            .text_xl()
                                            .min_w_0()
                                            .truncate()
                                            .child(t(&lang, "rules.title")),
                                    ),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(TEXT_SECONDARY))
                                    .child(t(&lang, "rules.subtitle")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.))
                            .child(help_toggle)
                            .child(create_btn),
                    ),
            );

        if self.show_help {
            head = head.child(
                div()
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap(px(10.))
                    .mb(GAP_SECTION)
                    .px(px(12.))
                    .py(px(9.))
                    .rounded(RADIUS_MD)
                    .bg(rgb(mix_over(accent, 0.08, BG_CARD)))
                    .border_1()
                    .border_color(rgb(mix_over(accent, 0.25, BG_CARD)))
                    .child(icon("Info", 14, accent))
                    .child(
                        div()
                            .flex_1()
                            .text_xs()
                            .text_color(rgb(TEXT_SECONDARY))
                            .child(t_with(&lang, "rules.help", &[("ender", &self.ender)])),
                    )
                    .with_animation("rules-help-fade", fade_in(160), |el, delta| {
                        el.opacity(delta)
                    }),
            );
        }

        let mut body = div().flex().flex_col();
        if self.form.is_some() {
            body = body.child(self.render_form(window, cx));
        }
        if self.rules.is_empty() {
            body = body.child(rules_empty_state(
                &t(&lang, "rules.empty"),
                &t(&lang, "rules.empty_hint"),
            ));
        } else {
            for (idx, rule) in self.rules.iter().enumerate() {
                body = body.child(self.render_rule_card(rule, idx, cx));
            }
        }

        page_root()
            .child(head)
            .child(content_scroll("scroll-rules").child(body))
    }
}

#[cfg(test)]
mod token_wrap_tests {
    use super::*;

    #[test]
    fn short_text_passes_through_untouched() {
        assert_eq!(wrap_long_tokens("buy milk via fixup.com"), "buy milk via fixup.com");
        assert_eq!(wrap_long_tokens(""), "");
        assert_eq!(wrap_long_tokens(".frx"), ".frx");
    }

    #[test]
    fn long_urls_get_hidden_break_points() {
        let url = "https://example.com/aaaa/bbbb/cccc/dddd/eeee/ffff/gggg/hhhh";
        let wrapped = wrap_long_tokens(url);
        assert!(wrapped.contains('\u{200b}'));
        assert_eq!(wrapped.replace('\u{200b}', ""), url);
    }

    #[test]
    fn every_run_cuts_at_fixed_steps() {
        let wrapped = wrap_long_tokens(&"a".repeat(100));
        let pieces: Vec<&str> = wrapped.split('\u{200b}').collect();
        assert!(pieces.iter().all(|p| p.len() <= CODE_WRAP_TOKEN_MAX));
        let glued: String = pieces.concat();
        assert_eq!(glued.len(), 100);
    }

    #[test]
    fn spaces_reset_the_run_and_survive() {
        let wrapped = wrap_long_tokens("short short    also-short");
        assert_eq!(wrapped, "short short    also-short");
        let mixed = wrap_long_tokens(&format!("{} ok", "b".repeat(90)));
        assert!(mixed.ends_with(" ok"));
        assert!(mixed.contains('\u{200b}'));
    }
}
