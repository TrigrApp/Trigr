use crate::i18n::{t, t_with};
use crate::widgets::{
    btn_secondary_ic, circular_badge, content_scroll, icon, mix_over, page_root, BadgeTone,
    GAP_BLOCK, GAP_CONTROL, GAP_FIELD, GAP_HEADER, GAP_LIST, GAP_SECTION, BG_CARD, BG_TERTIARY,
    BORDER, RADIUS_LG, RADIUS_MD, RADIUS_SM, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use gpui::{div, prelude::*, px, rgb, Context, IntoElement, Render, Window};
use std::collections::HashMap;
use trigr_engine::stats::{load_stats, shifted_day_key, stats_path, today_key, StatsData};

pub const DAYS_IN_STRIP: usize = 14;
const STRIP_MAX_H: f32 = 96.0;
const TOP_LIST_MAX: usize = 8;

pub struct StatsView {
    lang: String,
    accent: u32,
    snapshot: StatsData,
    names: HashMap<String, String>,
    loaded_at: String,
}

fn empty_stats_icon() -> gpui::Div {
    div()
        .w(px(48.))
        .h(px(48.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(RADIUS_MD)
        .bg(rgb(BG_TERTIARY))
        .child(icon("BarChart3", 20, TEXT_MUTED))
}

fn empty_state(title: String, hint: String) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .w_full()
        .py(px(48.))
        .child(empty_stats_icon())
        .child(div().text_base().child(title))
        .child(
            div()
                .text_sm()
                .text_color(rgb(TEXT_MUTED))
                .max_w(px(340.))
                .child(hint),
        )
}

fn stat_card(label: String, value: String, accent: u32) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(GAP_FIELD)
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
                .gap(px(6.))
                .text_xs()
                .text_color(rgb(TEXT_MUTED))
                .child(label),
        )
        .child(
            div()
                .text_xl()
                .text_color(rgb(accent))
                .child(value),
        )
}

fn bar_height(value: u64, max_value: u64) -> f32 {
    if max_value == 0 || value == 0 {
        return 2.0;
    }
    if value >= max_value {
        return STRIP_MAX_H;
    }
    let ratio = value as f32 / max_value as f32;
    (STRIP_MAX_H * ratio).max(4.0)
}

impl StatsView {
    pub fn build(lang: &str, accent: u32) -> Self {
        Self {
            lang: lang.to_string(),
            accent,
            snapshot: load_stats(stats_path()),
            names: HashMap::new(),
            loaded_at: today_key(),
        }
    }

    pub fn refresh(&mut self, lang: &str, accent: u32, names: HashMap<String, String>) {
        self.lang = lang.to_string();
        self.accent = accent;
        self.snapshot = load_stats(stats_path());
        self.names = names;
        self.loaded_at = today_key();
    }

    fn strip_days(&self) -> Vec<(String, u64)> {
        (0..DAYS_IN_STRIP as i64)
            .rev()
            .map(|back| {
                let key = shifted_day_key(back);
                let value = self.snapshot.daily.get(&key).copied().unwrap_or(0);
                (key, value)
            })
            .collect()
    }

    fn top_entries(&self, prefix: &str) -> Vec<(String, u64)> {
        let mut rows: Vec<(String, u64)> = self
            .snapshot
            .per_trigger
            .iter()
            .filter(|(key, _)| key.starts_with(prefix))
            .filter_map(|(key, count)| {
                let name = self.names.get(key)?;
                let count = *count;
                Some((name.clone(), count))
            })
            .collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        rows.truncate(TOP_LIST_MAX);
        rows
    }

    fn render_strip(&self, accent: u32) -> gpui::Div {
        let days = self.strip_days();
        let max_value = days.iter().map(|(_, v)| *v).max().unwrap_or(0);
        let today = today_key();
        let strip = div()
            .flex()
            .flex_row()
            .items_end()
            .gap(px(4.))
            .h(px(STRIP_MAX_H + 18.0));
        let strip = days.into_iter().enumerate().fold(strip, |acc, (i, (key, value))| {
            let height = bar_height(value, max_value);
            let is_today = key == today;
            let bar_color = if is_today {
                accent
            } else if value > 0 {
                mix_over(accent, 0.22, BG_CARD)
            } else {
                BG_TERTIARY
            };
            let label = if i % 3 == 0 || is_today {
                format!("{}-{}", &key[5..7], &key[8..10])
            } else {
                String::new()
            };
            acc.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(3.))
                    .child(
                        div()
                            .w_full()
                            .h(px(height))
                            .rounded(RADIUS_SM)
                            .bg(rgb(bar_color)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(if is_today { accent } else { TEXT_MUTED }))
                            .child(if label.is_empty() {
                                " ".to_string()
                            } else {
                                label
                            }),
                    ),
            )
        });
        strip
    }

    fn top_row(&self, name: String, count: u64, accent: u32) -> gpui::Div {
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(GAP_CONTROL)
            .py(px(5.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .text_color(rgb(TEXT_PRIMARY))
                    .child(name),
            )
            .child(circular_badge(count as usize, BadgeTone::Muted, accent))
    }
}

impl Render for StatsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang.clone();
        let accent = self.accent;
        let snapshot = &self.snapshot;
        let data = snapshot.clone();
        let loaded_total = data.total;
        let is_empty = loaded_total == 0 && data.per_trigger.is_empty();

        let refresh_btn =
            btn_secondary_ic("stats-refresh", &t(&lang, "stats.refresh"), "RefreshCw")
                .on_click(cx.listener(|this, _, _, cx| {
                    let lang = this.lang.clone();
                    let names = this.names.clone();
                    this.refresh(&lang, this.accent, names);
                    cx.notify();
                }));

        let header = div()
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
                            .child(icon("BarChart3", 18, accent))
                            .child(div().text_xl().min_w_0().truncate().child(t(&lang, "stats.title"))),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(TEXT_SECONDARY))
                            .child(t_with(&lang, "stats.subtitle", &[("day", &self.loaded_at)])),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(GAP_CONTROL)
                    .child(refresh_btn),
            );

        let mut body = div().flex().flex_col();
        if is_empty {
            body = body.child(empty_state(
                t(&lang, "stats.empty"),
                t(&lang, "stats.empty_hint"),
            ));
            return page_root().child(header).child(
                content_scroll("scroll-stats").child(body),
            );
        }

        body = body
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(GAP_CONTROL)
                    .children(vec![
                        stat_card(
                            t(&lang, "stats.total"),
                            data.total.to_string(),
                            accent,
                        ),
                        stat_card(t(&lang, "stats.today"), data.today_count().to_string(), accent),
                        stat_card(
                            t(&lang, "stats.chars"),
                            data.chars_replaced.to_string(),
                            accent,
                        ),
                    ]),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .rounded(RADIUS_LG)
                    .bg(rgb(BG_CARD))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .p(px(16.))
                    .mt(GAP_SECTION)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.))
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .mb(GAP_BLOCK)
                            .child(t_with(
                                &lang,
                                "stats.days_hint",
                                &[("n", &DAYS_IN_STRIP.to_string())],
                            )),
                    )
                    .child(self.render_strip(accent)),
            );

        let trigger_rows = self.top_entries("t:");
        let rule_rows = self.top_entries("r:");
        let mut card = div()
            .flex()
            .flex_col()
            .rounded(RADIUS_LG)
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .p(px(16.))
            .mt(GAP_SECTION)
            .mb(GAP_BLOCK)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.))
                    .text_xs()
                    .text_color(rgb(TEXT_MUTED))
                    .mb(GAP_LIST)
                    .child(t(&lang, "stats.top")),
            );
        if rule_rows.is_empty() {
            for (name, count) in trigger_rows.iter().chain(rule_rows.iter()) {
                card = card.child(self.top_row(name.clone(), *count, accent));
            }
            body = body.child(card);
        } else {
            for (name, count) in &trigger_rows {
                card = card.child(self.top_row(name.clone(), *count, accent));
            }
            body = body.child(card);
        }
        if !rule_rows.is_empty() {
            let mut rule_card = div()
                .flex()
                .flex_col()
                .rounded(RADIUS_LG)
                .bg(rgb(BG_CARD))
                .border_1()
                .border_color(rgb(BORDER))
                .p(px(16.))
                .mt(GAP_SECTION)
                .mb(GAP_BLOCK)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.))
                        .text_xs()
                        .text_color(rgb(TEXT_MUTED))
                        .mb(GAP_LIST)
                        .child(t(&lang, "stats.top_rules")),
                );
            for (name, count) in &rule_rows {
                rule_card = rule_card.child(self.top_row(name.clone(), *count, accent));
            }
            body = body.child(rule_card);
        }

        page_root().child(header).child(
            content_scroll("scroll-stats").child(body),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_height_scales_between_min_and_max() {
        assert_eq!(bar_height(0, 0), 2.0);
        assert_eq!(bar_height(5, 0), 2.0);
        assert_eq!(bar_height(10, 10), STRIP_MAX_H);
        let mid = bar_height(5, 10);
        assert!(mid > 4.0 && mid < STRIP_MAX_H);
        assert_eq!(bar_height(11, 10), STRIP_MAX_H);
    }

    #[test]
    fn top_entries_sort_by_count_then_name() {
        let mut view = StatsView {
            lang: "en".to_string(),
            accent: 0,
            snapshot: StatsData::default(),
            names: HashMap::new(),
            loaded_at: String::new(),
        };
        view.snapshot.per_trigger.insert("t:a".into(), 3);
        view.snapshot.per_trigger.insert("t:b".into(), 9);
        view.snapshot.per_trigger.insert("t:gone".into(), 4);
        view.snapshot.per_trigger.insert("r:zz".into(), 3);
        view.names.insert("t:a".into(), "alpha".into());
        view.names.insert("t:b".into(), "beta".into());
        view.names.insert("r:zz".into(), "Zulu rule".into());
        let rows = view.top_entries("t:");
        assert_eq!(
            rows,
            vec![("beta".to_string(), 9), ("alpha".to_string(), 3)]
        );
        let rule_rows = view.top_entries("r:");
        assert_eq!(rule_rows, vec![("Zulu rule".to_string(), 3)]);
    }

    #[test]
    fn strip_days_covers_the_last_fourteen_slots() {
        let view = StatsView {
            lang: "en".to_string(),
            accent: 0,
            snapshot: StatsData::default(),
            names: HashMap::new(),
            loaded_at: String::new(),
        };
        let days = view.strip_days();
        assert_eq!(days.len(), DAYS_IN_STRIP);
        assert_eq!(days.last().unwrap().0, today_key());
    }
}
