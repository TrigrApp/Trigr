use crate::i18n::{t, t_with};
use crate::widgets::{
    btn_primary_ic, content_scroll, edit_shell, field_label, icon, mix_over, page_root,
    GAP_CONTROL, GAP_FIELD, GAP_HEADER, GAP_LIST, GAP_SECTION, BG_CARD, BG_INPUT, BG_TERTIARY,
    BORDER, CODE_FONT, RADIUS_LG, RADIUS_MD, RADIUS_PILL, PAD_CARD_X, PAD_CARD_Y, PAD_FORM,
    TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, SUCCESS,
};
use gpui::{actions, div, prelude::*, px, rgb, Context, Entity, IntoElement, Render, Window};
use std::time::Instant;
use trigr_engine::TriggerManager;

pub const ROUNDS_PER_SESSION: usize = 10;
const CORRECT_FLASH_MS: u128 = 1400;

actions!(trainer_view, [SubmitAnswer, EndDrill]);

#[derive(Clone, Copy, PartialEq, Eq)]
enum TrainerPhase {
    Idle,
    Active,
    Done,
}

struct DeckItem {
    label: String,
    preview: String,
    answer: String,
}

struct Feedback {
    correct: bool,
    text: String,
    at: Instant,
}

pub struct TrainerView {
    manager: TriggerManager,
    lang: String,
    accent: u32,
    ender: String,
    settings_best: u32,
    phase: TrainerPhase,
    deck: Vec<DeckItem>,
    round: usize,
    input: Entity<crate::widgets::LineEditor>,
    seed: u64,
    round_at: Option<Instant>,
    streak: usize,
    best_this: usize,
    times_ms: Vec<u64>,
    missed: usize,
    feedback: Option<Feedback>,
    deck_ready: bool,
}

fn fresh_seed() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15);
    let seed = nanos ^ ((std::process::id() as u64) << 32);
    if seed == 0 {
        0x9E37_79B9_7F4A_7C15
    } else {
        seed
    }
}

fn mix_seed(seed: u64) -> u64 {
    let mut x = seed;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    x
}

fn pick_index(seed: &mut u64, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    *seed = mix_seed(*seed).max(1);
    (*seed % len as u64) as usize
}

pub fn answer_matches(input: &str, expected: &str, ender: &str) -> bool {
    if ender.is_empty() {
        return input == expected;
    }
    let stripped = input.strip_suffix(ender).unwrap_or(input);
    stripped == expected
}

fn empty_target(title: String, hint: String) -> gpui::Div {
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
                .child(icon("Target", 20, TEXT_MUTED)),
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

fn score_chip(label: String, value: String, strong: bool, accent: u32) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(3.))
        .child(
            div()
                .h(px(16.))
                .text_xs()
                .text_color(rgb(TEXT_MUTED))
                .child(label),
        )
        .child(
            div()
                .h(px(22.))
                .flex()
                .items_center()
                .text_sm()
                .text_color(rgb(if strong { accent } else { TEXT_PRIMARY }))
                .child(value),
        )
}

impl TrainerView {
    pub fn build(
        manager: TriggerManager,
        lang: &str,
        accent: u32,
        ender: &str,
        best_streak: u32,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = crate::widgets::LineEditor::entity(
            false,
            &t(lang, "trainer.input_placeholder"),
            "",
            1,
            cx,
        );
        Self {
            manager,
            lang: lang.to_string(),
            accent,
            ender: ender.to_string(),
            settings_best: best_streak,
            phase: TrainerPhase::Idle,
            deck: Vec::new(),
            round: 0,
            input,
            seed: fresh_seed(),
            round_at: None,
            streak: 0,
            best_this: 0,
            times_ms: Vec::new(),
            missed: 0,
            feedback: None,
            deck_ready: false,
        }
    }

    pub fn sync_view(&mut self, lang: &str, accent: u32, ender: &str) {
        self.lang = lang.to_string();
        self.accent = accent;
        self.ender = ender.to_string();
        self.settings_best = crate::settings::AppSettings::load().best_streak;
    }

    fn eligible_triggers(&self) -> Vec<trigr_engine::Trigger> {
        self.manager
            .get_enabled_triggers()
            .into_iter()
            .filter(|trigger| {
                !trigger.trigger_text.trim().is_empty() && trigger.image.is_none()
            })
            .collect()
    }

    fn persist_best(&mut self) {
        let candidate = self.best_this as u32;
        if candidate <= self.settings_best {
            return;
        }
        self.settings_best = candidate;
        let mut settings = crate::settings::AppSettings::load();
        settings.best_streak = candidate;
        settings.save();
    }

    fn build_deck(&mut self) {
        let candidates = self.eligible_triggers();
        self.deck.clear();
        if candidates.is_empty() {
            self.deck_ready = false;
            return;
        }
        for _ in 0..ROUNDS_PER_SESSION {
            let idx = pick_index(&mut self.seed, candidates.len());
            let trigger = &candidates[idx];
            let preview = self.manager.resolve_replacement(trigger);
            let label = trigger.category.clone();
            self.deck.push(DeckItem {
                label,
                preview,
                answer: trigger.trigger_text.clone(),
            });
        }
        self.deck_ready = true;
    }

    fn latest_avg_ms(&self) -> u64 {
        if self.times_ms.is_empty() {
            return 0;
        }
        let total: u64 = self.times_ms.iter().sum();
        total / self.times_ms.len() as u64
    }

    fn best_shown(&self) -> usize {
        self.best_this.max(self.settings_best as usize)
    }

    fn start_drill(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.build_deck();
        if !self.deck_ready {
            cx.notify();
            return;
        }
        self.phase = TrainerPhase::Active;
        self.round = 0;
        self.streak = 0;
        self.best_this = 0;
        self.times_ms.clear();
        self.missed = 0;
        self.feedback = None;
        self.seed = fresh_seed();
        self.begin_round(window, cx);
    }

    fn begin_round(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.round_at = Some(Instant::now());
        self.input.update(cx, |editor, cx| {
            editor.set_text("");
            cx.notify();
        });
        let handle = self.input.read(cx).handle();
        window.focus(&handle, cx);
        cx.notify();
    }

    fn submit_answer(
        &mut self,
        _: &SubmitAnswer,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.phase != TrainerPhase::Active {
            return;
        }
        let Some(item) = self.deck.get(self.round) else {
            return;
        };
        let typed = self.input.read(cx).text().to_string();
        if typed.trim().is_empty() {
            return;
        }
        let correct = answer_matches(&typed, &item.answer, &self.ender);
        if correct {
            let ms = self
                .round_at
                .map(|at| at.elapsed().as_millis().min(u128::from(u64::MAX)) as u64)
                .unwrap_or(0);
            self.times_ms.push(ms);
            self.streak += 1;
            if self.streak > self.best_this {
                self.best_this = self.streak;
                self.persist_best();
            }
            self.feedback = Some(Feedback {
                correct: true,
                text: t_with(&self.lang, "trainer.correct", &[("ms", &ms.to_string())]),
                at: Instant::now(),
            });
        } else {
            self.missed += 1;
            self.streak = 0;
            self.feedback = Some(Feedback {
                correct: false,
                text: item.answer.clone(),
                at: Instant::now(),
            });
        }
        self.advance(window, cx);
    }

    fn advance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.persist_best();
        self.round += 1;
        if self.round >= self.deck.len() {
            self.phase = TrainerPhase::Done;
            self.round_at = None;
            cx.notify();
            return;
        }
        self.begin_round(window, cx);
    }

    fn end_drill(&mut self, _: &EndDrill, _window: &mut Window, cx: &mut Context<Self>) {
        match self.phase {
            TrainerPhase::Active => {
                self.persist_best();
                self.phase = TrainerPhase::Done;
            }
            TrainerPhase::Done => self.phase = TrainerPhase::Idle,
            TrainerPhase::Idle => {}
        }
        cx.notify();
    }

    fn score_strip(&self) -> gpui::Div {
        let lang = self.lang.clone();
        let accent = self.accent;
        let avg_label = self.latest_avg_ms();
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(GAP_HEADER)
            .min_h(px(64.))
            .rounded(RADIUS_LG)
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .px(PAD_CARD_X)
            .py(px(14.))
            .children(vec![
                score_chip(
                    t(&lang, "trainer.streak"),
                    self.streak.to_string(),
                    self.streak > 0,
                    accent,
                ),
                score_chip(
                    t(&lang, "trainer.best"),
                    self.best_shown().to_string(),
                    self.best_shown() > 0,
                    accent,
                ),
                score_chip(
                    t(&lang, "trainer.avg"),
                    format!("{avg_label} ms"),
                    false,
                    accent,
                ),
            ])
    }

    fn feedback_row(&self) -> Option<gpui::Div> {
        let feedback = self.feedback.as_ref()?;
        if feedback.correct && feedback.at.elapsed().as_millis() > CORRECT_FLASH_MS {
            return None;
        }
        let lang = self.lang.clone();
        let accent = self.accent;
        let bg = if feedback.correct {
            mix_over(SUCCESS, 0.2, BG_CARD)
        } else {
            mix_over(0xef4444, 0.18, BG_CARD)
        };
        let icon_name = if feedback.correct { "Check" } else { "X" };
        Some(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(GAP_CONTROL)
                .rounded(RADIUS_MD)
                .bg(rgb(bg))
                .border_1()
                .border_color(rgb(BORDER))
                .px(PAD_CARD_X)
                .py(PAD_CARD_Y)
                .child(icon(
                    icon_name,
                    14,
                    if feedback.correct { SUCCESS } else { accent },
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_sm()
                        .text_color(rgb(TEXT_PRIMARY))
                        .child(if feedback.correct {
                            feedback.text.clone()
                        } else {
                            t(&lang, "trainer.miss")
                        }),
                )
                .when(!feedback.correct, |row| {
                    row.child(
                        div()
                            .text_sm()
                            .font_family(CODE_FONT)
                            .text_color(rgb(TEXT_PRIMARY))
                            .child(feedback.text.clone()),
                    )
                }),
        )
    }

    fn render_active(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.lang.clone();
        let accent = self.accent;
        let input_focused = self.input.read(cx).is_focused(window);
        let round_display = (self.round + 1).min(self.deck.len().max(1));
        let round_label = t_with(
            &lang,
            "trainer.round",
            &[("n", &round_display.to_string()), ("total", &self.deck.len().to_string())],
        );
        let mut card = div()
            .flex()
            .flex_col()
            .w_full()
            .rounded(RADIUS_LG)
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .p(PAD_FORM)
            .gap(GAP_SECTION)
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
                            .gap(px(8.))
                            .child(icon("Target", 16, accent))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(TEXT_SECONDARY))
                                    .child(round_label),
                            ),
                    )
                    .children(
                        self.deck
                            .get(self.round)
                            .filter(|item| !item.label.trim().is_empty())
                            .map(|item| {
                                div()
                                    .pl(px(7.))
                                    .pr(px(10.))
                                    .rounded(RADIUS_PILL)
                                    .text_xs()
                                    .text_color(rgb(accent))
                                    .bg(rgb(mix_over(accent, 0.14, BG_CARD)))
                                    .child(item.label.clone())
                            }),
                    ),
            );
        if let Some(item) = self.deck.get(self.round) {
            card = card
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(GAP_FIELD)
                        .child(field_label(&lang, "trainer.prompt", "Eye"))
                        .child(
                            div()
                                .id("trainer-preview")
                                .rounded(RADIUS_MD)
                                .bg(rgb(BG_INPUT))
                                .border_1()
                                .border_color(rgb(BORDER))
                                .px(PAD_CARD_X)
                                .py(PAD_CARD_Y)
                                .font_family(CODE_FONT)
                                .text_sm()
                                .text_color(rgb(TEXT_PRIMARY))
                                .max_h(px(120.))
                                .overflow_y_scroll()
                                .children(item.preview.split('\n').map(|line| {
                                    div().child(if line.is_empty() {
                                        " ".to_string()
                                    } else {
                                        line.to_string()
                                    })
                                })),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(TEXT_MUTED))
                                .child(t(&lang, "trainer.prompt_hint")),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(GAP_FIELD)
                        .child(field_label(&lang, "trainer.answer", "Keyboard"))
                        .child(
                            edit_shell(
                                cx,
                                self.input.clone(),
                                input_focused,
                                accent,
                                "trainer-input",
                            )
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(TEXT_MUTED))
                                .child(t(&lang, "trainer.keys_hint")),
                        ),
                );
        }
        let feedback_holder = div()
            .flex()
            .flex_col()
            .gap(GAP_LIST)
            .children(self.feedback_row().map(|row| row.into_any_element()));
        div()
            .flex()
            .flex_col()
            .gap(GAP_SECTION)
            .child(self.score_strip())
            .child(feedback_holder)
            .child(card)
    }
    fn render_idle(&self, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.lang.clone();
        let accent = self.accent;
        div()
            .flex()
            .flex_col()
            .gap(GAP_SECTION)
            .child(self.score_strip())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(GAP_SECTION)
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
                            .gap(px(8.))
                            .child(icon("Target", 16, accent))
                            .child(div().text_lg().child(t(&lang, "trainer.title"))),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(TEXT_SECONDARY))
                            .max_w(px(520.))
                            .child(t(&lang, "trainer.intro")),
                    )
                    .child(
                        btn_primary_ic("trainer-start", &t(&lang, "trainer.start"), "Play", accent)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.start_drill(window, cx)
                            })),
                    ),
            )
    }

    fn render_done(&self, cx: &Context<Self>) -> impl IntoElement {
        let lang = self.lang.clone();
        let accent = self.accent;
        let correct = self.times_ms.len();
        let total = self.deck.len();
        let summary_avg = if self.times_ms.is_empty() {
            t(&lang, "trainer.summary_no_correct")
        } else {
            t_with(
                &lang,
                "trainer.summary_avg",
                &[("n", &self.latest_avg_ms().to_string())],
            )
        };
        div()
            .flex()
            .flex_col()
            .gap(GAP_SECTION)
            .child(self.score_strip())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(GAP_SECTION)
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
                            .gap(px(8.))
                            .child(icon("Target", 16, accent))
                            .child(div().text_lg().child(t(&lang, "trainer.summary_title"))),
                    )
                    .child(
                        div()
                            .text_base()
                            .text_color(rgb(if correct * 2 >= total && total > 0 {
                                SUCCESS
                            } else {
                                TEXT_PRIMARY
                            }))
                            .child(t_with(
                                &lang,
                                "trainer.summary_score",
                                &[
                                    ("correct", &correct.to_string()),
                                    ("total", &total.to_string()),
                                ],
                            )),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(TEXT_SECONDARY))
                            .child(summary_avg),
                    )
                    .child(
                        btn_primary_ic(
                            "trainer-again",
                            &t(&lang, "trainer.play_again"),
                            "Play",
                            accent,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.start_drill(window, cx)
                        })),
                    ),
            )
    }
}

impl Render for TrainerView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let lang = self.lang.clone();
        let accent = self.accent;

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
                            .child(icon("Target", 18, accent))
                            .child(
                                div()
                                    .text_xl()
                                    .min_w_0()
                                    .truncate()
                                    .child(t(&lang, "trainer.title")),
                            ),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(TEXT_SECONDARY))
                            .child(t(&lang, "trainer.subtitle")),
                    ),
            );

        let has_triggers = !self.eligible_triggers().is_empty();
        let body = if !has_triggers {
            empty_target(
                t(&lang, "trainer.empty"),
                t(&lang, "trainer.empty_hint"),
            )
            .into_any_element()
        } else {
            match self.phase {
                TrainerPhase::Idle => self.render_idle(cx).into_any_element(),
                TrainerPhase::Active => self.render_active(window, cx).into_any_element(),
                TrainerPhase::Done => self.render_done(cx).into_any_element(),
            }
        };

        page_root()
            .key_context("Trainer")
            .on_action(cx.listener(Self::submit_answer))
            .on_action(cx.listener(Self::end_drill))
            .text_color(rgb(TEXT_PRIMARY))
            .child(header)
            .child(content_scroll("scroll-trainer").child(
                div().flex().flex_col().gap(GAP_SECTION).child(body),
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answer_requires_exact_trigger_text() {
        assert!(answer_matches(";email", ";email", "!"));
        assert!(answer_matches(";email!", ";email", "!"));
        assert!(answer_matches("note", "note", "\n"));
        assert!(!answer_matches(";email ", ";email", "!"));
        assert!(!answer_matches(";mail", ";email", "!"));
        assert!(!answer_matches(";email!!", ";email", "!"));
    }

    #[test]
    fn empty_ender_falls_back_to_plain_compare() {
        assert!(answer_matches("hi", "hi", ""));
        assert!(!answer_matches("hi", "ho", ""));
    }

    #[test]
    fn pick_index_stays_in_range_and_wanders() {
        let mut seed = fresh_seed();
        assert_ne!(seed, 0);
        for _ in 0..64 {
            let idx = pick_index(&mut seed, 5);
            assert!(idx < 5);
        }
        assert_eq!(pick_index(&mut seed, 0), 0);
    }

    #[test]
    fn mixed_seed_never_lands_on_zero() {
        let mut seed = fresh_seed();
        for _ in 0..32 {
            seed = mix_seed(seed).max(1);
            assert_ne!(seed, 0);
        }
    }
}
