//! Reusable UI widgets + theme palette.
//!
//! `LineEditor` is adapted from the gpui 0.3 `input.rs` example (the correct
//! 0.3 text-input pattern: a custom `Element` painting shaped lines with an
//! `ElementInputHandler`), extended to support multi-line content.

use gpui::{
    actions, anchored, canvas, deferred, div, ease_out_quint, fill, hsla, percentage, point,
    prelude::*, pulsating_between, px, relative, rgb, rgba, svg, Anchor, Animation, AnimationExt,
    App, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable, FontWeight,
    GlobalElementId, InspectorElementId, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PaintQuad, Pixels, Point, ShapedLine, SharedString, SpringAnimation,
    SpringConfig, Style, TextRun, Transformation, UTF16Selection, Window,
};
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

// ---------------------------------------------------------------------------
// Palette — legacy/src/styles/variables.css
// ---------------------------------------------------------------------------
pub const BG_PRIMARY: u32 = 0x0d0d0d;
pub const BG_SIDEBAR: u32 = 0x151515;
pub const BG_TERTIARY: u32 = 0x1e1e1e;
pub const BG_CARD: u32 = 0x1a1a1a;
pub const BG_HOVER: u32 = 0x252525;
pub const BG_INPUT: u32 = 0x181818;
pub const CODE_BG: u32 = 0x1f1f26; // docs code-card background
pub const BORDER: u32 = 0x2a2a2a;
/// forms.css `.input-field` bg — same value as BG_INPUT, named for the shells.
pub const INPUT_BG: u32 = BG_INPUT;
pub const TEXT_PRIMARY: u32 = 0xf5f5f5;
pub const TEXT_SECONDARY: u32 = 0xa0a0a0;
pub const TEXT_MUTED: u32 = 0x666666;
pub const SUCCESS: u32 = 0x22c55e;
pub const DANGER: u32 = 0xef4444;
pub const DANGER_MUTED: u32 = 0x3a2020; // danger @15% over BG_CARD
pub const DANGER_MUTED_HOVER: u32 = 0x5a2727; // danger @30% over BG_CARD
pub const DEFAULT_ACCENT: u32 = 0x8b5cf6;

/// Mono font for code cards (Windows ships Consolas; legacy CSS listed
/// JetBrains Mono/Fira Code first with a generic monospace fallback).
pub const CODE_FONT: &str = "Consolas";

pub const RADIUS_SM: Pixels = px(6.);
pub const RADIUS_MD: Pixels = px(10.);
pub const RADIUS_LG: Pixels = px(14.);
pub const RADIUS_PILL: Pixels = px(12.);

/// Parse `#rrggbb` (or `rrggbb`) into an rgb value, defaulting to the violet
/// accent on bad input (e.g. a legacy theme color we can't parse).
pub fn parse_hex_color(hex: &str) -> u32 {
    let h = hex.trim().trim_start_matches('#');
    (h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(h, 16).ok())
        .flatten()
        .unwrap_or(DEFAULT_ACCENT)
}

/// WCAG readable foreground for TEXT/ICONS sitting on an accent-colored fill.
///
/// Computes the relative luminance of `accent` (linearized sRGB:
/// L = 0.2126·R + 0.7152·G + 0.0722·B) and returns white below the ~0.4
/// threshold, near-black (0x17171c) above — so light accents (amber, green)
/// carry dark ink and dark ones (violet, indigo) carry white.
pub fn on_accent(accent: u32) -> u32 {
    let lin = | ch: u32 | {
        let c = (ch & 0xff) as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let lum = 0.2126 * lin(accent >> 16) + 0.7152 * lin(accent >> 8) + 0.0722 * lin(accent);
    if lum < 0.4 { 0xffffff } else { 0x17171c }
}

/// Mix a color 25% toward white (legacy `--accent-hover` behavior).
pub fn lighten(c: u32) -> u32 {
    let mix = |ch: u32| {
        let v = (ch & 0xff) as f32 / 255.0;
        let v = (v + (1.0 - v) * 0.25) * 255.0;
        (v.round() as u32).min(0xff)
    };
    (mix((c >> 16) & 0xff) << 16) | (mix((c >> 8) & 0xff) << 8) | mix(c & 0xff)
}

/// Solid blend of `fg` at `alpha` over `bg` (for accent-muted chips).
pub fn mix_over(fg: u32, alpha: f32, bg: u32) -> u32 {
    let ch = |c: u32, sh: u32| {
        let f = ((c >> sh) & 0xff) as f32;
        let b = ((bg >> sh) & 0xff) as f32;
        ((b + (f - b) * alpha).round() as u32).min(0xff)
    };
    (ch(fg, 16) << 16) | (ch(fg, 8) << 8) | ch(fg, 0)
}

// ---------------------------------------------------------------------------
// Motion — gpui 0.3 has NO CSS-style transitions (verified: src/styled.rs and
// src/style.rs expose no `.transition(...)` / hover-transition API, and hover
// state is not queryable at render time), so hover backgrounds snap instantly
// and we deliberately do NOT hand-roll per-element hover fades. All other
// motion goes through `with_animation` / `with_spring`, which automatically
// honor `App::reduce_motion` (oneshot anims render their end state, springs
// snap to target, no frames are scheduled). App::set_reduce_motion is wired
// in main.rs; TODO: honor the Windows "animate controls" system setting.
// NOTE: `with_transformation` exists only on `Svg` in this version, so Div
// motion is opacity/layout-driven (fades), never transform slides.
// ---------------------------------------------------------------------------

/// Retargetable move spring (sidebar width): critically damped (ζ≈1.0,
/// ωn≈22.4 rad/s → ~180ms settle), no overshoot.
pub const SPRING_MOVE: SpringConfig = SpringConfig::new(500., 44.7, 1.);
/// Toggle knob only — slightly underdamped (ζ≈0.6) for a small bounce.
pub const SPRING_KNOB: SpringConfig = SpringConfig::new(320., 21.5, 1.);

/// Snappy one-shot fade-in (ease-out quint): view switches, popups, banners,
/// labels that mount fresh. Replays whenever the wrapped element remounts.
pub fn fade_in(ms: u64) -> Animation {
    Animation::new(Duration::from_millis(ms)).with_easing(ease_out_quint())
}

/// Rotates an svg icon to `deg` while `on` and back to 0 while not; the
/// sweep replays on every state flip because the element id changes with the
/// state. Used for chevrons on collapsible groups, the recents toggle and the
/// sidebar collapse/expand arrows.
pub fn rotating_icon(
    name: &str,
    size_px: impl PixelSize,
    color: u32,
    deg: f32,
    on: bool,
    id: impl Into<ElementId>,
) -> gpui::AnimationElement<gpui::Svg> {
    icon(name, size_px, color).with_animation(id, fade_in(160), move |svg, delta| {
        svg.with_transformation(Transformation::rotate(percentage(
            if on { deg } else { 0.0 } * delta,
        )))
    })
}

/// Staggered list-row entrance: fade-in plus a small settle from +6px above.
/// Each row holds for `idx * 20ms` before its 150ms sweep, so a view switch
/// reads as a cascade. Rows replay on view switches (fresh mount) but not on
/// search re-filtering (element ids persist per position).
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

/// Success pulse for the install/uninstall actions: a small chip whose
/// opacity breathes (pulsating alpha) for as long as the app shows it.
pub fn pulse(ms: u64) -> Animation {
    Animation::new(Duration::from_millis(ms))
        .repeat()
        .with_easing(pulsating_between(0.35, 1.0))
}

/// Spinning loader icon (gpui svg_animation.rs rotate pattern). Loops forever;
/// with reduced motion it renders the start frame statically.
pub fn spinner(size_px: impl PixelSize, color: u32) -> gpui::AnimationElement<gpui::Svg> {
    icon("Loader", size_px, color).with_animation(
        "spinner",
        Animation::new(Duration::from_millis(900)).repeat(),
        |svg, delta| svg.with_transformation(Transformation::rotate(percentage(delta))),
    )
}

// ---------------------------------------------------------------------------
// Spacing rhythm tokens — the shared layout vocabulary for every view
// (page padding > card padding > panel padding; gaps: header, section,
// block, control row, label↔control, list rows)
// ---------------------------------------------------------------------------

pub const PAD_PAGE: Pixels = px(20.); // page scroll container padding
pub const PAD_FORM: Pixels = px(24.); // form-panel padding (forms.css)
pub const PAD_INPUT_X: Pixels = px(14.); // input/textarea/select-shel horizontal padding
pub const PAD_INPUT_Y: Pixels = px(10.); // input/textarea/select-shell vertical padding
pub const PAD_CARD_X: Pixels = px(16.); // card horizontal padding
pub const PAD_CARD_Y: Pixels = px(12.); // card vertical padding
pub const PAD_PANEL_X: Pixels = px(12.); // nested panel horizontal padding
pub const PAD_PANEL_Y: Pixels = px(10.); // nested panel vertical padding
pub const GAP_HEADER: Pixels = px(16.); // below the view header
pub const GAP_SECTION: Pixels = px(14.); // major section gap (header→search→list, form footers)
pub const GAP_BLOCK: Pixels = px(12.); // between blocks inside a view
pub const GAP_CONTROL: Pixels = px(8.); // between controls in a row
pub const GAP_FIELD: Pixels = px(6.); // label ↔ control ↔ helper text (forms.css 6px)
pub const GAP_LIST: Pixels = px(8.); // between list cards
pub const EDITOR_MIN_H: Pixels = px(40.); // single-line editor shell floor
pub const EDITOR_MIN_H_MULTI: Pixels = px(80.); // textarea floor (forms.css min-height 80px)

// ---------------------------------------------------------------------------
// Shared little builders
// ---------------------------------------------------------------------------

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

/// Pill button with a leading lucide icon (e.g. Download / Trash on packages).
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

/// Legacy toggle switch: 38x22 pill with a sliding 16px knob (toggles.css).
/// The knob position is spring-driven (`with_spring` keyed on the track id):
/// state changes animate the knob between the ends with a small bounce and
/// preserve velocity across rapid re-toggles. Newly mounted toggles start at
/// their target (no animation on list re-render).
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

/// Text badge ("code" chip) for trigger text / var names. Capped width with
/// truncation so a long trigger can not push the row's action buttons out.
pub fn code_badge(text: impl Into<SharedString>, accent: u32) -> gpui::Div {
    div()
        .min_w_0()
        .max_w(px(260.))
        .px(px(7.))
        .py(px(2.))
        .rounded(RADIUS_PILL)
        .text_sm()
        .bg(rgb(mix_over(accent, 0.15, BG_CARD)))
        .text_color(rgb(accent))
        .truncate()
        .child(text.into())
}

/// Input shell: wraps a `LineEditor` with the exact forms.css input look —
/// bg #181818, 1px #2a2a2a border, radius 10px, padding 10px 14px, text
/// #f5f5f5, placeholder #666666 (in EditElement), focus border tweening to
/// the accent (150ms). Multi-line editors render as the legacy textarea:
/// 13px JetBrains-Mono-class font with an 80px floor. `cx` reads the editor
/// so single vs multi stays single-sourced. `key` must be unique among
/// sibling shells so the element ids do not collide.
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

// ---------------------------------------------------------------------------
// Icons (embedded lucide SVGs via the asset source)
// ---------------------------------------------------------------------------

/// Accepts float or integer size literals for icons (`14` vs `14.`).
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

/// Tintable monochrome SVG. `name` is the lucide icon file stem, e.g. "Zap".
/// gpui rasterizes the stroke SVG to an alpha mask and fills it with the
/// text color, so pass the desired tint as `color`.
pub fn icon(name: &str, size_px: impl PixelSize, color: u32) -> gpui::Svg {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(px(size_px.to_f32_px()))
        .text_color(rgb(color))
}

/// Small square svg icon button (Edit2 / Trash / X rows).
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

/// Button with a leading icon + label. `fg` is computed for the accent bg.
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

/// Search input: the shared editor inside an input shell with a Search icon
/// (same forms.css shell tokens as edit_shell; one per view, so a fixed ring
/// key is safe).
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

/// Fixed page container: full-size flex column with page padding; NOT
/// scrollable. Views pin their header inside this and scroll the content
/// below through `content_scroll`, so headers/search chrome stay put while
/// long lists scroll in the content area (minimum window 800x500 stays sane).
pub fn page_root() -> gpui::Div {
    div().flex().flex_col().w_full().h_full().p(PAD_PAGE)
}

/// The scrollable content area under a pinned header: flex_1 + min_h(0) so it
/// shrinks with the window and `overflow_y_scroll` actually engages.
pub fn content_scroll(id: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
}

/// A small form label (forms.css): 13px, weight 500, #a0a0a0, muted icon.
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

/// One-line muted helper text under a form control (text-xs, no extra margin —
/// the parent field column's GAP_FIELD supplies the spacing).
pub fn field_help(lang: &str, key: &str) -> Option<gpui::Div> {
    Some(
        div()
            .text_xs()
            .text_color(rgb(TEXT_MUTED))
            .child(crate::i18n::t(lang, key)),
    )
}

// ---------------------------------------------------------------------------
// Fuzzy category matching — ported from legacy/src/utils/fuzzy.ts
// (fuzzySearchCategories): Levenshtein similarity + startsWith / contains /
// popularity bonuses, cutoff 0.3, limit 3. Empty query returns the top
// categories by count.
// ---------------------------------------------------------------------------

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

/// Editable category combobox for the trigger form, matching the original
/// app (legacy/src/components/TriggerForm.tsx): an input field the user types
/// into; while open, a dropdown under the input lists fuzzy-matched existing
/// categories with their trigger counts and a Check icon on the row equal to
/// the current value; picking a row fills the input and closes; typing free
/// text is allowed (new categories are created on save). The PopupSelect
/// widget remains for plain choice dropdowns (language, font size).
/// `edit` is the shared LineEditor for the value; `open` mirrors the app's
/// open flag: the parent opens on focus/click (`on_open`) and typing (it
/// observes the editor); rows close via `on_pick`; outside clicks close via
/// `on_close`.
///
/// The editor spans the full width of its row (the legacy combobox occupies
/// a full form column; in the gpui form the row is the whole panel). The
/// suggestion card is anchored like the popup menus: it `attach()`es to the
/// input element's captured window-space bounds (`anchor` tracker) — directly
/// under the typed text, as wide as the input, flipping above when the window
/// bottom would clip it — 4px down, the legacy .category-dropdown
/// margin-top.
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
        // The input shell is the card's anchor element: record its window
        // bounds each paint (no click/pointer data involved).
        .child(anchor_probe(anchor))
        // Opening on click (the editor focuses on mouse-down inside); the
        // LineEditor child does not stop propagation, so the click bubbles.
        .on_click(cx.listener(move |this, _, window, cx| (on_open)(this, window, cx)));

    // Card spans the input's full rendered width (legacy .category-dropdown
    // is left:0; right:0 under the input).
    let card_w = anchor_of(anchor).map(|b| b.size.width).unwrap_or(px(200.));
    let suggestions_is_empty = suggestions.is_empty();
    let current = current.trim().to_string();
    let card = if suggestions_is_empty {
        // Nothing matches (or no categories exist yet): show the i18n'd
        // "will be a new category" sentence instead of an empty card; the
        // typed name still saves as-is.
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
    // Open fade: the card mounts fresh whenever the combobox opens; wrap
    // LAST so on_mouse_down_out stays registered.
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
            // Same element-anchored placement as the popup menus: the card's
            // top-left lands on the input element's bottom-left (window
            // space), flipping above when the window bottom would clip it.
            // The 4px offset is the legacy .category-dropdown margin-top; the
            // attach flip negates it on the way up.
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

/// The dark rounded dropdown card shell shared by the combobox suggestion
/// rows and the "new category" hint (forms.css dropdown tokens: bg #1a1a1a,
/// border #2a2a2a, radius 10px, items padding 8px 12px, hover #252525).
/// `w` spans the anchoring control's width (legacy .category-dropdown is
/// left:0;right:0 under its input).
fn base_card(id: SharedString, w: Pixels) -> gpui::Stateful<gpui::Div> {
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
        .shadow_lg()
}

// ---------------------------------------------------------------------------
// PopupSelect — a polished dropdown replacing the legacy <select>
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct SelectOption {
    pub value: SharedString,
    pub label: String,
    /// Lucide icon file stem rendered before the label.
    pub icon: Option<&'static str>,
    /// One-line helper text shown muted on the second line.
    pub desc: Option<String>,
}

/// Window-space anchor for element-attached dropdowns: the control's real
/// bounds, captured at paint time by an inset-zero canvas child. No click or
/// pointer coordinates are involved (a `ClickEvent` only ever carries the
/// pointer position, which estimates the control badly when the control is
/// wider than a line box). `window.layout_bounds` adds the accumulated
/// element offset, so the captured bounds are true window coordinates even
/// inside scrolled panels.
///
/// Each widget call site holds its own tracker (created via
/// [`anchor_tracker`]); the probe refreshes it on every paint.
pub type AnchorTracker = std::sync::Arc<std::sync::Mutex<Option<Bounds<Pixels>>>>;

/// Create an anchor slot. One per dropdown control.
pub fn anchor_tracker() -> AnchorTracker {
    std::sync::Arc::new(std::sync::Mutex::new(None))
}

/// Currently captured window-space bounds, if the control has painted at
/// least once.
fn anchor_of(t: &AnchorTracker) -> Option<Bounds<Pixels>> {
    t.lock().ok().and_then(|b| *b)
}

/// Paint-time bounds recorder: an absolute, inset-zero canvas stretched over
/// its parent control; its prepaint closure receives the element's final
/// bounds. Must be added as the LAST child of the control being measured.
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

/// A select-like control: button trigger with a ChevronDown that opens a
/// floating dark card (deferred + anchored, so it escapes scroll clipping),
/// hover states, per-item icons and a Check mark on the selected row.
///
/// Anchoring (popover.rs pattern): the trigger carries an inset-zero canvas
/// probe that records the trigger ELEMENT'S window-space bounds on every
/// paint; the card `attach()`es to those bounds — its top-left lands on the
/// trigger's bottom-left, the card is exactly as wide as the trigger, and
/// gpui's built-in attach flip moves it ABOVE the trigger when the window
/// bottom would clip it (never sideways). No pointer-position bounds capture.
///
/// The trigger is an input-field shell (forms.css): same height, padding, bg
/// and radius as edit_shell, 12px gray chevron inset 12px from the right
/// edge like the legacy select caret, and the input shells' border ring
/// (150ms accent tween driven by the open state, no hover styling).
///
/// Pass `on_toggle` (open/close, usually flips a bool + notify), `on_pick`
/// (stores the choice + closes) and `on_close` (outside-click dismissal).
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
        // Legacy select caret geometry (forms.css select.input-field): 12px
        // caret image with its right edge 0.75rem (12px) from the box edge
        // and text stopping 2rem (32px) in. Right padding 12 + 12px caret +
        // 8px gap reproduce that exactly; the left keeps the input padding.
        .pl(PAD_INPUT_X)
        // Right side tightens to the legacy caret inset; vertical padding
        // stays the input token so the trigger grows with rem like inputs.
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
        // Bounds probe must be painted inside the trigger: it measures the
        // trigger's own box (padding box — the 1px border is the only delta).
        .child(anchor_probe(anchor))
        .on_click(cx.listener(move |this, _, window, cx| (on_toggle)(this, window, cx)));
    // Border ring identical to the input shells: the 150ms accent tween driven
    // by the open state (the trigger's focus analog), keyed so it replays on
    // every open/close flip. forms.css defines no :hover on .input-field, so
    // the trigger has no hover styling either.
    let trigger = trigger.with_animation(
        ElementId::NamedInteger(SharedString::from(format!("{id}-ring")), open as u64),
        Animation::new(Duration::from_millis(150)).with_easing(ease_out_quint()),
        move |el, delta| {
            let t = if open { delta } else { 1.0 - delta };
            el.border_color(rgb(mix_over(accent, t, BORDER)))
        },
    );

    // Card width = the trigger's real rendered width, captured at paint —
    // the menu reads as an extension of the control.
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
    // Open animation: quick fade-in each time the menu mounts. The animation
    // wraps the element LAST so on_mouse_down_out (stateful interactivity)
    // stays registered; it replays on every open because the card only
    // exists while `open`.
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
            // anchor() default is TopLeft; attach() puts that corner of the
            // card on the trigger's bottom-left (window space). The built-in
            // attach flip only engages when the card overflows the window —
            // it moves the card ABOVE the trigger (its bottom-left onto the
            // trigger's top-left), never sideways. The margin snap keeps the
            // final box inside the window.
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

// ---------------------------------------------------------------------------
// LineEditor — single- or multi-line text input (gpui 0.3 pattern)
// ---------------------------------------------------------------------------

pub struct LineEditor {
    focus_handle: FocusHandle,
    content: SharedString,
    placeholder: SharedString,
    pub multiline: bool,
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
    /// Create inside any context; `content` may be pre-filled (cursor at end).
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

    /// FocusHandle clone so parents can focus this editor from listeners.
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

    /// Line index containing `offset` (the last line owns end-of-content).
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

    /// Previous char boundary at or before `offset` (byte-wise; no
    /// unicode-segmentation dependency).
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
        // single-line editors do nothing; the action is consumed so it does
        // not bubble as an unhandled action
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
        // Click-to-focus: input.rs focuses the handle on interaction; without
        // this, editors are only reachable via the programmatic focus at form
        // open.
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
        // Sanitize byte offsets onto UTF-8 char boundaries.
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

/// Split `content` into `(line_start_byte, line_text)` pairs, one per `\n`.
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
        let lh = window.line_height();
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
            // #666666 placeholder (forms.css)
            (input.placeholder.clone(), hsla(0., 0., 0.4, 1.))
        } else {
            (content.clone(), style.color)
        };

        let font_size = style.font_size.to_pixels(window.rem_size());
        let lh = window.line_height();

        let lines: Vec<(usize, SharedString)> = split_lines(&display_text)
            .into_iter()
            .map(|(start, text)| (start, SharedString::from(text)))
            .collect();

        let mut shaped = Vec::with_capacity(lines.len());
        for (_, text) in &lines {
            let run = TextRun {
                len: text.len(),
                font: style.font(),
                color: text_color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            shaped.push(window.text_system().shape_line(
                text.clone(),
                font_size,
                &[run],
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
        let lh = window.line_height();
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
        // bad input -> default violet
        assert_eq!(parse_hex_color("nope"), DEFAULT_ACCENT);
        assert_eq!(parse_hex_color("#12345"), 0x8b5cf6);
        assert_eq!(parse_hex_color(""), 0x8b5cf6);
    }

    #[test]
    fn on_accent_white_for_dark_accents_black_for_light() {
        // violet/indigo/blue/cyan/emerald/orange/red family -> white ink
        // (relative luminance below 0.4)
        for accent in [0x8b5cf6, 0xa78bfa, 0x6366f1, 0x3b82f6, 0x06b6d4, 0x10b981, 0xf97316, 0xef4444] {
            assert_eq!(on_accent(accent), 0xffffff, "accent {:06x}", accent);
        }
        // bright green / amber -> dark ink (luminance above 0.4)
        for accent in [0x22c55e, 0xf59e0b] {
            assert_eq!(on_accent(accent), 0x17171c, "accent {:06x}", accent);
        }
    }

    #[test]
    fn on_accent_extremes() {
        // pure white bg -> black ink; pure black bg -> white ink
        assert_eq!(on_accent(0xffffff), 0x17171c);
        assert_eq!(on_accent(0x000000), 0xffffff);
    }

    #[test]
    fn mix_over_blends_channels() {
        // 50% gray over black
        assert_eq!(mix_over(0x808080, 0.5, 0x000000), 0x404040);
        // 100% keeps fg
        assert_eq!(mix_over(0x102030, 1.0, 0xffffff), 0x102030);
        // 0% keeps bg
        assert_eq!(mix_over(0x102030, 0.0, 0x556677), 0x556677);
    }

    #[test]
    fn lighten_mixes_toward_white() {
        assert_eq!(lighten(0x000000), 0x404040); // 25% toward white
        assert_eq!(lighten(0xffffff), 0xffffff);
        assert!(lighten(0x8b5cf6) > 0x8b5cf6);
    }
}
