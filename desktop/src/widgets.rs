//! Reusable UI widgets + theme palette.
//!
//! `LineEditor` is adapted from the gpui 0.3 `input.rs` example (the correct
//! 0.3 text-input pattern: a custom `Element` painting shaped lines with an
//! `ElementInputHandler`), extended to support multi-line content.

use gpui::{
    actions, div, fill, hsla, prelude::*, px, relative, rgb, rgba, App, Bounds, ClipboardItem,
    Context, CursorStyle, Element, ElementId, ElementInputHandler, Entity, EntityInputHandler,
    FocusHandle, Focusable, GlobalElementId, InspectorElementId, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, Pixels, Point, ShapedLine,
    SharedString, Style, TextRun, UTF16Selection, Window,
};
use std::ops::Range;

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
pub const BORDER: u32 = 0x2a2a2a;
pub const TEXT_PRIMARY: u32 = 0xf5f5f5;
pub const TEXT_SECONDARY: u32 = 0xa0a0a0;
pub const TEXT_MUTED: u32 = 0x666666;
pub const SUCCESS: u32 = 0x22c55e;
pub const DANGER: u32 = 0xef4444;
pub const DANGER_MUTED: u32 = 0x3a2020; // danger @15% over BG_CARD
pub const DANGER_MUTED_HOVER: u32 = 0x5a2727; // danger @30% over BG_CARD
pub const ACCENT_TEXT: u32 = 0xffffff;
pub const DEFAULT_ACCENT: u32 = 0x8b5cf6;

pub const RADIUS_SM: Pixels = px(6.);
pub const RADIUS_MD: Pixels = px(10.);
pub const RADIUS_LG: Pixels = px(14.);

/// Parse `#rrggbb` (or `rrggbb`) into an rgb value, defaulting to the violet
/// accent on bad input (e.g. a legacy theme color we can't parse).
pub fn hex_to_rgb(hex: &str) -> u32 {
    let h = hex.trim().trim_start_matches('#');
    (h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(h, 16).ok())
        .flatten()
        .unwrap_or(DEFAULT_ACCENT)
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

pub fn btn_primary(id: impl Into<ElementId>, label: &str, accent: u32) -> gpui::Stateful<gpui::Div> {
    btn_common(
        id,
        label.to_string(),
        BtnColors {
            bg: accent,
            bg_hover: lighten(accent),
            fg: ACCENT_TEXT,
        },
    )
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

/// Small install/uninstall pill button (`btn-small` in buttons.css).
pub fn btn_pill(
    id: impl Into<ElementId>,
    label: &str,
    accent: u32,
    danger: bool,
) -> gpui::Stateful<gpui::Div> {
    let (bg, hover, fg) = if danger {
        (DANGER_MUTED, DANGER_MUTED_HOVER, DANGER)
    } else {
        (accent, lighten(accent), ACCENT_TEXT)
    };
    div()
        .id(id)
        .px(px(11.))
        .py(px(5.))
        .rounded(RADIUS_SM)
        .text_xs()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .cursor_pointer()
        .hover(move |style| style.bg(rgb(hover)))
        .child(label.to_string())
}

/// Small square icon button (edit ✎ / delete ✕).
pub fn icon_btn(
    id: impl Into<ElementId>,
    glyph: &str,
    color: u32,
    danger: bool,
) -> gpui::Stateful<gpui::Div> {
    let bg = if danger {
        DANGER_MUTED
    } else {
        BG_HOVER
    };
    div()
        .id(id)
        .w(px(28.))
        .h(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(RADIUS_SM)
        .text_sm()
        .bg(rgb(bg))
        .text_color(rgb(color))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(if danger { DANGER_MUTED_HOVER } else { BG_HOVER })))
        .child(glyph.to_string())
}

/// Legacy toggle switch: 38x22 pill with a sliding 16px knob (toggles.css).
pub fn toggle(id: impl Into<ElementId>, on: bool, accent: u32) -> gpui::Stateful<gpui::Div> {
    let (track, knob, border) = if on {
        (accent, ACCENT_TEXT, accent)
    } else {
        (BG_TERTIARY, TEXT_MUTED, BORDER)
    };
    div()
        .id(id)
        .w(px(38.))
        .h(px(22.))
        .flex()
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
                .ml(if on { px(19.) } else { px(2.) })
                .bg(rgb(knob)),
        )
}

/// Text badge ("code" chip) for trigger text / var names.
pub fn code_badge(text: impl Into<SharedString>, accent: u32) -> gpui::Div {
    div()
        .px(px(7.))
        .py(px(2.))
        .rounded(RADIUS_SM)
        .text_sm()
        .bg(rgb(mix_over(accent, 0.15, BG_CARD)))
        .text_color(rgb(accent))
        .child(text.into())
}

/// Input shell: wraps a `LineEditor` with the legacy input look; highlight
/// the border with the accent when the editor is focused.
pub fn edit_shell(edit: Entity<LineEditor>, focused: bool, accent: u32) -> gpui::Div {
    div()
        .flex()
        .flex_1()
        .w_full()
        .min_h(px(34.))
        .px(px(10.))
        .py(px(7.))
        .rounded(RADIUS_MD)
        .bg(rgb(BG_INPUT))
        .border_1()
        .border_color(rgb(if focused { accent } else { BORDER }))
        .child(edit)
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
            (input.placeholder.clone(), hsla(0., 0., 1., 0.18))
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
