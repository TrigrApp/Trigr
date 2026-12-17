use crate::i18n::t;
use crate::widgets::{
    content_scroll, mix_over, search_compact, LineEditor, BG_CARD, BG_HOVER, BG_INPUT, BORDER,
    RADIUS_MD, RADIUS_PILL, RADIUS_SM, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use gpui::{
    actions, div, ease_out_quint, prelude::*, px, rgb, Animation, AnimationExt, Bounds, Context,
    DisplayId, Entity, Pixels, SharedString, Window, WindowBackgroundAppearance, WindowBounds,
    WindowHandle, WindowKind, WindowOptions,
};
use std::sync::Arc;
use std::time::{Duration, Instant};
use trigr_engine::{Expander, LauncherMatch};

pub const LAUNCHER_W: f32 = 460.0;
pub const LAUNCHER_H: f32 = 340.0;
const OPEN_FOCUS_GRACE_MS: u64 = 450;
const DEFAULT_LAUNCHER_ACCENT: u32 = 0x8b5cf6;

actions!(launcher, [SelectNext, SelectPrev, Commit, Cancel]);

pub struct LauncherPopup {
    expander: Arc<Expander>,
    editor: Entity<LineEditor>,
    matches: Vec<LauncherMatch>,
    selected: usize,
    lang: String,
    accent: u32,
    opened: Instant,
    listening: bool,
    focused: bool,
}

impl LauncherPopup {
    pub fn build(
        cx: &mut Context<Self>,
        expander: Arc<Expander>,
        lang: String,
        accent: u32,
    ) -> Self {
        let placeholder = t(&lang, "launcher.placeholder");
        let editor = LineEditor::entity(false, &placeholder, "", 1, cx);
        editor.update(cx, |ed, _| {
            ed.font_px = Some(14.0);
            ed.line_h_px = Some(20.0);
        });
        let mut view = Self {
            expander,
            editor: editor.clone(),
            matches: Vec::new(),
            selected: 0,
            lang,
            accent,
            opened: Instant::now(),
            listening: false,
            focused: false,
        };
        view.refresh(cx);
        cx.observe(&editor, |this, _, cx| this.refresh(cx))
            .detach();
        view
    }

    pub fn centered_window_options(
        cx: &gpui::App,
        cursor_x: i32,
        cursor_y: i32,
    ) -> (Option<DisplayId>, Option<Bounds<Pixels>>) {
        window_centered_in_work_area(cx, cursor_x, cursor_y, LAUNCHER_W, LAUNCHER_H)
    }

    pub fn options(
        display_id: Option<DisplayId>,
        bounds: Option<Bounds<Pixels>>,
    ) -> WindowOptions {
        WindowOptions {
            window_bounds: bounds.map(WindowBounds::Windowed),
            titlebar: None,
            focus: true,
            show: true,
            kind: WindowKind::PopUp,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            display_id,
            window_min_size: None,
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        }
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let query = self.editor.read(cx).text().trim().to_string();
        self.matches = self.expander.launcher_search(&query, 9);
        if self.selected >= self.matches.len() {
            self.selected = self.matches.len().saturating_sub(1);
        }
        cx.notify();
    }

    fn select_next(&mut self, _: &SelectNext, _: &mut Window, cx: &mut Context<Self>) {
        if self.matches.is_empty() {
            return;
        }
        self.selected = (self.selected + 1) % self.matches.len();
        cx.notify();
    }

    fn select_prev(&mut self, _: &SelectPrev, _: &mut Window, cx: &mut Context<Self>) {
        if self.matches.is_empty() {
            return;
        }
        self.selected = (self.selected + self.matches.len() - 1) % self.matches.len();
        cx.notify();
    }

    fn cancel(&mut self, _: &Cancel, window: &mut Window, _: &mut Context<Self>) {
        window.remove_window();
    }

    fn commit(&mut self, _: &Commit, window: &mut Window, cx: &mut Context<Self>) {
        let Some(m) = self.matches.get(self.selected) else {
            return;
        };
        let typed = launcher_inject_text(m, self.expander.ender());
        let expander = Arc::clone(&self.expander);
        window.remove_window();
        cx.spawn(async move |_, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(120))
                .await;
            expander.launcher_fire(&typed);
        })
        .detach();
    }

    fn on_row_click(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected = index;
        self.commit(&Commit, window, cx);
    }
}

impl Render for LauncherPopup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.listening {
            self.listening = true;
            cx.observe_window_activation(window, |this, window, cx| {
                if this.opened.elapsed() > Duration::from_millis(OPEN_FOCUS_GRACE_MS)
                    && !window.is_window_active()
                {
                    window.remove_window();
                    cx.notify();
                }
            })
            .detach();
        }
        if !self.focused {
            self.focused = true;
            let fh = self.editor.read(cx).handle();
            window.focus(&fh, cx);
        }
        let lang = self.lang.clone();
        let accent = self.accent;
        let selected = self.selected;

        let list = content_scroll("launcher-list")
            .gap(px(2.))
            .children(self.matches.iter().enumerate().map(|(i, m)| {
                let chip_label = if m.args_mode {
                    Some(t(&lang, "launcher.args_tag"))
                } else if m.is_rule {
                    Some(t(&lang, "launcher.chip_rule"))
                } else {
                    None
                };
                let detail = if m.name.is_empty() {
                    m.replacement.clone()
                } else {
                    m.name.clone()
                };
                let is_selected = i == selected;
                let row = div()
                    .id(SharedString::from(format!("launcher-row-{i}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .px(px(8.))
                    .py(px(6.))
                    .rounded(RADIUS_SM)
                    .text_sm()
                    .text_color(rgb(TEXT_PRIMARY))
                    .cursor_pointer()
                    .when(!is_selected, |el| el.hover(|style| style.bg(rgb(BG_HOVER))))
                    .when(is_selected, |el| el.bg(rgb(mix_over(accent, 0.13, BG_CARD))))
                    .child(
                        div()
                            .w(px(3.))
                            .h(px(14.))
                            .flex_shrink_0()
                            .rounded(px(2.))
                            .when(is_selected, |el| el.bg(rgb(accent))),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .max_w(px(180.))
                            .font_family(crate::widgets::CODE_FONT)
                            .text_xs()
                            .pl(px(7.))
                            .pr(px(10.))
                            .py(px(1.))
                            .rounded(RADIUS_PILL)
                            .bg(rgb(mix_over(accent, 0.15, BG_CARD)))
                            .text_color(rgb(accent))
                            .truncate()
                            .child(m.trigger_text.clone()),
                    );
                let row = if detail.is_empty() {
                    row.child(div().flex_1())
                } else {
                    row.child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.))
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(div().flex_shrink_0().child("·"))
                            .child(div().flex_1().min_w_0().truncate().child(detail)),
                    )
                };
                let row = if let Some(chip) = chip_label {
                    row.child(
                        div()
                            .flex_shrink_0()
                            .text_xs()
                            .pl(px(7.))
                            .pr(px(10.))
                            .py(px(1.))
                            .rounded(RADIUS_PILL)
                            .bg(rgb(crate::widgets::BG_TERTIARY))
                            .text_color(rgb(TEXT_SECONDARY))
                            .child(chip),
                    )
                } else {
                    row
                };
                row.on_click(cx.listener(move |this, _, window, cx| {
                    this.on_row_click(i, window, cx)
                }))
                .with_animation(
                    SharedString::from(format!("launcher-row-enter-{i}")),
                    Animation::new(Duration::from_millis(150)).with_easing(ease_out_quint()),
                    move |el, delta| el.opacity(delta),
                )
            }));

        let list = if self.matches.is_empty() {
            content_scroll("launcher-list").child(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .py(px(24.))
                    .text_xs()
                    .text_color(rgb(TEXT_MUTED))
                    .child(t(&lang, "launcher.empty")),
            )
        } else {
            list
        };

        div()
            .key_context("Launcher")
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .p(px(8.))
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .rounded(RADIUS_MD)
            .on_action(cx.listener(Self::select_next))
            .on_action(cx.listener(Self::select_prev))
            .on_action(cx.listener(Self::commit))
            .on_action(cx.listener(Self::cancel))
            .with_animation(
                "launcher-window-enter",
                Animation::new(Duration::from_millis(150)).with_easing(ease_out_quint()),
                move |el, delta| el.opacity(delta).mt(px(6. * (1.0 - delta))),
            )
            .child(search_compact(
                self.editor.clone(),
                self.editor.read(cx).is_focused(window),
                accent,
            ))
            .child(list)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(14.))
                    .text_xs()
                    .text_color(rgb(TEXT_MUTED))
                    .child(hint_row(&lang, "↑↓", "launcher.hint_move"))
                    .child(hint_row(&lang, "↵", "launcher.hint_launch"))
                    .child(hint_row(&lang, "esc", "launcher.hint_close")),
            )
    }
}

fn hint_row(lang: &str, key: &str, label_key: &str) -> gpui::Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .px(px(5.))
                .py(px(1.))
                .rounded(RADIUS_SM)
                .bg(rgb(BG_INPUT))
                .border_1()
                .border_color(rgb(BORDER))
                .text_color(rgb(TEXT_SECONDARY))
                .child(key.to_string()),
        )
        .child(t(lang, label_key))
}

pub fn launcher_inject_text(m: &LauncherMatch, ender: char) -> String {
    if m.args_mode {
        format!("{}{}", m.trigger_text, ender)
    } else {
        m.trigger_text.clone()
    }
}

#[derive(Debug)]
pub enum RecordOutcome {
    Combo(u32),
    Ignored,
    Cancelled,
}

pub fn record_outcome(ctrl: bool, alt: bool, shift: bool, win: bool, key: &str) -> RecordOutcome {
    if key == "escape" {
        return RecordOutcome::Cancelled;
    }
    match trigr_engine::launcher::launcher_combo_from_keystroke(ctrl, alt, shift, win, key) {
        Some(packed) => RecordOutcome::Combo(packed),
        None => RecordOutcome::Ignored,
    }
}

pub fn launcher_combo_chips(lang: &str, combo: &str) -> Vec<String> {
    match trigr_engine::launcher::launcher_combo_parse(combo) {
        None => vec![combo.to_string()],
        Some(packed) => trigr_engine::launcher::launcher_combo_tokens(packed)
            .into_iter()
            .map(|tok| match tok.as_str() {
                "Ctrl" => t(lang, "hk.ctrl"),
                "Alt" => t(lang, "hk.alt"),
                "Shift" => t(lang, "hk.shift"),
                "Win" => t(lang, "hk.win"),
                "Space" => t(lang, "hk.space"),
                other => glyph_label(other).unwrap_or_else(|| other.to_string()),
            })
            .collect(),
    }
}

fn glyph_label(token: &str) -> Option<String> {
    match token {
        "Minus" => Some("-"),
        "Equal" => Some("="),
        "Comma" => Some(","),
        "Period" => Some("."),
        "Slash" => Some("/"),
        "Semicolon" => Some(";"),
        "Quote" => Some("'"),
        "Backquote" => Some("`"),
        "Backslash" => Some("\\"),
        "BracketLeft" => Some("["),
        "BracketRight" => Some("]"),
        _ => None,
    }
    .map(str::to_string)
}

pub fn open_launcher_window(
    cx: &mut gpui::App,
    expander: Arc<Expander>,
    lang: &str,
    accent: u32,
    cursor_x: i32,
    cursor_y: i32,
) -> gpui::Task<gpui::Result<WindowHandle<LauncherPopup>>> {
    let accent = if accent == 0 {
        DEFAULT_LAUNCHER_ACCENT
    } else {
        accent
    };
    let (display_id, bounds) = LauncherPopup::centered_window_options(cx, cursor_x, cursor_y);
    let lang = lang.to_string();
    cx.open_window(LauncherPopup::options(display_id, bounds), move |_, cx| {
        cx.new(|cx| LauncherPopup::build(cx, expander, lang, accent))
    })
}

fn window_centered_in_work_area(
    cx: &gpui::App,
    cursor_x: i32,
    cursor_y: i32,
    w: f32,
    h: f32,
) -> (Option<DisplayId>, Option<Bounds<Pixels>>) {
    use windows_sys::Win32::{
        Foundation::POINT,
        Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTONEAREST},
    };
    let pt = POINT {
        x: cursor_x,
        y: cursor_y,
    };
    let monitor = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
    let display_id = if monitor.is_null() {
        None
    } else {
        Some(DisplayId::new(monitor as usize as u64))
    };
    let picked = match display_id
        .and_then(|display_id| cx.displays().into_iter().find(|d| d.id() == display_id))
    {
        Some(display) => (display, display_id),
        None => match cx.primary_display() {
            Some(display) => (display, None),
            None => return (None, None),
        },
    };
    let (display, display_id) = picked;
    let visible = display.visible_bounds();
    let left = visible.left().as_f32();
    let top = visible.top().as_f32();
    let right = visible.right().as_f32();
    let bottom = visible.bottom().as_f32();
    let area_w = (right - left).max(w);
    let area_h = (bottom - top).max(h);
    let mut origin_x = left + (area_w - w) / 2.;
    let mut origin_y = top + (area_h - h) / 2.;
    if origin_x + w > right {
        origin_x = right - w;
    }
    if origin_y + h > bottom {
        origin_y = bottom - h;
    }
    if origin_x < left {
        origin_x = left;
    }
    if origin_y < top {
        origin_y = top;
    }
    (
        display_id,
        Some(Bounds {
            origin: gpui::point(px(origin_x), px(origin_y)),
            size: gpui::size(px(w), px(h)),
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use trigr_engine::LauncherMatch;

    fn m(text: &str, args: bool) -> LauncherMatch {
        LauncherMatch {
            trigger_text: text.to_string(),
            name: String::new(),
            args_mode: args,
            is_rule: false,
            replacement: String::new(),
            score: 0,
        }
    }

    #[test]
    fn plain_triggers_inject_trigger_text_only() {
        assert_eq!(launcher_inject_text(&m("addr", false), '!'), "addr");
    }

    #[test]
    fn args_triggers_inject_trigger_plus_ender() {
        assert_eq!(launcher_inject_text(&m("note", true), '!'), "note!");
    }

    #[test]
    fn recorder_accepts_modifier_combos_and_f_keys() {
        assert!(matches!(
            record_outcome(true, false, true, false, "j"),
            RecordOutcome::Combo(packed) if packed > 0
        ));
        assert!(matches!(
            record_outcome(true, false, false, false, "j"),
            RecordOutcome::Combo(packed) if packed > 0
        ));
        assert!(matches!(
            record_outcome(false, false, false, false, "f5"),
            RecordOutcome::Combo(packed) if packed > 0
        ));
        assert!(matches!(
            record_outcome(false, false, false, true, "space"),
            RecordOutcome::Combo(packed) if packed > 0
        ));
        assert!(matches!(
            record_outcome(true, false, false, false, "!"),
            RecordOutcome::Combo(packed) if packed > 0
        ));
    }

    #[test]
    fn recorder_rejects_bare_keys_and_esc_cancels() {
        assert!(matches!(
            record_outcome(false, false, false, false, "j"),
            RecordOutcome::Ignored
        ));
        assert!(matches!(
            record_outcome(false, false, false, false, "5"),
            RecordOutcome::Ignored
        ));
        assert!(matches!(
            record_outcome(false, false, false, false, "enter"),
            RecordOutcome::Ignored
        ));
        assert!(matches!(
            record_outcome(false, false, false, false, "space"),
            RecordOutcome::Ignored
        ));
        assert!(matches!(
            record_outcome(true, false, false, false, "capslock"),
            RecordOutcome::Ignored
        ));
        assert!(matches!(
            record_outcome(true, false, false, false, "escape"),
            RecordOutcome::Cancelled
        ));
        assert!(matches!(
            record_outcome(false, false, false, false, "escape"),
            RecordOutcome::Cancelled
        ));
    }

    #[test]
    fn accepted_shifted_glyph_maps_to_shift_plus_key() {
        let packed = match record_outcome(false, false, false, false, "!") {
            RecordOutcome::Combo(packed) => packed,
            other => panic!("expected a combo, got {other:?}"),
        };
        let label = trigr_engine::launcher::launcher_combo_label(packed);
        assert_eq!(label, "Shift+1");
    }

    #[test]
    fn chips_localize_modifiers_and_space() {
        assert_eq!(
            launcher_combo_chips("en", "Ctrl+Shift+G"),
            vec!["Ctrl", "Shift", "G"]
        );
        assert_eq!(
            launcher_combo_chips("fr", "Ctrl+Shift+G"),
            vec!["Ctrl", "Maj", "G"]
        );
        assert_eq!(
            launcher_combo_chips("fr", "Ctrl+Shift+Space"),
            vec!["Ctrl", "Maj", "Espace"]
        );
        assert_eq!(launcher_combo_chips("en", "F5"), vec!["F5"]);
        assert_eq!(
            launcher_combo_chips("en", "Ctrl+Shift+Minus"),
            vec!["Ctrl", "Shift", "-"]
        );
        assert_eq!(launcher_combo_chips("en", "Weird"), vec!["Weird"]);
    }
}
