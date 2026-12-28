//! Plan B · Mist-Teal cockpit shell.
//!
//! Geometry and hit testing are delegated to the classic `Chrome` so the new
//! skin cannot drift from the proven interaction model; only the visual layer
//! is replaced with the Mist-Teal glass language. Playback, decode, input and
//! IPC are untouched.

use crate::{
    chrome::{
        dot, fill, monitor_colored, rect, rgb, rounded, scale, text, title_height, Button, Chrome,
        ScreenTabSlot, TitleTabsLayout,
    },
    loading,
    shell::PlayerShell,
    stream_bar::DisplayItem,
};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::{
        CreateFontW, CreatePen, DeleteObject, HDC, HFONT, LineTo, MoveToEx, SelectObject, DT_CENTER,
        DT_LEFT, PS_SOLID,
    },
    UI::HiDpi::GetDpiForWindow,
};

// Plan B · Mist-Teal tokens, kept in sync with `client_stream_bar::theme` so the
// stream panel and the window chrome read as one surface.
const BAR_BG: u32 = rgb(0x16, 0x22, 0x2b);
const SURFACE_DEEP: u32 = rgb(0x0e, 0x15, 0x1b);
const CARD_BG: u32 = rgb(0x1c, 0x2a, 0x33);
const CARD_HOVER: u32 = rgb(0x26, 0x36, 0x3f);
const BAR_EDGE: u32 = rgb(0x37, 0x41, 0x49);
const HAIRLINE: u32 = rgb(0x2e, 0x3c, 0x45);
const ACCENT: u32 = rgb(0x8e, 0xc5, 0xd0);
const ON_ACCENT: u32 = rgb(0x0f, 0x1c, 0x22);
const TEXT_PRIMARY: u32 = rgb(0xf1, 0xf5, 0xf9);
const TEXT_SECONDARY: u32 = rgb(0xb8, 0xcb, 0xd9);
const EMERALD: u32 = rgb(0x4a, 0xde, 0x80);
const EMERALD_PILL: u32 = rgb(0x1a, 0x33, 0x26);
const DANGER_BG: u32 = rgb(0x39, 0x2e, 0x36);
const DANGER_RIM: u32 = rgb(0x5a, 0x3a, 0x41);
const DANGER_TEXT: u32 = rgb(0xf8, 0x71, 0x71);
const DANGER_PRESSED: u32 = rgb(0x4e, 0x26, 0x26);

// Exposed for tests that assert the painted palette.
#[cfg(test)]
pub(crate) const TEST_ACCENT: u32 = ACCENT;
#[cfg(test)]
pub(crate) const TEST_BAR_BG: u32 = BAR_BG;

pub(crate) struct MistShell {
    inner: Chrome,
    dpi: i32,
    title: HFONT,
    body: HFONT,
    heading: HFONT,
}

impl MistShell {
    pub(crate) unsafe fn new(window: HWND) -> Self {
        let inner = Chrome::new(window);
        let dpi = GetDpiForWindow(window).max(96) as i32;
        let face: Vec<u16> = "Microsoft YaHei UI".encode_utf16().chain([0]).collect();
        let font = |size, weight| {
            CreateFontW(
                -scale(dpi, size),
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                face.as_ptr(),
            )
        };
        Self {
            inner,
            dpi,
            title: font(14, 600),
            body: font(13, 400),
            heading: font(25, 700),
        }
    }

    fn s(&self, logical: i32) -> i32 {
        scale(self.dpi, logical)
    }

    #[cfg(test)]
    pub(crate) fn for_test(dpi: i32) -> Self {
        let face: Vec<u16> = "Microsoft YaHei UI".encode_utf16().chain([0]).collect();
        let font = |size, weight| unsafe {
            CreateFontW(
                -scale(dpi, size),
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                face.as_ptr(),
            )
        };
        Self {
            inner: Chrome::new_for_test(dpi),
            dpi,
            title: font(14, 600),
            body: font(13, 400),
            heading: font(25, 700),
        }
    }

    /// Caption-button bounds, mirroring `Chrome::title_button_rect`.
    pub(crate) fn window_button_rect(&self, area: RECT, button: Button) -> RECT {
        self.inner.title_button_rect(area, button)
    }

    /// "串流控制" pill bounds, mirroring `Chrome::title_controls_rect`.
    pub(crate) fn title_controls_rect(&self, area: RECT) -> RECT {
        self.inner.title_controls_rect(area)
    }
}

unsafe fn hairline(dc: HDC, from: (i32, i32), to: (i32, i32), color: u32) {
    let pen = CreatePen(PS_SOLID, 1, color);
    let old = SelectObject(dc, pen);
    MoveToEx(dc, from.0, from.1, std::ptr::null_mut());
    LineTo(dc, to.0, to.1);
    SelectObject(dc, old);
    DeleteObject(pen);
}

/// Rounded on the top corners only and square at the bottom, so the active tab
/// merges into the video viewport — the "connected leaf" silhouette.
unsafe fn leaf_top_rounded(dc: HDC, bounds: RECT, radius: i32, body: u32, rim: u32, bar: i32) {
    let w = bounds.right - bounds.left;
    let h = bounds.bottom - bounds.top;
    if w <= 0 || h <= 0 {
        return;
    }
    let r = radius.max(0).min(w / 2).min(h);
    if r == 0 {
        fill(dc, bounds, body);
    } else {
        fill(
            dc,
            RECT {
                top: bounds.top + r,
                ..bounds
            },
            body,
        );
        fill(
            dc,
            RECT {
                left: bounds.left + r,
                right: bounds.right - r,
                ..bounds
            },
            body,
        );
        rounded(
            dc,
            RECT {
                right: bounds.left + r * 2,
                bottom: bounds.top + r * 2,
                ..bounds
            },
            r,
            body,
            None,
        );
        rounded(
            dc,
            RECT {
                left: bounds.right - r * 2,
                bottom: bounds.top + r * 2,
                ..bounds
            },
            r,
            body,
            None,
        );
        // Rim only across the flat span, so it never floats over the corner arcs.
        hairline(
            dc,
            (bounds.left + r, bounds.top),
            (bounds.right - r, bounds.top),
            rim,
        );
    }
    if bar > 0 {
        fill(
            dc,
            RECT {
                left: bounds.left + r / 2,
                right: bounds.right - r / 2,
                top: (bounds.bottom - bar).max(bounds.top),
                bottom: bounds.bottom,
            },
            ACCENT,
        );
    }
}

impl PlayerShell for MistShell {
    fn viewport(&self, area: RECT, fullscreen: bool) -> RECT {
        self.inner.viewport(area, fullscreen)
    }

    fn button(
        &self,
        area: RECT,
        point: (i32, i32),
        fullscreen: bool,
        loading: bool,
        show_toolbar: bool,
        show_guide: bool,
    ) -> Button {
        self.inner
            .button(area, point, fullscreen, loading, show_toolbar, show_guide)
    }

    fn hit(
        &self,
        area: RECT,
        x: i32,
        y: i32,
        fullscreen: bool,
        borderless: bool,
        maximized: bool,
        playing: bool,
    ) -> i32 {
        self.inner
            .hit_for_mode(area, x, y, fullscreen, borderless, maximized, playing)
    }

    fn menu_anchor(&self, area: RECT, fullscreen: bool) -> (i32, i32) {
        self.inner.menu_anchor(area, fullscreen)
    }

    fn fullscreen_hover(&self, area: RECT, point: (i32, i32), shown: bool) -> bool {
        self.inner.fullscreen_hover(area, point, shown)
    }

    fn fullscreen_panel(&self, area: RECT) -> RECT {
        self.inner.fullscreen_panel(area)
    }

    fn performance_panel(
        &self,
        area: RECT,
        simple: bool,
        toolbar: Option<RECT>,
    ) -> Option<RECT> {
        self.inner.performance_panel(area, simple, toolbar)
    }

    fn microphone_panel(&self, area: RECT) -> RECT {
        self.inner.microphone_panel(area)
    }

    fn drop_hover_panel(&self, viewport: RECT) -> Option<RECT> {
        self.inner.drop_hover_panel(viewport)
    }

    fn guide_panel(
        &self,
        viewport: RECT,
        fullscreen: bool,
        toolbar: Option<RECT>,
    ) -> Option<RECT> {
        self.inner.guide_panel(viewport, fullscreen, toolbar)
    }

    fn toast_panel(&self, viewport: RECT) -> Option<RECT> {
        self.inner.toast_panel(viewport)
    }

    fn title_tabs(
        &self,
        area: RECT,
        playing: bool,
        screens: &[DisplayItem],
        pending: Option<(Option<usize>, i32)>,
    ) -> TitleTabsLayout {
        self.inner.title_tabs_layout(area, playing, screens, pending)
    }

    fn scale_px(&self, value: i32) -> i32 {
        self.s(value)
    }

    fn title_font(&self) -> HFONT {
        self.title
    }

    fn body_font(&self) -> HFONT {
        self.body
    }

    unsafe fn paint_title(
        &self,
        dc: HDC,
        area: RECT,
        hovered: Button,
        pressed: Button,
        maximized: bool,
        playing: bool,
    ) {
        let s = |n| self.s(n);
        let screens = crate::stream_bar::capture_display_items();
        let pending = crate::stream_bar::pending_capture_target();
        let bottom = area.top + title_height(self.dpi);

        fill(dc, RECT { bottom, ..area }, BAR_BG);
        hairline(dc, (area.left, bottom - 1), (area.right, bottom - 1), HAIRLINE);

        monitor_colored(dc, rect(s(16), s(12), s(20), s(20)), s(6), ACCENT, ON_ACCENT);
        text(
            dc,
            rect(s(45), area.top, s(63), bottom),
            self.title,
            "PiuLink",
            TEXT_PRIMARY,
            DT_LEFT,
        );

        let tabs = self.inner.title_tabs_layout(area, playing, &screens, pending);
        if tabs.show_brand_subtitle {
            if playing {
                dot(dc, s(115), (area.top + bottom) / 2, s(3).max(2), EMERALD);
                text(
                    dc,
                    rect(s(124), area.top, s(68), bottom),
                    self.body,
                    "远程桌面",
                    TEXT_SECONDARY,
                    DT_LEFT,
                );
            } else {
                text(
                    dc,
                    rect(s(113), area.top, s(68), bottom),
                    self.body,
                    "远程桌面",
                    TEXT_SECONDARY,
                    DT_LEFT,
                );
            }
        }

        if playing && !tabs.slots.is_empty() {
            self.paint_tabs(dc, &tabs, hovered, pressed);
        }

        if playing {
            let region = self.inner.title_controls_rect(area);
            let active = hovered == Button::Controls;
            rounded(
                dc,
                region,
                s(8),
                if active { CARD_HOVER } else { CARD_BG },
                Some(if active { ACCENT } else { BAR_EDGE }),
            );
            text(
                dc,
                region,
                self.body,
                "串流控制",
                if active { TEXT_PRIMARY } else { TEXT_SECONDARY },
                DT_CENTER,
            );
        }

        for button in [Button::Minimize, Button::Maximize, Button::Close] {
            let region = self.inner.title_button_rect(area, button);
            let active = hovered == button;
            let pressed_here = pressed == button;
            if active {
                let (bg, rim) = if button == Button::Close {
                    if pressed_here {
                        (DANGER_PRESSED, DANGER_RIM)
                    } else {
                        (DANGER_BG, DANGER_RIM)
                    }
                } else if pressed_here {
                    (CARD_HOVER, ACCENT)
                } else {
                    (CARD_BG, BAR_EDGE)
                };
                rounded(dc, region, s(8), bg, Some(rim));
            }
            let icon = if button == Button::Close && active {
                DANGER_TEXT
            } else {
                TEXT_PRIMARY
            };
            let x = (region.left + region.right) / 2;
            let y = (region.top + region.bottom) / 2;
            let e = s(5);
            match button {
                Button::Minimize => hairline(dc, (x - e, y + e - 1), (x + e + 1, y + e - 1), icon),
                Button::Maximize => {
                    if maximized {
                        let o = s(2);
                        rounded(
                            dc,
                            rect(x - e + o, y - e - o, e * 2, e * 2),
                            1,
                            BAR_BG,
                            Some(icon),
                        );
                    }
                    rounded(dc, rect(x - e, y - e, e * 2, e * 2), 1, BAR_BG, Some(icon));
                }
                Button::Close => {
                    hairline(dc, (x - e, y - e), (x + e + 1, y + e + 1), icon);
                    hairline(dc, (x + e, y - e), (x - e - 1, y + e + 1), icon);
                }
                _ => {}
            }
        }
    }

    unsafe fn paint_floating_controls(
        &self,
        dc: HDC,
        area: RECT,
        hovered: Button,
        borderless_window: bool,
    ) {
        let _ = borderless_window;
        let s = |n| self.s(n);
        let screens = crate::stream_bar::capture_display_items();
        let pending = crate::stream_bar::pending_capture_target();
        let layout = self.inner.fullscreen_layout(area, &screens, pending);

        let pill = (layout.panel.bottom - layout.panel.top).max(2);
        rounded(dc, layout.panel, pill, BAR_BG, Some(BAR_EDGE));

        if let Some(track) = layout.tab_track {
            rounded(
                dc,
                track,
                (track.bottom - track.top).max(2),
                SURFACE_DEEP,
                Some(HAIRLINE),
            );
            for slot in &layout.tab_slots {
                let active = slot.active;
                let is_pending = slot.pending;
                let is_hover = hovered == slot.button;
                let bg = if active {
                    ACCENT
                } else if is_pending {
                    CARD_HOVER
                } else if is_hover {
                    CARD_BG
                } else {
                    SURFACE_DEEP
                };
                let fg = if active {
                    ON_ACCENT
                } else if is_pending || is_hover {
                    TEXT_PRIMARY
                } else {
                    TEXT_SECONDARY
                };
                let inset = RECT {
                    top: slot.bounds.top + s(3),
                    bottom: slot.bounds.bottom - s(3),
                    ..slot.bounds
                };
                rounded(
                    dc,
                    inset,
                    (inset.bottom - inset.top).max(2),
                    bg,
                    if is_pending { Some(ACCENT) } else { None },
                );
                text(dc, inset, self.title, &slot.label, fg, DT_CENTER);
            }
        }

        if let Some(divider) = layout.divider_x {
            let mid = (layout.panel.top + layout.panel.bottom) / 2;
            hairline(dc, (divider, mid - s(9)), (divider, mid + s(9)), HAIRLINE);
        }

        for (region, button, label, danger) in [
            (
                layout.exit_fullscreen,
                Button::ExitFullscreen,
                "退出全屏",
                false,
            ),
            (layout.controls, Button::Controls, "串流控制", false),
            (layout.disconnect, Button::Leave, "断开连接", true),
        ] {
            let active = hovered == button;
            let (bg, rim, fg) = if danger {
                if active {
                    (DANGER_BG, DANGER_RIM, DANGER_TEXT)
                } else {
                    (CARD_BG, HAIRLINE, DANGER_TEXT)
                }
            } else if active {
                (CARD_HOVER, ACCENT, TEXT_PRIMARY)
            } else {
                (CARD_BG, HAIRLINE, TEXT_SECONDARY)
            };
            rounded(dc, region, (region.bottom - region.top).max(2) / 2, bg, Some(rim));
            text(dc, region, self.body, label, fg, DT_CENTER);
        }
    }

    unsafe fn paint_performance(&self, dc: HDC, panel: RECT, lines: &[String; 4]) {
        rounded(dc, panel, self.s(14), CARD_BG, Some(BAR_EDGE));
        for (index, row) in lines.iter().enumerate() {
            if row.is_empty() {
                continue;
            }
            let left = panel.left + self.s(14);
            let line_rect = rect(
                left,
                panel.top + self.s(7 + 20 * index as i32),
                panel.right - left - self.s(12),
                self.s(20),
            );
            let (font, color) = if index == 0 {
                (self.title, EMERALD)
            } else {
                (self.body, TEXT_SECONDARY)
            };
            text(dc, line_rect, font, row, color, DT_LEFT);
        }
    }

    unsafe fn paint_microphone(&self, dc: HDC, panel: RECT, label: &str) {
        let pill = (panel.bottom - panel.top).max(2);
        rounded(dc, panel, pill, EMERALD_PILL, Some(EMERALD));
        text(dc, panel, self.body, label, EMERALD, DT_CENTER);
    }

    unsafe fn paint_drop_hover(&self, dc: HDC, panel: RECT, file_count: usize) {
        let pill = (panel.bottom - panel.top).max(2);
        rounded(dc, panel, pill, CARD_BG, Some(ACCENT));
        let label = Chrome::format_drop_hover_label(file_count);
        text(dc, panel, self.title, &label, TEXT_PRIMARY, DT_CENTER);
    }

    unsafe fn paint_guide(&self, dc: HDC, panel: RECT, fullscreen: bool, hovered: Button) {
        let pill = (panel.bottom - panel.top).max(2);
        rounded(dc, panel, pill, CARD_BG, Some(BAR_EDGE));
        let dismiss = self.inner.guide_dismiss_button(panel);
        let text_area = RECT {
            left: panel.left + self.s(14),
            top: panel.top,
            right: dismiss.left - self.s(8),
            bottom: panel.bottom,
        };
        let hint = if fullscreen {
            "全屏模式 · 移至顶部居中呼出控制栏 · F11 退出全屏 · Ctrl+Alt+Esc 断开"
        } else {
            "全屏后移至顶部居中可呼出退出按钮，或按 F11 快速退出全屏"
        };
        text(dc, text_area, self.body, hint, TEXT_PRIMARY, DT_LEFT);
        let active = hovered == Button::DismissGuide;
        rounded(
            dc,
            dismiss,
            self.s(6),
            if active { CARD_HOVER } else { SURFACE_DEEP },
            Some(if active { ACCENT } else { HAIRLINE }),
        );
        text(dc, dismiss, self.body, "知道了", TEXT_SECONDARY, DT_CENTER);
    }

    unsafe fn paint_toast(&self, dc: HDC, panel: RECT, message: &str) {
        let pill = (panel.bottom - panel.top).max(2);
        rounded(dc, panel, pill, SURFACE_DEEP, Some(ACCENT));
        text(dc, panel, self.body, message, TEXT_PRIMARY, DT_CENTER);
    }

    unsafe fn paint_wait(
        &self,
        dc: HDC,
        viewport: RECT,
        phase: loading::Phase,
        failure: Option<&str>,
        tick: u8,
        hovered: Button,
    ) {
        loading::paint(
            dc,
            viewport,
            self.dpi,
            self.heading,
            self.body,
            self.title,
            loading::Palette::new(true),
            phase,
            failure,
            tick,
            hovered == Button::Leave,
        );
    }
}

impl MistShell {
    unsafe fn paint_tabs(
        &self,
        dc: HDC,
        layout: &TitleTabsLayout,
        hovered: Button,
        pressed: Button,
    ) {
        let s = |n| self.s(n);
        let top_radius = s(8);
        let accent_bar = s(2).max(2);

        for pair in layout.slots.windows(2) {
            let framed = |slot: &ScreenTabSlot| {
                slot.active || slot.pending || hovered == slot.button || pressed == slot.button
            };
            if !framed(&pair[0]) && !framed(&pair[1]) {
                let x = pair[1].bounds.left;
                let mid = (pair[0].bounds.top + pair[0].bounds.bottom) / 2;
                hairline(dc, (x, mid - s(7)), (x, mid + s(7)), HAIRLINE);
            }
        }

        for slot in &layout.slots {
            let bounds = slot.bounds;
            let is_hover = hovered == slot.button;
            let is_press = pressed == slot.button;

            if slot.active {
                leaf_top_rounded(dc, bounds, top_radius, CARD_BG, BAR_EDGE, accent_bar);
            } else if slot.pending {
                let box_rect = RECT {
                    left: bounds.left + s(2),
                    top: bounds.top + s(2),
                    right: bounds.right - s(2),
                    bottom: bounds.bottom - s(3),
                };
                rounded(dc, box_rect, s(7), CARD_HOVER, Some(ACCENT));
            } else if is_hover || is_press {
                let box_rect = RECT {
                    left: bounds.left + s(2),
                    top: bounds.top + s(2),
                    right: bounds.right - s(2),
                    bottom: bounds.bottom - s(4),
                };
                rounded(
                    dc,
                    box_rect,
                    s(7),
                    if is_press { CARD_HOVER } else { CARD_BG },
                    None,
                );
            }

            let fg = if slot.active || slot.pending || is_hover {
                TEXT_PRIMARY
            } else {
                TEXT_SECONDARY
            };
            let font = if slot.active || slot.pending || slot.button == Button::MoreDisplays {
                self.title
            } else {
                self.body
            };

            if slot.show_icon {
                let pad_x = s(10);
                let icon_w = s(13).max(8);
                let icon_h = s(11).max(7);
                let mid = (bounds.top + bounds.bottom - s(1)) / 2;
                let icon = rect(bounds.left + pad_x, mid - icon_h / 2, icon_w, icon_h);
                let glyph = if slot.active || slot.pending {
                    ACCENT
                } else {
                    TEXT_SECONDARY
                };
                monitor_colored(dc, icon, s(3), if slot.active { CARD_BG } else { BAR_BG }, glyph);
                let text_rect = RECT {
                    left: icon.right + s(6),
                    top: bounds.top,
                    right: (bounds.right - s(8)).max(icon.right + s(6)),
                    bottom: bounds.bottom - s(1),
                };
                text(dc, text_rect, font, &slot.label, fg, DT_LEFT);
            } else {
                let text_rect = RECT {
                    top: bounds.top,
                    bottom: bounds.bottom - s(1),
                    ..bounds
                };
                text(dc, text_rect, font, &slot.label, fg, DT_CENTER);
            }
        }
    }
}
