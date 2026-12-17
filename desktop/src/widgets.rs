use gpui::{
    actions, anchored, canvas, deferred, div, ease_out_quint, fill, hsla, img, percentage, point,
    prelude::*, pulsating_between, px, relative, rgb, rgba, svg, Anchor, Animation, AnimationExt,
    App, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable, Font, FontWeight,
    GlobalElementId, Hsla, InspectorElementId, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PaintQuad, Pixels, Point, ShapedLine, SharedString, SpringAnimation,
    SpringConfig, Style, TextRun, Transformation, UTF16Selection, Window,
};
use crate::docs::{trill_spans, CODE_TEXT};
use std::ops::Range;
use std::time::Duration;

actions!(
    line_edit,
    [
        Backspace,
        Delete,
        Left,
        Right,
        Up,
        Down,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        Paste,
        Cut,
        Copy,
        InsertNewline,
    ]
);

pub const BG_PRIMARY: u32 = 0x0d0d0d;
pub const BG_SIDEBAR: u32 = 0x151515;
pub const BG_TERTIARY: u32 = 0x1e1e1e;
pub const BG_CARD: u32 = 0x1a1a1a;
pub const BG_HOVER: u32 = 0x252525;
pub const BG_INPUT: u32 = 0x181818;
pub const CODE_BG: u32 = 0x1f1f26;
pub const BORDER: u32 = 0x2a2a2a;
pub const INPUT_BG: u32 = BG_INPUT;
pub const TEXT_PRIMARY: u32 = 0xf5f5f5;
pub const TEXT_SECONDARY: u32 = 0xa0a0a0;
pub const TEXT_MUTED: u32 = 0x666666;
pub const SUCCESS: u32 = 0x22c55e;
pub const DANGER: u32 = 0xef4444;
pub const DANGER_MUTED: u32 = 0x3a2020;
pub const DANGER_MUTED_HOVER: u32 = 0x5a2727;
pub const DEFAULT_ACCENT: u32 = 0x8b5cf6;

pub const CODE_FONT: &str = "Consolas";

pub const RADIUS_SM: Pixels = px(6.);
pub const RADIUS_MD: Pixels = px(10.);
pub const RADIUS_LG: Pixels = px(14.);
pub const RADIUS_PILL: Pixels = px(12.);

pub fn parse_hex_color(hex: &str) -> u32 {
    let h = hex.trim().trim_start_matches('#');
    (h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(h, 16).ok())
        .flatten()
        .unwrap_or(DEFAULT_ACCENT)
}

pub fn on_accent(accent: u32) -> u32 {
    let lin = | ch: u32 | {
        let c = (ch & 0xff) as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let lum = 0.2126 * lin(accent >> 16) + 0.7152 * lin(accent >> 8) + 0.0722 * lin(accent);
    if lum < 0.4 { 0xffffff } else { 0x17171c }
}

pub fn lighten(c: u32) -> u32 {
    let mix = |ch: u32| {
        let v = (ch & 0xff) as f32 / 255.0;
        let v = (v + (1.0 - v) * 0.25) * 255.0;
        (v.round() as u32).min(0xff)
    };
    (mix((c >> 16) & 0xff) << 16) | (mix((c >> 8) & 0xff) << 8) | mix(c & 0xff)
}

pub fn mix_over(fg: u32, alpha: f32, bg: u32) -> u32 {
    let ch = |c: u32, sh: u32| {
        let f = ((c >> sh) & 0xff) as f32;
        let b = ((bg >> sh) & 0xff) as f32;
        ((b + (f - b) * alpha).round() as u32).min(0xff)
    };
    (ch(fg, 16) << 16) | (ch(fg, 8) << 8) | ch(fg, 0)
}


pub const SPRING_MOVE: SpringConfig = SpringConfig::new(500., 44.7, 1.);
pub const SPRING_KNOB: SpringConfig = SpringConfig::new(320., 21.5, 1.);

pub fn fade_in(ms: u64) -> Animation {
    Animation::new(Duration::from_millis(ms)).with_easing(ease_out_quint())
}

pub fn rotating_icon(
    name: &str,
    size_px: impl PixelSize,
    color: u32,
    deg: f32,
    on: bool,
    id: impl Into<ElementId>,
) -> gpui::AnimationElement<gpui::Svg> {
    // gpui's percentage() is a fraction of one full circle (0..=1); the call
    // sites pass degrees, so convert. Without this, 90deg at the one-shot's
    // clamped end state (delta=1) equals 90 full turns: no net rotation at all.
    icon(name, size_px, color).with_animation(id, fade_in(160), move |svg, delta| {
        svg.with_transformation(Transformation::rotate(percentage(
            (if on { deg } else { 0.0 } * delta) / 360.0,
        )))
    })
}

pub fn enter_row(
    row: gpui::Div,
    idx: usize,
    id: impl Into<ElementId>,
) -> gpui::AnimationElement<gpui::Div> {
    let ease = ease_out_quint();
    let hold_ms = ((idx as u64) * 20).min(160);
    let total = hold_ms + 150;
    let hold = hold_ms as f32 / total as f32;
    row.with_animation(
        id,
        Animation::new(Duration::from_millis(total)).with_easing(move |d| {
            if d <= hold {
                0.0
            } else {
                ease((d - hold) / (1.0 - hold))
            }
        }),
        move |el, delta| {
            el.opacity(delta).mt(px(6. * (1.0 - delta)))
        },
    )
}

pub fn pulse(ms: u64) -> Animation {
    Animation::new(Duration::from_millis(ms))
        .repeat()
        .with_easing(pulsating_between(0.35, 1.0))
}

pub fn spinner(size_px: impl PixelSize, color: u32) -> gpui::AnimationElement<gpui::Svg> {
    icon("Loader", size_px, color).with_animation(
        "spinner",
        Animation::new(Duration::from_millis(900)).repeat(),
        |svg, delta| svg.with_transformation(Transformation::rotate(percentage(delta))),
    )
}


pub const PAD_PAGE: Pixels = px(20.);
pub const PAD_FORM: Pixels = px(24.);
pub const PAD_INPUT_X: Pixels = px(14.);
pub const PAD_INPUT_Y: Pixels = px(10.);
pub const PAD_CARD_X: Pixels = px(16.);
pub const PAD_CARD_Y: Pixels = px(12.);
pub const PAD_PANEL_X: Pixels = px(12.);
pub const PAD_PANEL_Y: Pixels = px(10.);
pub const GAP_HEADER: Pixels = px(16.);
pub const GAP_SECTION: Pixels = px(14.);
pub const GAP_BLOCK: Pixels = px(12.);
pub const GAP_CONTROL: Pixels = px(8.);
pub const GAP_FIELD: Pixels = px(6.);
pub const GAP_LIST: Pixels = px(8.);
pub const EDITOR_MIN_H: Pixels = px(40.);
pub const EDITOR_MIN_H_MULTI: Pixels = px(80.);


pub struct BtnColors {
    pub bg: u32,
    pub bg_hover: u32,
    pub fg: u32,
}

fn btn_common(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    c: BtnColors,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px(px(17.))
        .py(px(8.))
        .rounded(RADIUS_MD)
        .text_sm()
        .bg(rgb(c.bg))
        .text_color(rgb(c.fg))
        .cursor_pointer()
        .hover(move |style| style.bg(rgb(c.bg_hover)))
        .child(label.into())
}

pub fn btn_pill_ic(
    id: impl Into<ElementId>,
    label: &str,
    ic: &str,
    accent: u32,
    danger: bool,
) -> gpui::Stateful<gpui::Div> {
    let (bg, hover, fg) = if danger {
        (DANGER_MUTED, DANGER_MUTED_HOVER, DANGER)
    } else {
        (accent, lighten(accent), on_accent(accent))
    };
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(5.))
        .px(px(11.))
        .py(px(5.))
        .rounded(RADIUS_SM)
        .text_xs()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .cursor_pointer()
        .hover(move |style| style.bg(rgb(hover)))
        .child(icon(ic, 12, fg))
        .child(label.to_string())
}

pub fn toggle(id: impl Into<ElementId>, on: bool, accent: u32) -> gpui::Stateful<gpui::Div> {
    let (track, knob, border) = if on {
        (accent, on_accent(accent), accent)
    } else {
        (BG_TERTIARY, TEXT_MUTED, BORDER)
    };
    div()
        .id(id)
        .w(px(38.))
        .h(px(22.))
        .flex()
        .flex_shrink_0()
        .items_center()
        .rounded(px(22.))
        .border_1()
        .border_color(rgb(border))
        .bg(rgb(track))
        .cursor_pointer()
        .child(
            div()
                .w(px(16.))
                .h(px(16.))
                .rounded(px(16.))
                .bg(rgb(knob))
                .with_spring("knob", SpringAnimation::new(SPRING_KNOB).to(on), |el, phase| {
                    el.ml(phase.interpolate_clamped(px(2.), px(19.)))
                }),
        )
}

pub fn code_badge(text: impl Into<SharedString>, accent: u32) -> gpui::Div {
    div()
        .min_w_0()
        .max_w(px(260.))
        .pl(px(7.))
        // roomier right side keeps the last glyph clear of the rounded pill edge
        .pr(px(10.))
        .py(px(2.))
        .rounded(RADIUS_PILL)
        .text_sm()
        .bg(rgb(mix_over(accent, 0.15, BG_CARD)))
        .text_color(rgb(accent))
        .truncate()
        .child(text.into())
}

pub fn edit_shell(
    cx: &App,
    edit: Entity<LineEditor>,
    focused: bool,
    accent: u32,
    key: impl Into<SharedString>,
) -> gpui::AnimationElement<gpui::Div> {
    let multiline = edit.read(cx).multiline;
    let key: SharedString = key.into();
    let element = div()
        .flex()
        .flex_1()
        .w_full()
        .min_h(if multiline {
            EDITOR_MIN_H_MULTI
        } else {
            EDITOR_MIN_H
        })
        .px(PAD_INPUT_X)
        .py(PAD_INPUT_Y)
        .rounded(RADIUS_MD)
        .bg(rgb(INPUT_BG))
        .border_1()
        .text_color(rgb(TEXT_PRIMARY))
        .when(multiline, |el| el.font_family(CODE_FONT).text_size(px(13.)))
        .child(edit);
    element.with_animation(
        ElementId::NamedInteger(SharedString::from(format!("{key}-ring")), focused as u64),
        Animation::new(Duration::from_millis(150)).with_easing(ease_out_quint()),
        move |el, delta| {
            let t = if focused { delta } else { 1.0 - delta };
            el.border_color(rgb(mix_over(accent, t, BORDER)))
        },
    )
}


pub trait PixelSize {
    fn to_f32_px(self) -> f32;
}
impl PixelSize for f32 {
    fn to_f32_px(self) -> f32 {
        self
    }
}
impl PixelSize for i32 {
    fn to_f32_px(self) -> f32 {
        self as f32
    }
}
impl PixelSize for u32 {
    fn to_f32_px(self) -> f32 {
        self as f32
    }
}

pub fn icon(name: &str, size_px: impl PixelSize, color: u32) -> gpui::Svg {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(px(size_px.to_f32_px()))
        .text_color(rgb(color))
}

pub fn icon_btn_svg(
    id: impl Into<ElementId>,
    name: &str,
    color: u32,
    danger: bool,
) -> gpui::Stateful<gpui::Div> {
    let bg = if danger { DANGER_MUTED } else { BG_HOVER };
    div()
        .id(id)
        .w(px(28.))
        .h(px(28.))
        .flex()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(RADIUS_SM)
        .bg(rgb(bg))
        .cursor_pointer()
        .hover(|style| {
            style.bg(rgb(if danger {
                DANGER_MUTED_HOVER
            } else {
                BG_HOVER
            }))
        })
        .child(icon(name, 14, color))
}

pub fn btn_secondary(id: impl Into<ElementId>, label: &str) -> gpui::Stateful<gpui::Div> {
    btn_common(
        id,
        label.to_string(),
        BtnColors {
            bg: BG_TERTIARY,
            bg_hover: BG_HOVER,
            fg: TEXT_PRIMARY,
        },
    )
}

pub fn btn_ghost(id: impl Into<ElementId>, label: &str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px(px(17.))
        .py(px(8.))
        .rounded(RADIUS_MD)
        .text_sm()
        .text_color(rgb(TEXT_SECONDARY))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(BG_HOVER)))
        .child(label.to_string())
}

pub fn btn_primary_ic(
    id: impl Into<ElementId>,
    label: &str,
    ic: &str,
    accent: u32,
) -> gpui::Stateful<gpui::Div> {
    let fg = on_accent(accent);
    btn_common_with_ic(id, label, Some(ic), accent, lighten(accent), fg)
}

pub fn btn_secondary_ic(
    id: impl Into<ElementId>,
    label: &str,
    ic: &str,
) -> gpui::Stateful<gpui::Div> {
    btn_common_with_ic(id, label, Some(ic), BG_TERTIARY, BG_HOVER, TEXT_PRIMARY)
}

pub fn btn_ghost_ic(id: impl Into<ElementId>, label: &str, ic: &str) -> gpui::Stateful<gpui::Div> {
    let id = id.into();
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(7.))
        .px(px(17.))
        .py(px(8.))
        .rounded(RADIUS_MD)
        .text_sm()
        .text_color(rgb(TEXT_SECONDARY))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(BG_HOVER)))
        .child(icon(ic, 14, TEXT_SECONDARY))
        .child(label.to_string())
}

fn btn_common_with_ic(
    id: impl Into<ElementId>,
    label: &str,
    ic: Option<&str>,
    bg: u32,
    bg_hover: u32,
    fg: u32,
) -> gpui::Stateful<gpui::Div> {
    let mut el = div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .px(px(17.))
        .py(px(8.))
        .rounded(RADIUS_MD)
        .text_sm()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .cursor_pointer()
        .hover(move |style| style.bg(rgb(bg_hover)))
        .child(label.to_string());
    if let Some(ic) = ic {
        el = el.child(icon(ic, 14, fg));
    }
    el
}

pub fn search_shell(
    edit: Entity<LineEditor>,
    focused: bool,
    accent: u32,
) -> gpui::AnimationElement<gpui::Div> {
    let base = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.))
        .flex_1()
        .w_full()
        .min_h(EDITOR_MIN_H)
        .px(PAD_INPUT_X)
        .py(PAD_INPUT_Y)
        .rounded(RADIUS_MD)
        .bg(rgb(INPUT_BG))
        .border_1()
        .text_color(rgb(TEXT_PRIMARY))
        .child(icon("Search", 14, if focused { accent } else { TEXT_MUTED }))
        .flex_1()
        .child(edit);
    base.with_animation(
        ElementId::NamedInteger("search-ring".into(), focused as u64),
        Animation::new(Duration::from_millis(150)).with_easing(ease_out_quint()),
        move |el, delta| {
            let t = if focused { delta } else { 1.0 - delta };
            el.border_color(rgb(mix_over(accent, t, BORDER)))
        },
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BadgeTone {
    Accent,
    Muted,
}

pub fn badge_label(count: usize) -> SharedString {
    if count > 999 {
        "999+".into()
    } else {
        count.to_string().into()
    }
}

pub fn circular_badge(count: usize, tone: BadgeTone, accent: u32) -> gpui::Div {
    let (bg, fg) = match tone {
        BadgeTone::Accent => (accent, on_accent(accent)),
        BadgeTone::Muted => (BG_TERTIARY, TEXT_MUTED),
    };
    div()
        .min_w(px(18.))
        .h(px(18.))
        .pl(px(4.))
        .pr(px(4.))
        .flex()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(rgb(bg))
        .text_size(px(10.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(fg))
        .child(badge_label(count))
}

pub fn contain_scroll(card: gpui::Stateful<gpui::Div>) -> gpui::Stateful<gpui::Div> {
    card.on_scroll(|_, _, cx| cx.stop_propagation())
}

pub fn search_compact(
    edit: Entity<LineEditor>,
    focused: bool,
    accent: u32,
) -> gpui::AnimationElement<gpui::Div> {
    let base = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(7.))
        .w_full()
        .h(px(30.))
        .px(px(10.))
        .py(px(3.))
        .rounded(px(7.))
        .bg(rgb(INPUT_BG))
        .border_1()
        .text_color(rgb(TEXT_PRIMARY))
        .child(icon("Search", 12, if focused { accent } else { TEXT_MUTED }))
        .child(edit);
    base.with_animation(
        ElementId::NamedInteger("search-compact-ring".into(), focused as u64),
        Animation::new(Duration::from_millis(150)).with_easing(ease_out_quint()),
        move |el, delta| {
            let t = if focused { delta } else { 1.0 - delta };
            el.border_color(rgb(mix_over(accent, t, BORDER)))
        },
    )
}

#[derive(Clone)]
pub struct AppRow {
    pub exe: String,
    pub title: String,
    pub icon_path: Option<std::path::PathBuf>,
}

pub fn filter_app_rows(rows: &[AppRow], query: &str) -> Vec<AppRow> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return rows.to_vec();
    }
    rows.iter()
        .filter(|row| {
            row.exe.to_lowercase().contains(&q) || row.title.to_lowercase().contains(&q)
        })
        .cloned()
        .collect()
}

fn app_icon_or_dot(icon_path: &Option<std::path::PathBuf>) -> gpui::AnyElement {
    match icon_path
        .as_ref()
        .filter(|path| path.is_file())
    {
        Some(path) => div()
            .w(px(16.))
            .h(px(16.))
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .child(img(path.clone()).size(px(16.)))
            .into_any_element(),
        None => div()
            .w(px(16.))
            .h(px(16.))
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(rgb(BG_HOVER))
            .child(icon("Terminal", 9, TEXT_MUTED))
            .into_any_element(),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn app_picker<V: 'static>(
    id: &'static str,
    trigger_label: String,
    rows: Vec<AppRow>,
    filter: &Entity<LineEditor>,
    filter_focused: bool,
    open: bool,
    anchor: &AnchorTracker,
    accent: u32,
    hidden_note: Option<String>,
    filter_note: String,
    on_toggle: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
    on_pick: impl Fn(&mut V, &AppRow, &mut Window, &mut Context<V>) + Clone + 'static,
    on_close: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
    cx: &Context<V>,
) -> gpui::Stateful<gpui::Div> {
    let trigger = div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.))
        .pl(PAD_INPUT_X)
        .pr(px(12.))
        .py(PAD_INPUT_Y)
        .min_h(EDITOR_MIN_H)
        .min_w(px(220.))
        .max_w(px(280.))
        .rounded(RADIUS_MD)
        .bg(rgb(INPUT_BG))
        .border_1()
        .text_color(rgb(TEXT_PRIMARY))
        .cursor_pointer()
        .child(icon(
            "Search",
            14,
            if open { accent } else { TEXT_MUTED },
        ))
        .child(div().flex_1().min_w_0().truncate().child(trigger_label))
        .child(icon("ChevronDown", 12, TEXT_MUTED))
        .child(anchor_probe(anchor))
        .on_click(cx.listener(move |this, _, window, cx| (on_toggle)(this, window, cx)));
    let trigger = trigger.with_animation(
        ElementId::NamedInteger(SharedString::from(format!("{id}-ring")), open as u64),
        Animation::new(Duration::from_millis(150)).with_easing(ease_out_quint()),
        move |el, delta| {
            let t = if open { delta } else { 1.0 - delta };
            el.border_color(rgb(mix_over(accent, t, BORDER)))
        },
    );

    let card_w = anchor_of(anchor).map(|b| b.size.width).unwrap_or(px(220.));
    let mut card = div()
        .id(SharedString::from(format!("{id}-menu")))
        .flex()
        .flex_col()
        .w(card_w)
        .py(px(4.))
        .rounded(RADIUS_MD)
        .bg(rgb(BG_CARD))
        .border_1()
        .border_color(rgb(BORDER))
        .shadow_lg();
    card = card.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.))
            .px(px(10.))
            .py(px(8.))
            .pb(px(6.))
            .child(icon(
                "Search",
                12,
                if filter_focused { accent } else { TEXT_MUTED },
            ))
            .child((*filter).clone()),
    );
    let list = div()
        .id(SharedString::from(format!("{id}-list")))
        .flex()
        .flex_col()
        .max_h(px(280.))
        .overflow_y_scroll()
        .children(rows.iter().map(|app| {
            let mut row = div()
                .id(SharedString::from(format!("{id}-app-{}", app.exe)))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .px(px(12.))
                .py(px(7.))
                .rounded(RADIUS_SM)
                .cursor_pointer()
                .hover(|s| s.bg(rgb(BG_HOVER)))
                .child(app_icon_or_dot(&app.icon_path))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_sm()
                        .text_color(rgb(TEXT_PRIMARY))
                        .child(app.exe.clone()),
                );
            if !app.title.is_empty() {
                row = row.child(
                    div()
                        .flex_shrink_0()
                        .max_w(px(160.))
                        .truncate()
                        .text_xs()
                        .text_color(rgb(TEXT_MUTED))
                        .child(app.title.clone()),
                );
            }
            row.on_click(cx.listener({
                let app = app.clone();
                let on_pick = on_pick.clone();
                move |this, _, window, cx| (on_pick)(this, &app, window, cx)
            }))
        }));
    let list = contain_scroll(list);
    card = card.child(list);
    if let Some(note) = hidden_note {
        card = card.child(
            div()
                .px(px(12.))
                .py(px(6.))
                .text_xs()
                .text_color(rgb(TEXT_MUTED))
                .truncate()
                .child(note),
        );
    }
    let card = card
        .child(
            div()
                .px(px(12.))
                .py(px(6.))
                .text_xs()
                .when(rows.is_empty(), |el| {
                    el.text_color(rgb(TEXT_SECONDARY)).child(filter_note.clone())
                }),
        )
        .on_mouse_down_out(cx.listener(move |this, _, window, cx| {
            (on_close)(this, window, cx);
        }))
        .with_animation(
            SharedString::from(format!("{id}-menu-fade")),
            fade_in(130),
            |el, delta| el.opacity(delta),
        );

    div()
        .id(SharedString::from(format!("{id}-wrap")))
        .flex()
        .flex_col()
        .child(trigger)
        .when(open, |el| {
            let anchored_card = match anchor_of(anchor) {
                Some(bounds) => anchored()
                    .anchor(Anchor::TopLeft)
                    .attach(bounds, Anchor::BottomLeft)
                    .snap_to_window_with_margin(px(8.)),
                None => anchored()
                    .anchor(Anchor::TopLeft)
                    .snap_to_window_with_margin(px(8.)),
            };
            el.child(deferred(anchored_card.child(card)).priority(1))
        })
}

pub fn page_root() -> gpui::Div {
    div().flex().flex_col().w_full().h_full().p(PAD_PAGE)
}
pub fn content_scroll(id: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
}

pub fn field_label(lang: &str, key: &str, ic: &str) -> gpui::Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(5.))
        .child(icon(ic, 12, TEXT_MUTED))
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(TEXT_SECONDARY))
                .child(crate::i18n::t(lang, key)),
        )
}

pub fn field_help(lang: &str, key: &str) -> Option<gpui::Div> {
    Some(
        div()
            .text_xs()
            .text_color(rgb(TEXT_MUTED))
            .child(crate::i18n::t(lang, key)),
    )
}


#[derive(Clone)]
pub struct CategorySuggestion {
    pub name: String,
    pub count: usize,
}

fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=a.len()).collect();
    let mut cur: Vec<usize> = vec![0; a.len() + 1];
    for (i, bc) in b.iter().enumerate() {
        cur[0] = i + 1;
        for (j, ac) in a.iter().enumerate() {
            let cost = usize::from(bc != ac);
            cur[j + 1] = (prev[j] + cost).min(cur[j] + 1).min(prev[j + 1] + 1);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[a.len()]
}

fn similarity(a: &str, b: &str) -> f32 {
    let max = a.chars().count().max(b.chars().count());
    if max == 0 {
        return 1.0;
    }
    1.0 - levenshtein(a, b) as f32 / max as f32
}

pub fn fuzzy_search_categories(
    categories: &[CategorySuggestion],
    query: &str,
    limit: usize,
) -> Vec<CategorySuggestion> {
    if query.trim().is_empty() {
        let mut by_count: Vec<&CategorySuggestion> = categories.iter().collect();
        by_count.sort_by(|a, b| b.count.cmp(&a.count));
        return by_count
            .into_iter()
            .take(limit)
            .cloned()
            .collect();
    }
    let lower_query = query.to_lowercase();
    let mut scored: Vec<(f32, &CategorySuggestion)> = categories
        .iter()
        .filter_map(|c| {
            let lower_name = c.name.to_lowercase();
            let score = similarity(&lower_query, &lower_name)
                + if lower_name.starts_with(&lower_query) {
                    0.2
                } else {
                    0.0
                }
                + if lower_name.contains(&lower_query) {
                    0.1
                } else {
                    0.0
                }
                + c.count as f32 * 0.01;
            (score > 0.3).then_some((score, c))
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scored.into_iter().take(limit).map(|(_, c)| c.clone()).collect()
}

#[allow(clippy::too_many_arguments)]
pub fn category_combo<V: 'static>(
    id: &'static str,
    edit: Entity<LineEditor>,
    focused: bool,
    open: bool,
    anchor: &AnchorTracker,
    current: &str,
    suggestions: Vec<CategorySuggestion>,
    empty_hint: String,
    accent: u32,
    on_open: impl Fn(&mut V, &mut Window, &mut Context<V>) + Clone + 'static,
    on_pick: impl Fn(&mut V, &CategorySuggestion, &mut Window, &mut Context<V>) + Clone + 'static,
    on_close: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
    cx: &Context<V>,
) -> gpui::Stateful<gpui::Div> {
    let input = div()
        .id(SharedString::from(format!("{id}-field")))
        .flex()
        .w_full()
        .child(edit_shell(cx, edit, focused, accent, SharedString::from(format!("{id}-field"))))
        .child(anchor_probe(anchor))
        .on_click(cx.listener(move |this, _, window, cx| (on_open)(this, window, cx)));

    let card_w = anchor_of(anchor).map(|b| b.size.width).unwrap_or(px(200.));
    let suggestions_is_empty = suggestions.is_empty();
    let current = current.trim().to_string();
    let card = if suggestions_is_empty {
        base_card(SharedString::from(format!("{id}-menu")), card_w).child(
            div()
                .px(px(12.))
                .py(px(8.))
                .text_xs()
                .text_color(rgb(TEXT_MUTED))
                .child(empty_hint),
        )
    } else {
        let mut card = base_card(SharedString::from(format!("{id}-menu")), card_w);
        for cat in suggestions {
            let is_current = cat.name.trim() == current;
            card = card.child(
                div()
                    .id(SharedString::from(format!("{id}-cat-{}", cat.name)))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .px(px(12.))
                    .py(px(8.))
                    .rounded(RADIUS_SM)
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(BG_HOVER)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_sm()
                            .text_color(rgb(TEXT_PRIMARY))
                            .child(cat.name.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(TEXT_MUTED))
                            .child(cat.count.to_string()),
                    )
                    .when(is_current, |el| el.child(icon("Check", 12, accent)))
                    .on_click(cx.listener({
                        let cat = cat.clone();
                        let on_pick = on_pick.clone();
                        move |this, _, window, cx| (on_pick)(this, &cat, window, cx)
                    })),
            );
        }
        card
    };
    let card = card.on_mouse_down_out(cx.listener(move |this, _, window, cx| {
        (on_close)(this, window, cx);
    }));
    let card = card.with_animation(
        SharedString::from(format!("{id}-combo-fade")),
        fade_in(130),
        |el, delta| el.opacity(delta),
    );

    div()
        .id(SharedString::from(format!("{id}-wrap")))
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(input)
        .when(open, |el| {
            let anchored_card = match anchor_of(anchor) {
                Some(bounds) => anchored()
                    .anchor(Anchor::TopLeft)
                    .attach(bounds, Anchor::BottomLeft)
                    .offset(point(px(0.), px(4.)))
                    .snap_to_window_with_margin(px(8.)),
                None => anchored()
                    .anchor(Anchor::TopLeft)
                    .offset(point(px(0.), px(4.)))
                    .snap_to_window_with_margin(px(8.)),
            };
            el.child(
                deferred(anchored_card.child(card)).priority(1),
            )
        })
}

fn base_card(id: SharedString, w: Pixels) -> gpui::Stateful<gpui::Div> {
    contain_scroll(
        div()
            .id(id)
            .flex()
            .flex_col()
            .w(w)
            .py(px(4.))
            .max_h(px(220.))
            .overflow_y_scroll()
            .rounded(RADIUS_MD)
            .bg(rgb(BG_CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .shadow_lg(),
    )
}


#[derive(Clone)]
pub struct SelectOption {
    pub value: SharedString,
    pub label: String,
    pub icon: Option<&'static str>,
    pub desc: Option<String>,
}

pub type AnchorTracker = std::sync::Arc<std::sync::Mutex<Option<Bounds<Pixels>>>>;

pub fn anchor_tracker() -> AnchorTracker {
    std::sync::Arc::new(std::sync::Mutex::new(None))
}

fn anchor_of(t: &AnchorTracker) -> Option<Bounds<Pixels>> {
    t.lock().ok().and_then(|b| *b)
}

fn anchor_probe(t: &AnchorTracker) -> gpui::Canvas<()> {
    let t = std::sync::Arc::clone(t);
    canvas(
        move |bounds: Bounds<Pixels>, _window: &mut Window, _cx: &mut App| {
            if let Ok(mut slot) = t.lock() {
                *slot = Some(bounds);
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

#[allow(clippy::too_many_arguments)]
pub fn popup_select<V: 'static>(
    id: &'static str,
    trigger_label: String,
    trigger_icon: Option<&'static str>,
    options: Vec<SelectOption>,
    selected_value: &str,
    open: bool,
    min_w: Pixels,
    anchor: &AnchorTracker,
    accent: u32,
    on_toggle: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
    on_pick: impl Fn(&mut V, &SelectOption, &mut Window, &mut Context<V>) + Clone + 'static,
    on_close: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
    cx: &Context<V>,
) -> gpui::Stateful<gpui::Div> {
    let trigger = div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.))
        .pl(PAD_INPUT_X)
        .pr(px(12.))
        .py(PAD_INPUT_Y)
        .min_h(EDITOR_MIN_H)
        .min_w(min_w)
        .max_w(min_w + px(60.))
        .rounded(RADIUS_MD)
        .bg(rgb(INPUT_BG))
        .border_1()
        .text_color(rgb(TEXT_PRIMARY))
        .cursor_pointer()
        .when_some(trigger_icon, |el, ic| {
            el.child(icon(
                ic,
                14,
                if open { accent } else { TEXT_MUTED },
            ))
        })
        .child(div().flex_1().min_w_0().truncate().child(trigger_label))
        .child(icon("ChevronDown", 12, TEXT_MUTED))
        .child(anchor_probe(anchor))
        .on_click(cx.listener(move |this, _, window, cx| (on_toggle)(this, window, cx)));
    let trigger = trigger.with_animation(
        ElementId::NamedInteger(SharedString::from(format!("{id}-ring")), open as u64),
        Animation::new(Duration::from_millis(150)).with_easing(ease_out_quint()),
        move |el, delta| {
            let t = if open { delta } else { 1.0 - delta };
            el.border_color(rgb(mix_over(accent, t, BORDER)))
        },
    );

    let card_w = anchor_of(anchor).map(|b| b.size.width).unwrap_or(min_w);
    let mut card = div()
        .id(SharedString::from(format!("{id}-menu")))
        .flex()
        .flex_col()
        .w(card_w)
        .py(px(4.))
        .max_h(px(300.))
        .overflow_y_scroll()
        .rounded(RADIUS_MD)
        .bg(rgb(BG_CARD))
        .border_1()
        .border_color(rgb(BORDER))
        .shadow_lg();
    for opt in options {
        let selected = opt.value.as_ref() == selected_value;
        let fg = if selected { on_accent(accent) } else { TEXT_SECONDARY };
        let mut row = div()
            .id(SharedString::from(format!("{id}-opt-{}", opt.value)))
            .flex()
            .flex_col()
            .gap(px(1.))
            .px(px(12.))
            .py(px(8.))
            .rounded(RADIUS_SM)
            .text_sm()
            .when(selected, |el| el.bg(rgb(accent)))
            .when(!selected, |el| el.hover(|s| s.bg(rgb(BG_HOVER))))
            .cursor_pointer()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .children(opt.icon.map(|ic| icon(ic, 14, fg)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(rgb(fg))
                            .child(opt.label.clone()),
                    )
                    .when(selected, |el| el.child(icon("Check", 14, fg))),
            );
        if let Some(desc) = &opt.desc {
            row = row.child(
                div()
                    .text_xs()
                    .text_color(rgb(if selected { fg } else { TEXT_MUTED }))
                    .truncate()
                    .child(desc.clone()),
            );
        }
        card = card.child(
            row.on_click(cx.listener({
                let opt = opt.clone();
                let on_pick = on_pick.clone();
                move |this, _, window, cx| (on_pick)(this, &opt, window, cx)
            })),
        );
    }
    let card = card.on_mouse_down_out(cx.listener(move |this, _, window, cx| {
        (on_close)(this, window, cx);
    }));
    let card = contain_scroll(card);
    let card = card.with_animation(
        SharedString::from(format!("{id}-menu-fade")),
        fade_in(130),
        |el, delta| el.opacity(delta),
    );

    div()
        .id(SharedString::from(format!("{id}-wrap")))
        .flex()
        .flex_col()
        .child(trigger)
        .when(open, |el| {
            let anchored_card = match anchor_of(anchor) {
                Some(bounds) => anchored()
                    .anchor(Anchor::TopLeft)
                    .attach(bounds, Anchor::BottomLeft)
                    .snap_to_window_with_margin(px(8.)),
                None => anchored()
                    .anchor(Anchor::TopLeft)
                    .snap_to_window_with_margin(px(8.)),
            };
            el.child(
                deferred(anchored_card.child(card)).priority(1),
            )
        })
}


pub struct LineEditor {
    focus_handle: FocusHandle,
    content: SharedString,
    placeholder: SharedString,
    pub multiline: bool,
    /// Live Trill syntax coloring at shape/paint time via
    /// `crate::docs::trill_spans`. Default off so plain text fields keep
    /// today's single-run shaping untouched; enable only on code-facing
    /// editors (Script Runner code input).
    pub trill_highlight: bool,
    pub font_px: Option<f32>,
    pub line_h_px: Option<f32>,
    min_lines: usize,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_bounds: Option<Bounds<Pixels>>,
    line_layouts: Vec<ShapedLine>,
    line_starts: Vec<usize>,
    is_selecting: bool,
}

impl LineEditor {
    pub fn entity<T: 'static>(
        multiline: bool,
        placeholder: &str,
        content: &str,
        min_lines: usize,
        cx: &mut Context<T>,
    ) -> Entity<Self> {
        cx.new(|cx| {
            let mut e = Self {
                focus_handle: cx.focus_handle(),
                content: content.to_string().into(),
                placeholder: placeholder.into(),
                multiline,
                trill_highlight: false,
                font_px: None,
                line_h_px: None,
                min_lines,
                selected_range: 0..0,
                selection_reversed: false,
                marked_range: None,
                last_bounds: None,
                line_layouts: vec![],
                line_starts: vec![],
                is_selecting: false,
            };
            if !content.is_empty() {
                e.selected_range = content.len()..content.len();
            }
            e
        })
    }

    pub fn set_text(&mut self, text: &str) {
        self.content = text.to_string().into();
        let len = self.content.len();
        self.selected_range = len..len;
        self.selection_reversed = false;
        self.marked_range = None;
        self.line_layouts.clear();
    }

    pub fn text(&self) -> &str {
        &self.content
    }

    pub fn set_placeholder(&mut self, text: &str) {
        self.placeholder = text.into();
    }

    pub fn handle(&self) -> FocusHandle {
        self.focus_handle.clone()
    }

    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus_handle.is_focused(window)
    }

    fn move_to(&mut self, offset: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() || self.line_layouts.is_empty() {
            return 0;
        }
        let Some(bounds) = self.last_bounds.as_ref() else {
            return 0;
        };
        let lh = bounds.size.height / self.line_layouts.len() as f32;
        if position.y < bounds.top() {
            return 0;
        }
        if position.y > bounds.bottom() {
            return self.content.len();
        }
        let line = (((position.y - bounds.top()).as_f32() / lh.as_f32()) as usize)
            .min(self.line_layouts.len() - 1);
        let col = self.line_layouts[line].closest_index_for_x(position.x - bounds.left());
        self.line_starts[line] + col.min(self.line_layouts[line].text.len())
    }

    fn select_to(&mut self, offset: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn line_index_for_offset(&self, offset: usize) -> usize {
        for (i, start) in self.line_starts.iter().enumerate() {
            let end = start + self.line_layouts[i].text.len();
            if offset <= end {
                return i;
            }
        }
        self.line_layouts.len().saturating_sub(1)
    }

    fn move_vertical(&mut self, dir: isize, window: &mut Window, cx: &mut Context<Self>) {
        if self.line_layouts.is_empty() {
            return;
        }
        let off = self.cursor_offset();
        let li = self.line_index_for_offset(off);
        let col_byte = off.saturating_sub(self.line_starts[li]);
        let line = &self.line_layouts[li];
        let x = line.x_for_index(col_byte.min(line.text.len()));
        let target = li as isize + dir;
        if target < 0 {
            self.move_to(0, window, cx);
            return;
        }
        if target as usize >= self.line_layouts.len() {
            self.move_to(self.content.len(), window, cx);
            return;
        }
        let t = target as usize;
        let ls = self.line_starts[t];
        let col = self.line_layouts[t].closest_index_for_x(x);
        self.move_to(ls + col.min(self.line_layouts[t].text.len()), window, cx);
    }

    fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            let li = self.line_index_for_offset(self.cursor_offset());
            self.move_to(self.line_starts[li], window, cx);
        } else {
            self.move_to(0, window, cx);
        }
    }

    fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            let li = self.line_index_for_offset(self.cursor_offset());
            let ls = self.line_starts[li];
            self.move_to(ls + self.line_layouts[li].text.len(), window, cx);
        } else {
            self.move_to(self.content.len(), window, cx);
        }
    }

    fn replace_selected(&mut self, new_text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.replace_text_in_range(None, new_text, window, cx);
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        let mut last = 0usize;
        for (i, ch) in self.content.char_indices() {
            if i + ch.len_utf8() <= offset {
                last = i;
            } else {
                break;
            }
        }
        last
    }

    fn next_boundary(&self, offset: usize) -> usize {
        for (i, _) in self.content.char_indices() {
            if i > offset {
                return i;
            }
        }
        self.content.len()
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let prev = self.previous_boundary(self.cursor_offset());
            if self.cursor_offset() == prev {
                if !self.multiline {
                    window.play_system_bell();
                }
                return;
            }
            self.select_to(prev, window, cx);
        }
        self.replace_selected("", window, cx);
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let next = self.next_boundary(self.cursor_offset());
            if self.cursor_offset() == next {
                return;
            }
            self.select_to(next, window, cx);
        }
        self.replace_selected("", window, cx);
    }

    fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx)
        }
    }

    fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx)
        }
    }

    fn up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.move_vertical(-1, window, cx);
        }
    }

    fn down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.move_vertical(1, window, cx);
        }
    }

    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), window, cx);
    }

    fn select_right(&mut self, _: &SelectRight, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.selected_range.end), window, cx);
    }

    fn select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
        self.select_to(self.content.len(), window, cx)
    }

    fn newline(&mut self, _: &InsertNewline, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.replace_selected("\n", window, cx);
        }
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let text = if self.multiline {
                text.replace("\r\n", "\n").replace('\r', "\n")
            } else {
                text.replace("\r\n", " ").replace('\n', " ").replace('\r', " ")
            };
            self.replace_selected(&text, window, cx);
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_selected("", window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_selecting = true;
        window.focus(&self.focus_handle.clone(), cx);
        window.request_virtual_keyboard();
        if event.modifiers.shift {
            self.select_to(self.index_for_mouse_position(event.position), window, cx);
        } else {
            self.move_to(self.index_for_mouse_position(event.position), window, cx)
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            self.select_to(self.index_for_mouse_position(event.position), window, cx);
        }
    }
}

impl EntityInputHandler for LineEditor {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.content.encode_utf16().count())
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());

        let inserted: String = if self.multiline {
            new_text.replace("\r\n", "\n").replace('\r', "\n")
        } else {
            new_text.replace(['\n', '\r'], " ")
        };
        self.replace_span(range, &inserted, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());

        let inserted: String = if self.multiline {
            new_text.replace("\r\n", "\n").replace('\r', "\n")
        } else {
            new_text.replace(['\n', '\r'], " ")
        };
        self.replace_span(range, &inserted, window, cx);
        if !inserted.is_empty() {
            let end = self.selected_range.start;
            self.marked_range = Some(end - inserted.len()..end);
        }
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        if self.line_layouts.is_empty() {
            return None;
        }
        let range = self.range_from_utf16(&range_utf16);
        let li = self.line_index_for_offset(range.start);
        let line = &self.line_layouts[li];
        let ls = self.line_starts[li];
        let x1 = line.x_for_index(range.start.saturating_sub(ls));
        let x2 = line
            .x_for_index(range.end.min(ls + line.text.len()).saturating_sub(ls));
        let lh = bounds.size.height / self.line_layouts.len() as f32;
        Some(Bounds::from_corners(
            gpui::point(bounds.left() + x1, bounds.top() + lh * li as f32),
            gpui::point(bounds.left() + x2, bounds.top() + lh * (li as f32 + 1.0)),
        ))
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(range_utf16, bounds, window, cx)
            .into_iter()
            .collect()
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let bounds = self.last_bounds?;
        let bp = bounds.localize(&point)?;
        if self.line_layouts.is_empty() {
            return None;
        }
        let lh = bounds.size.height / self.line_layouts.len() as f32;
        let line = ((bp.y.as_f32() / lh.as_f32()) as usize).min(self.line_layouts.len() - 1);
        let utf8_index = self.line_layouts[line].closest_index_for_x(bp.x);
        Some(self.offset_to_utf16(self.line_starts[line] + utf8_index))
    }
}

impl LineEditor {
    fn replace_span(
        &mut self,
        range: Range<usize>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let clamp_boundary = |mut idx: usize| {
            let len = self.content.len();
            idx = idx.min(len);
            while idx > 0 && !self.content.is_char_boundary(idx) {
                idx += 1;
                if idx >= len {
                    return len;
                }
            }
            idx
        };
        let start = clamp_boundary(range.start);
        let end = clamp_boundary(range.end).max(start);

        self.content = (self.content[0..start].to_owned() + new_text + &self.content[end..]).into();
        let cursor = start + new_text.len();
        self.selected_range = cursor..cursor;
        self.selection_reversed = false;
        self.marked_range.take();
        self.line_layouts.clear();
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;
        for ch in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }
        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;
        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }
        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }
}

impl Focusable for LineEditor {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

pub fn split_lines(content: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut start = 0usize;
    for (i, ch) in content.char_indices() {
        if ch == '\n' {
            out.push((start, &content[start..i]));
            start = i + 1;
        }
    }
    out.push((start, &content[start..]));
    out
}

/// Compose byte-contiguous TextRuns for one Trill line from
/// `crate::docs::trill_spans` (used for live editor highlighting).
///
/// trill_spans is gap-free, already color-merged and char-aligned, so the
/// gap fill / same-color merge below is belt-and-braces: it guarantees every
/// byte of `text` is covered by exactly one run and `shape_line` never sees a
/// zero-length or out-of-order run (the plain path emits a single
/// total-length run — compare `EditElement::prepaint`).
pub(crate) fn compose_trill_runs(text: &str, font: Font) -> Vec<TextRun> {
    let make = |len: usize, color: Hsla| TextRun {
        len,
        font: font.clone(),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let base: Hsla = rgb(CODE_TEXT).into();
    let mut runs: Vec<TextRun> = Vec::with_capacity(4);
    let mut pos = 0usize;
    for span in trill_spans(text) {
        if span.len == 0 || span.start < pos {
            continue;
        }
        if span.start > pos {
            runs.push(make(span.start - pos, base));
        }
        let color: Hsla = rgb(span.color).into();
        if let Some(last) = runs.last_mut()
            && last.color == color
        {
            last.len += span.len;
        } else {
            runs.push(make(span.len, color));
        }
        pos = span.start + span.len;
    }
    let tail = text.len().saturating_sub(pos);
    if tail > 0 {
        runs.push(make(tail, base));
    }
    if runs.is_empty() {
        // empty trailing line keeps a single zero-length run, same shape as
        // the plain (unhighlighted) path
        runs.push(make(0, base));
    }
    runs
}

fn line_count(content: &str) -> usize {
    if content.is_empty() {
        1
    } else {
        content.matches('\n').count() + 1
    }
}

struct EditElement {
    entity: Entity<LineEditor>,
}

struct PrepaintState {
    lines: Vec<ShapedLine>,
    cursor: Option<PaintQuad>,
    selection: Vec<PaintQuad>,
}

impl Element for EditElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let input = self.entity.read(cx);
        let n_lines = line_count(&input.content).max(input.min_lines.max(1));
        let lh = input.line_h_px.map(gpui::px).unwrap_or_else(|| window.line_height());
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = px(n_lines as f32 * lh.as_f32()).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let input = self.entity.read(cx);
        let content = input.content.clone();
        let selected_range = input.selected_range.clone();
        let cursor = input.cursor_offset();
        let style = window.text_style();

        let (display_text, text_color) = if content.is_empty() {
            (input.placeholder.clone(), hsla(0., 0., 0.4, 1.))
        } else {
            (content.clone(), style.color)
        };

        let font_size = input.font_px.map(gpui::px).unwrap_or_else(|| style.font_size.to_pixels(window.rem_size()));
        let lh = input.line_h_px.map(gpui::px).unwrap_or_else(|| window.line_height());

        let lines: Vec<(usize, SharedString)> = split_lines(&display_text)
            .into_iter()
            .map(|(start, text)| (start, SharedString::from(text)))
            .collect();

        let mut shaped = Vec::with_capacity(lines.len());
        // Live Trill colors only for flagged editors showing real content
        // (the placeholder must keep its muted single-run color); every other
        // editor takes the branch below unchanged.
        let trill = input.trill_highlight && !content.is_empty();
        for (_, text) in &lines {
            let runs: Vec<TextRun> = if trill {
                compose_trill_runs(text, style.font())
            } else {
                vec![TextRun {
                    len: text.len(),
                    font: style.font(),
                    color: text_color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }]
            };
            shaped.push(window.text_system().shape_line(
                text.clone(),
                font_size,
                &runs,
                None,
            ));
        }

        let mut selection = Vec::new();
        let mut cursor_quad: Option<PaintQuad> = None;
        if !selected_range.is_empty() {
            for (i, line) in shaped.iter().enumerate() {
                let ls = lines[i].0;
                let le = ls + line.text.len();
                let s = selected_range.start.clamp(ls, le);
                let e = selected_range.end.clamp(ls, le);
                if e > s {
                    let x1 = line.x_for_index(s - ls);
                    let x2 = line.x_for_index(e - ls);
                    selection.push(fill(
                        Bounds::from_corners(
                            gpui::point(bounds.left() + x1, bounds.top() + lh * i as f32),
                            gpui::point(bounds.left() + x2, bounds.top() + lh * (i as f32 + 1.0)),
                        ),
                        rgba(0x8b5cf655),
                    ));
                }
            }
        } else {
            let mut li = lines.len().saturating_sub(1);
            for (i, (ls, _)) in lines.iter().enumerate() {
                let le = ls + shaped[i].text.len();
                if cursor <= le {
                    li = i;
                    break;
                }
            }
            let ls = lines[li].0;
            let col = (cursor - ls).min(shaped[li].text.len());
            let x = shaped[li].x_for_index(col);
            cursor_quad = Some(fill(
                Bounds::new(
                    gpui::point(bounds.left() + x, bounds.top() + lh * li as f32),
                    gpui::size(px(2.), lh),
                ),
                gpui::white(),
            ));
        }

        PrepaintState {
            lines: shaped,
            cursor: cursor_quad,
            selection,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.entity.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.entity.clone()),
            cx,
        );
        for quad in prepaint.selection.drain(..) {
            window.paint_quad(quad);
        }
        let lh = self
            .entity
            .read(cx)
            .line_h_px
            .map(gpui::px)
            .unwrap_or_else(|| window.line_height());
        for (i, line) in prepaint.lines.iter().enumerate() {
            line.paint(
                gpui::point(bounds.left(), bounds.top() + lh * i as f32),
                lh,
                gpui::TextAlign::Left,
                None,
                window,
                cx,
            )
            .unwrap();
        }

        let is_empty = self.entity.read(cx).content.is_empty();
        let line_starts: Vec<usize> = if is_empty {
            vec![0]
        } else {
            split_lines(&self.entity.read(cx).content)
                .into_iter()
                .map(|(s, _)| s)
                .collect()
        };
        self.entity.update(cx, |input, _cx| {
            input.line_layouts = std::mem::take(&mut prepaint.lines);
            input.line_starts = line_starts;
            input.last_bounds = Some(bounds);
        });
        if focus_handle.is_focused(window) && let Some(cursor) = prepaint.cursor.take() {
            window.paint_quad(cursor);
        }
    }
}

impl Render for LineEditor {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .key_context("LineEdit")
            .track_focus(&self.focus_handle(cx))
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::newline))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .child(EditElement { entity: cx.entity() })
    }
}

#[cfg(test)]
mod fuzzy_tests {
    use super::*;

    fn cats(pairs: &[(&str, usize)]) -> Vec<CategorySuggestion> {
        pairs
            .iter()
            .map(|(name, count)| CategorySuggestion {
                name: name.to_string(),
                count: *count,
            })
            .collect()
    }

    #[test]
    fn levenshtein_matches_reference_values() {
        assert_eq!(levenshtein("kitten", "sitting"), 3);
        assert_eq!(levenshtein("work", "work"), 0);
        assert_eq!(levenshtein("", "abc"), 3);
    }

    #[test]
    fn empty_query_returns_top_categories_by_count() {
        let c = cats(&[("email", 1), ("work", 5), ("fun", 3)]);
        let out = fuzzy_search_categories(&c, "  ", 3);
        let names: Vec<&str> = out.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, vec!["work", "fun", "email"]);
    }

    #[test]
    fn exact_prefix_ranks_first_and_matches_case_insensitively() {
        let c = cats(&[("email", 2), ("work", 9), ("workflow", 9)]);
        let out = fuzzy_search_categories(&c, "WORK", 3);
        assert_eq!(out[0].name, "work");
        assert!(out.iter().any(|s| s.name == "workflow"));
    }

    #[test]
    fn gibberish_is_filtered_out_by_the_score_cutoff() {
        let c = cats(&[("work", 1), ("email", 1)]);
        assert!(fuzzy_search_categories(&c, "zzzzzzz", 3).is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hex_color_accepts_hashless_and_hashed() {
        assert_eq!(parse_hex_color("#8b5cf6"), 0x8b5cf6);
        assert_eq!(parse_hex_color("8b5cf6"), 0x8b5cf6);
        assert_eq!(parse_hex_color(" #10b981 "), 0x10b981);
        assert_eq!(parse_hex_color("nope"), DEFAULT_ACCENT);
        assert_eq!(parse_hex_color("#12345"), 0x8b5cf6);
        assert_eq!(parse_hex_color(""), 0x8b5cf6);
    }

    #[test]
    fn on_accent_white_for_dark_accents_black_for_light() {
        for accent in [0x8b5cf6, 0xa78bfa, 0x6366f1, 0x3b82f6, 0x06b6d4, 0x10b981, 0xf97316, 0xef4444] {
            assert_eq!(on_accent(accent), 0xffffff, "accent {:06x}", accent);
        }
        for accent in [0x22c55e, 0xf59e0b] {
            assert_eq!(on_accent(accent), 0x17171c, "accent {:06x}", accent);
        }
    }

    #[test]
    fn on_accent_extremes() {
        assert_eq!(on_accent(0xffffff), 0x17171c);
        assert_eq!(on_accent(0x000000), 0xffffff);
    }

    #[test]
    fn mix_over_blends_channels() {
        assert_eq!(mix_over(0x808080, 0.5, 0x000000), 0x404040);
        assert_eq!(mix_over(0x102030, 1.0, 0xffffff), 0x102030);
        assert_eq!(mix_over(0x102030, 0.0, 0x556677), 0x556677);
    }

    #[test]
    fn lighten_mixes_toward_white() {
        assert_eq!(lighten(0x000000), 0x404040);
        assert_eq!(lighten(0xffffff), 0xffffff);
        assert!(lighten(0x8b5cf6) > 0x8b5cf6);
    }

    #[test]
    fn badge_labels_cap_long_counts() {
        assert_eq!(badge_label(0), "0");
        assert_eq!(badge_label(42), "42");
        assert_eq!(badge_label(999), "999");
        assert_eq!(badge_label(1200), "999+");
    }
}

#[cfg(test)]
mod app_filter_tests {
    use super::*;

    fn rows(exes: &[(&str, &str)]) -> Vec<AppRow> {
        exes.iter()
            .map(|(exe, title)| AppRow {
                exe: exe.to_string(),
                title: title.to_string(),
                icon_path: None,
            })
            .collect()
    }

    #[test]
    fn empty_query_returns_every_row_in_order() {
        let rows = rows(&[("code.exe", "Visual Studio Code"), ("notepad.exe", "Notepad")]);
        assert_eq!(filter_app_rows(&rows, "").len(), 2);
        assert_eq!(filter_app_rows(&rows, "   ").len(), 2);
    }

    #[test]
    fn query_matches_exe_or_title_case_insensitively() {
        let rows = rows(&[("code.exe", "Visual Studio Code"), ("notepad.exe", "Notepad")]);
        let hits = filter_app_rows(&rows, "CODE");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].exe, "code.exe");
        let by_title = filter_app_rows(&rows, "note Pad");
        assert!(by_title.is_empty(), "substring matching never splits words");
        let by_title = filter_app_rows(&rows, "notepad");
        assert_eq!(by_title[0].title, "Notepad");
    }

    #[test]
    fn unmatched_queries_filter_everything() {
        let rows = rows(&[("code.exe", "Visual Studio Code")]);
        assert!(filter_app_rows(&rows, "zzz").is_empty());
    }
}

#[cfg(test)]
mod trill_runs_tests {
    use super::*;
    use gpui::font;

    #[test]
    fn compose_trill_runs_tiles_line_and_colors_tokens() {
        let f = font("Consolas");

        // empty line stays a single zero-length run, matching the plain path
        let runs = compose_trill_runs("", f.clone());
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].len, 0);

        // every byte covered exactly once, no zero-length runs
        let line = "let x = 42 // note";
        let runs = compose_trill_runs(line, f.clone());
        let mut covered = 0usize;
        for r in &runs {
            assert!(r.len > 0);
            covered += r.len;
        }
        assert_eq!(covered, line.len());

        // sequence: let | " x " | = | " " | 42 | " " | // note — the tokenizer
        // already merges adjacent same-color spans; composer keeps them
        let expect: Vec<Hsla> = [
            crate::docs::CODE_KEYWORD,
            crate::docs::CODE_TEXT,
            crate::docs::CODE_PUNCT,
            crate::docs::CODE_TEXT,
            crate::docs::CODE_NUMBER,
            crate::docs::CODE_TEXT,
            crate::docs::CODE_COMMENT,
        ]
        .iter()
        .map(|&c| Hsla::from(rgb(c)))
        .collect();
        let colors: Vec<Hsla> = runs.iter().map(|r| r.color).collect();
        assert_eq!(colors, expect);

        // builtin-only line collapses to one violet run
        let runs = compose_trill_runs("lower", f);
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].len, 5);
        assert_eq!(runs[0].color, Hsla::from(rgb(crate::docs::CODE_KEYWORD)));
    }
}
