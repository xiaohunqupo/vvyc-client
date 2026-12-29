//! Frozen contract between the playback core and the window chrome.
//!
//! Everything the player window needs from its "skin" — geometry, hit testing and
//! painting — is expressed here. `chrome::Chrome` is the classic implementation;
//! alternate shells implement the same trait without touching playback, decode,
//! input or IPC.

use crate::{
    chrome::{Button, TitleTabsLayout},
    loading,
    stream_bar::DisplayItem,
};
use std::rc::Rc;
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::{HDC, HFONT},
};

/// Which skin the player window should use.
///
/// Selected from `--player-ui=<name>` on the command line, then
/// `PIULINK_PLAYER_UI`, then the persisted preference. Unknown values fall back
/// to [`ShellKind::Classic`] so a bad flag can never leave the window skinless.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ShellKind {
    /// The shipped chrome: matte dark title bar, connected leaf tabs.
    #[default]
    Classic,
    /// Plan B · Mist-Teal cockpit shell.
    Mist,
}

impl ShellKind {
    pub(crate) const ENV: &'static str = "PIULINK_PLAYER_UI";

    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "classic" => Some(Self::Classic),
            "mist" | "mist-teal" | "cockpit" => Some(Self::Mist),
            _ => None,
        }
    }

    /// Resolves the skin from the process arguments and environment.
    ///
    /// `--classic-player-ui` is kept as an alias for `--player-ui=classic` so the
    /// shipped shell can always be forced back on for a user hitting a rendering
    /// problem with the new one.
    pub(crate) fn resolve() -> Self {
        let mut args = std::env::args_os().filter_map(|arg| arg.to_str().map(str::to_owned));
        if args.any(|arg| arg == "--classic-player-ui") {
            return Self::Classic;
        }
        let from_args = std::env::args_os()
            .filter_map(|arg| arg.to_str().map(str::to_owned))
            .find_map(|arg| {
                let flag = arg.strip_prefix("--player-ui=").or_else(|| {
                    arg.strip_prefix("--player-ui").and_then(|rest| rest.strip_prefix(' '))
                })?;
                Self::parse(flag)
            });
        from_args
            .or_else(|| std::env::var(Self::ENV).ok().and_then(|v| Self::parse(&v)))
            .unwrap_or_default()
    }

    #[allow(dead_code)]
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Mist => "mist",
        }
    }
}

/// The full surface a player window skin must provide.
///
/// Implementations own no playback state: they are handed a client area and the
/// current interaction state, and return geometry or paint into a device context.
/// All coordinates are client-area pixels; DPI scaling is the shell's business.
#[allow(clippy::too_many_arguments)]
pub(crate) trait PlayerShell {
    /// Client-space rectangle available to the video surface.
    fn viewport(&self, area: RECT, fullscreen: bool) -> RECT;

    /// Logical hit-test button under `point`, used for hover and press feedback.
    fn button(
        &self,
        area: RECT,
        point: (i32, i32),
        fullscreen: bool,
        loading: bool,
        show_toolbar: bool,
        show_guide: bool,
    ) -> Button;

    /// Hit-test that also avoids the performance HUD when a skin supports it.
    #[allow(clippy::too_many_arguments)]
    fn button_with_hud(
        &self,
        area: RECT,
        point: (i32, i32),
        fullscreen: bool,
        loading: bool,
        show_toolbar: bool,
        show_guide: bool,
        _hud: Option<RECT>,
    ) -> Button {
        self.button(
            area,
            point,
            fullscreen,
            loading,
            show_toolbar,
            show_guide,
        )
    }

    /// `WM_NCHITTEST` result for `(x, y)`.
    fn hit(
        &self,
        area: RECT,
        x: i32,
        y: i32,
        fullscreen: bool,
        borderless: bool,
        maximized: bool,
        playing: bool,
    ) -> i32;

    /// Anchor for the stream control panel, in client coordinates.
    fn menu_anchor(&self, area: RECT, fullscreen: bool) -> (i32, i32);

    /// Whether the pointer is inside the top-center hot zone that reveals the
    /// floating control pod while `shown` is false.
    fn fullscreen_hover(&self, area: RECT, point: (i32, i32), shown: bool) -> bool;

    /// Rectangle of the floating control pod.
    fn fullscreen_panel(&self, area: RECT) -> RECT;

    /// Small handle shown at the top of a frameless window when the toolbar is hidden.
    fn fullscreen_restore_handle(&self, area: RECT) -> RECT {
        let width = self.scale_px(56).min((area.right - area.left - self.scale_px(16)).max(self.scale_px(28)));
        let height = self.scale_px(6).max(4);
        RECT {
            left: (area.left + area.right - width) / 2,
            top: area.top + self.scale_px(2),
            right: (area.left + area.right - width) / 2 + width,
            bottom: area.top + self.scale_px(2) + height,
        }
    }

    unsafe fn paint_fullscreen_restore_handle(&self, _dc: HDC, _area: RECT, _hovered: bool) {}

    fn performance_panel(&self, area: RECT, simple: bool, toolbar: Option<RECT>)
        -> Option<RECT>;
    fn microphone_panel(&self, area: RECT) -> RECT;
    fn drop_hover_panel(&self, viewport: RECT) -> Option<RECT>;
    fn guide_panel(&self, viewport: RECT, fullscreen: bool, toolbar: Option<RECT>)
        -> Option<RECT>;
    fn guide_panel_avoiding_hud(
        &self,
        viewport: RECT,
        fullscreen: bool,
        toolbar: Option<RECT>,
        _hud: Option<RECT>,
    ) -> Option<RECT> {
        self.guide_panel(viewport, fullscreen, toolbar)
    }
    fn toast_panel(&self, viewport: RECT) -> Option<RECT>;

    /// Multi-display tab geometry. Part of the contract so a shell's hit
    /// testing and its painted tab bounds can never disagree.
    #[allow(dead_code)]
    fn title_tabs(
        &self,
        area: RECT,
        playing: bool,
        screens: &[DisplayItem],
        pending: Option<(Option<usize>, i32)>,
    ) -> TitleTabsLayout;

    fn scale_px(&self, value: i32) -> i32;
    fn title_font(&self) -> HFONT;
    fn body_font(&self) -> HFONT;

    unsafe fn paint_title(
        &self,
        dc: HDC,
        area: RECT,
        hovered: Button,
        pressed: Button,
        maximized: bool,
        playing: bool,
    );

    unsafe fn paint_floating_controls(
        &self,
        dc: HDC,
        area: RECT,
        hovered: Button,
        borderless_window: bool,
    );

    unsafe fn paint_performance(&self, dc: HDC, panel: RECT, lines: &[String; 4]);
    unsafe fn paint_microphone(&self, dc: HDC, panel: RECT, label: &str);
    unsafe fn paint_drop_hover(&self, dc: HDC, panel: RECT, file_count: usize);
    unsafe fn paint_guide(&self, dc: HDC, panel: RECT, fullscreen: bool, hovered: Button);
    unsafe fn paint_toast(&self, dc: HDC, panel: RECT, message: &str);

    unsafe fn paint_wait(
        &self,
        dc: HDC,
        viewport: RECT,
        phase: loading::Phase,
        failure: Option<&str>,
        tick: u8,
        hovered: Button,
    );
}

impl PlayerShell for crate::chrome::Chrome {
    fn viewport(&self, area: RECT, fullscreen: bool) -> RECT {
        crate::chrome::Chrome::viewport(self, area, fullscreen)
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
        crate::chrome::Chrome::button(
            self,
            area,
            point,
            fullscreen,
            loading,
            show_toolbar,
            show_guide,
        )
    }

    fn button_with_hud(
        &self,
        area: RECT,
        point: (i32, i32),
        fullscreen: bool,
        loading: bool,
        show_toolbar: bool,
        show_guide: bool,
        hud: Option<RECT>,
    ) -> Button {
        crate::chrome::Chrome::button_with_hud(
            self,
            area,
            point,
            fullscreen,
            loading,
            show_toolbar,
            show_guide,
            hud,
        )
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
        self.hit_for_mode(area, x, y, fullscreen, borderless, maximized, playing)
    }

    fn menu_anchor(&self, area: RECT, fullscreen: bool) -> (i32, i32) {
        crate::chrome::Chrome::menu_anchor(self, area, fullscreen)
    }

    fn fullscreen_hover(&self, area: RECT, point: (i32, i32), shown: bool) -> bool {
        crate::chrome::Chrome::fullscreen_hover(self, area, point, shown)
    }

    fn fullscreen_panel(&self, area: RECT) -> RECT {
        crate::chrome::Chrome::fullscreen_panel(self, area)
    }

    fn fullscreen_restore_handle(&self, area: RECT) -> RECT {
        crate::chrome::Chrome::fullscreen_restore_handle(self, area)
    }

    unsafe fn paint_fullscreen_restore_handle(&self, dc: HDC, area: RECT, hovered: bool) {
        crate::chrome::Chrome::paint_fullscreen_restore_handle(self, dc, area, hovered);
    }

    fn performance_panel(
        &self,
        area: RECT,
        simple: bool,
        toolbar: Option<RECT>,
    ) -> Option<RECT> {
        crate::chrome::Chrome::performance_panel(self, area, simple, toolbar)
    }

    fn microphone_panel(&self, area: RECT) -> RECT {
        crate::chrome::Chrome::microphone_panel(self, area)
    }

    fn drop_hover_panel(&self, viewport: RECT) -> Option<RECT> {
        crate::chrome::Chrome::drop_hover_panel(self, viewport)
    }

    fn guide_panel(
        &self,
        viewport: RECT,
        fullscreen: bool,
        toolbar: Option<RECT>,
    ) -> Option<RECT> {
        crate::chrome::Chrome::guide_panel(self, viewport, fullscreen, toolbar)
    }

    fn guide_panel_avoiding_hud(
        &self,
        viewport: RECT,
        fullscreen: bool,
        toolbar: Option<RECT>,
        hud: Option<RECT>,
    ) -> Option<RECT> {
        crate::chrome::Chrome::guide_panel_avoiding_hud(self, viewport, fullscreen, toolbar, hud)
    }

    fn toast_panel(&self, viewport: RECT) -> Option<RECT> {
        crate::chrome::Chrome::toast_panel(self, viewport)
    }

    fn title_tabs(
        &self,
        area: RECT,
        playing: bool,
        screens: &[DisplayItem],
        pending: Option<(Option<usize>, i32)>,
    ) -> TitleTabsLayout {
        self.title_tabs_layout(area, playing, screens, pending)
    }

    fn scale_px(&self, value: i32) -> i32 {
        self.scale_px(value)
    }

    fn title_font(&self) -> HFONT {
        self.title_font()
    }

    fn body_font(&self) -> HFONT {
        self.body_font()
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
        crate::chrome::Chrome::paint_title(self, dc, area, hovered, pressed, maximized, playing);
    }

    unsafe fn paint_floating_controls(
        &self,
        dc: HDC,
        area: RECT,
        hovered: Button,
        borderless_window: bool,
    ) {
        crate::chrome::Chrome::paint_floating_controls(
            self,
            dc,
            area,
            hovered,
            borderless_window,
        );
    }

    unsafe fn paint_performance(&self, dc: HDC, panel: RECT, lines: &[String; 4]) {
        crate::chrome::Chrome::paint_performance(self, dc, panel, lines);
    }

    unsafe fn paint_microphone(&self, dc: HDC, panel: RECT, label: &str) {
        crate::chrome::Chrome::paint_microphone(self, dc, panel, label);
    }

    unsafe fn paint_drop_hover(&self, dc: HDC, panel: RECT, file_count: usize) {
        crate::chrome::Chrome::paint_drop_hover(self, dc, panel, file_count);
    }

    unsafe fn paint_guide(&self, dc: HDC, panel: RECT, fullscreen: bool, hovered: Button) {
        crate::chrome::Chrome::paint_guide(self, dc, panel, fullscreen, hovered);
    }

    unsafe fn paint_toast(&self, dc: HDC, panel: RECT, message: &str) {
        crate::chrome::Chrome::paint_toast(self, dc, panel, message);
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
        crate::chrome::Chrome::paint_wait(self, dc, viewport, phase, failure, tick, hovered);
    }
}

/// Builds the skin selected by [`ShellKind::resolve`].
pub(crate) fn create(window: HWND) -> Rc<dyn PlayerShell> {
    match ShellKind::resolve() {
        ShellKind::Classic => Rc::new(unsafe { crate::chrome::Chrome::new(window) }),
        ShellKind::Mist => Rc::new(unsafe { crate::shell_mist::MistShell::new(window) }),
    }
}

/// Applies the non-client frame attributes a skin expects from DWM.
pub(crate) unsafe fn apply_frame(window: HWND) {
    crate::chrome::Chrome::apply(window);
}

/// The matte painted behind letterboxed video.
pub(crate) unsafe fn paint_video_matte(dc: HDC, viewport: RECT) {
    crate::chrome::Chrome::paint_video_matte(dc, viewport);
}

#[cfg(test)]
mod tests {
    use super::{PlayerShell, ShellKind};
    use crate::chrome::{rect, scale, title_height, Button, Chrome};
    use windows_sys::Win32::Foundation::RECT;

    /// `RECT` carries no `PartialEq`/`Debug`, so compare its corners.
    fn key(r: RECT) -> (i32, i32, i32, i32) {
        (r.left, r.top, r.right, r.bottom)
    }

    fn opt_key(r: Option<RECT>) -> Option<(i32, i32, i32, i32)> {
        r.map(key)
    }

    /// The Mist shell delegates geometry to `Chrome`; this test fails the moment
    /// that delegation is broken, which is what keeps the new skin from drifting
    /// away from the interaction model every input path and test depends on.
    #[test]
    fn mist_shell_reuses_the_classic_interaction_geometry() {
        for dpi in [96, 144, 192] {
            let classic = Chrome::new_for_test(dpi);
            let mist = crate::shell_mist::MistShell::for_test(dpi);
            let area: RECT = rect(0, 0, scale(dpi, 1180), scale(dpi, 760));

            assert_eq!(
                key(mist.viewport(area, false)),
                key(classic.viewport(area, false))
            );
            assert_eq!(
                key(mist.viewport(area, true)),
                key(classic.viewport(area, true))
            );
            assert_eq!(
                mist.viewport(area, false).top,
                title_height(dpi),
                "windowed viewport must start below the title bar at every DPI"
            );

            for point in [(4, 4), (300, 20), (1170, 20), (600, 400)] {
                assert_eq!(
                    mist.button(area, point, false, false, false, false),
                    classic.button(area, point, false, false, false, false),
                    "hover button must match at {point:?} / {dpi} dpi"
                );
            }

            for (x, y) in [(2, 2), (1178, 2), (2, 758), (600, 30), (600, 400)] {
                assert_eq!(
                    mist.hit(area, x, y, false, false, false, true),
                    classic.hit_for_mode(area, x, y, false, false, false, true),
                    "NCHITTEST must match at ({x}, {y}) / {dpi} dpi"
                );
            }

            assert_eq!(
                mist.menu_anchor(area, false),
                classic.menu_anchor(area, false)
            );
            assert_eq!(
                opt_key(mist.performance_panel(area, true, None)),
                opt_key(classic.performance_panel(area, true, None))
            );
            assert_eq!(
                opt_key(mist.toast_panel(area)),
                opt_key(classic.toast_panel(area)),
                "toast geometry drives both painting and click-through"
            );
        }
    }

    /// Every shell must agree on where the caption buttons live, otherwise the
    /// new skin would paint buttons that the hit tester cannot reach.
    #[test]
    fn both_shells_place_caption_buttons_in_the_same_rects() {
        for dpi in [96, 144] {
            let classic = Chrome::new_for_test(dpi);
            let mist = crate::shell_mist::MistShell::for_test(dpi);
            let area: RECT = rect(0, 0, scale(dpi, 900), scale(dpi, 620));
            for button in [Button::Minimize, Button::Maximize, Button::Close] {
                assert_eq!(
                    key(mist.window_button_rect(area, button)),
                    key(classic.title_button_rect(area, button))
                );
            }
            assert_eq!(
                key(mist.title_controls_rect(area)),
                key(classic.title_controls_rect(area))
            );
        }
    }

    #[test]
    fn shell_kind_parses_only_known_names() {
        assert_eq!(ShellKind::parse("classic"), Some(ShellKind::Classic));
        assert_eq!(ShellKind::parse(" MIST "), Some(ShellKind::Mist));
        assert_eq!(ShellKind::parse("mist-teal"), Some(ShellKind::Mist));
        assert_eq!(ShellKind::parse("cockpit"), Some(ShellKind::Mist));
        assert_eq!(ShellKind::parse("nonsense"), None);
        assert_eq!(ShellKind::parse(""), None);
    }

    /// Renders both shells into a 32bpp DIB and asserts the Mist skin actually
    /// uses the Mist-Teal palette instead of falling through to classic colors.
    /// Also writes PNGs when `VVYC_SHELL_SNAPSHOT_DIR` is set, so the result can
    /// be eyeballed rather than only asserted.
    #[test]
    fn mist_shell_paints_plan_b_palette_in_title_and_fullscreen_pod() {
        use super::super::stream_bar::{set_display_items_for_test, DISPLAY_TEST_LOCK};
        use crate::chrome::{fill, Button, Chrome};
        use windows_sys::Win32::Graphics::Gdi::{
            CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GdiFlush, SelectObject,
            BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
        };

        let _guard = DISPLAY_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_display_items_for_test(vec![
            crate::stream_bar::DisplayItem {
                token: 1000,
                desktop: false,
                current: true,
                title: "1. DELL U2723QE".to_owned(),
            },
            crate::stream_bar::DisplayItem {
                token: 1001,
                desktop: false,
                current: false,
                title: "2. LG 27GP950".to_owned(),
            },
        ]);

        let w = 960i32;
        let h = 300i32;
        unsafe {
            let mem_dc = CreateCompatibleDC(std::ptr::null_mut());
            assert!(!mem_dc.is_null());
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let dib = CreateDIBSection(
                mem_dc,
                &info,
                DIB_RGB_COLORS,
                &mut bits,
                std::ptr::null_mut(),
                0,
            );
            assert!(!dib.is_null() && !bits.is_null());
            let old = SelectObject(mem_dc, dib);

            // COLORREF packs 0x00BBGGRR; DIB pixels read back as 0x00RRGGBB.
            let to_dib = |c: u32| {
                let r = c & 0xff;
                let g = (c >> 8) & 0xff;
                let b = (c >> 16) & 0xff;
                (r << 16) | (g << 8) | b
            };

            let area: RECT = rect(0, 0, w, h);
            let mist = crate::shell_mist::MistShell::for_test(96);
            let classic = Chrome::new_for_test(96);

            fill(mem_dc, area, 0x0010_1010);
            mist.paint_title(mem_dc, area, Button::DisplayTab(1001), Button::None, false, true);
            // GDI batches FillRect into the DIB; flush before reading pixels.
            GdiFlush();
            let title_pixels = std::slice::from_raw_parts(bits.cast::<u32>(), (w * h) as usize);
            let title_bg = to_dib(crate::shell_mist::TEST_BAR_BG);
            let accent = to_dib(crate::shell_mist::TEST_ACCENT);
            let bg_hits = title_pixels
                .iter()
                .filter(|&&p| (p & 0x00ff_ffff) == title_bg)
                .count();
            let first_row: Vec<u32> = title_pixels[..8]
                .iter()
                .map(|p| p & 0x00ff_ffff)
                .collect();
            assert!(
                bg_hits > 500,
                "Mist title bar must fill with #16222B (want {title_bg:#08x}, got {bg_hits} hits, row0={first_row:?})"
            );
            assert!(
                title_pixels.iter().any(|&p| (p & 0x00ff_ffff) == accent),
                "active leaf tab must carry the Glacier accent bar"
            );
            if let Ok(dir) = std::env::var("VVYC_SHELL_SNAPSHOT_DIR") {
                write_png(&dir, "mist-title", bits, w, h);
            }

            fill(mem_dc, area, 0x0010_1010);
            mist.paint_floating_controls(mem_dc, area, Button::DisplayTab(1001), false);
            GdiFlush();
            let pod_pixels = std::slice::from_raw_parts(bits.cast::<u32>(), (w * h) as usize);
            assert!(
                pod_pixels.iter().any(|&p| (p & 0x00ff_ffff) == accent),
                "active display capsule must be Glacier-filled"
            );
            if let Ok(dir) = std::env::var("VVYC_SHELL_SNAPSHOT_DIR") {
                write_png(&dir, "mist-pod", bits, w, h);
            }

            // The classic skin must NOT paint the Mist bar color, otherwise the
            // two shells would be visually indistinguishable.
            fill(mem_dc, area, 0x0010_1010);
            classic.paint_title_with_displays(
                mem_dc,
                area,
                Button::DisplayTab(1001),
                Button::None,
                false,
                true,
                &crate::stream_bar::capture_display_items(),
                None,
            );
            GdiFlush();
            let classic_pixels = std::slice::from_raw_parts(bits.cast::<u32>(), (w * h) as usize);
            assert!(
                !classic_pixels
                    .iter()
                    .any(|&p| (p & 0x00ff_ffff) == title_bg),
                "classic chrome must not use the Mist-Teal bar color"
            );

            SelectObject(mem_dc, old);
            DeleteObject(dib);
            DeleteDC(mem_dc);
        }
    }

    /// Minimal 32bpp top-down BGRA -> PNG writer (no image crate in this crate).
    fn write_png(dir: &str, name: &str, bits: *mut core::ffi::c_void, w: i32, h: i32) {
        use std::io::Write;
        let pixels = unsafe { std::slice::from_raw_parts(bits.cast::<u32>(), (w * h) as usize) };
        let mut raw = Vec::with_capacity(((w * 3 + 1) * h) as usize);
        for row in pixels.chunks(w as usize) {
            raw.push(0); // filter: none
            for px in row {
                // DIB memory is B,G,R,X little-endian, so the u32 reads as
                // 0x00RRGGBB; PNG wants R,G,B in that order.
                raw.extend_from_slice(&[
                    ((*px >> 16) & 0xff) as u8,
                    ((*px >> 8) & 0xff) as u8,
                    (*px & 0xff) as u8,
                ]);
            }
        }
        let z = flate_stored(&raw);
        let mut png = Vec::new();
        png.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(&(w as u32).to_be_bytes());
        ihdr.extend_from_slice(&(h as u32).to_be_bytes());
        ihdr.extend_from_slice(&[8, 2, 0, 0, 0]); // 8-bit RGB
        push_chunk(&mut png, b"IHDR", &ihdr);
        push_chunk(&mut png, b"IDAT", &z);
        push_chunk(&mut png, b"IEND", &[]);
        if std::fs::create_dir_all(dir).is_ok() {
            if let Ok(mut file) = std::fs::File::create(format!("{dir}/{name}.png")) {
                let _ = file.write_all(&png);
            }
        }
    }

    fn push_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let mut crc = crc32(&out[out.len() - 4 - data.len()..]);
        crc ^= 0xffff_ffff;
        out.extend_from_slice(&crc.to_be_bytes());
    }

    fn crc32(bytes: &[u8]) -> u32 {
        let mut crc = 0xffff_ffffu32;
        for &b in bytes {
            crc ^= u32::from(b);
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0xedb8_8320
                } else {
                    crc >> 1
                };
            }
        }
        crc
    }

    /// zlib stream with stored (uncompressed) deflate blocks.
    fn flate_stored(data: &[u8]) -> Vec<u8> {
        let mut out = vec![0x78, 0x01];
        let mut chunks = data.chunks(65_535).peekable();
        while let Some(chunk) = chunks.next() {
            out.push(u8::from(chunks.peek().is_none()));
            out.extend_from_slice(&(chunk.len() as u16).to_le_bytes());
            out.extend_from_slice(&(!(chunk.len() as u16)).to_le_bytes());
            out.extend_from_slice(chunk);
        }
        let mut a = 1u32;
        let mut b = 0u32;
        for &byte in data {
            a = (a + u32::from(byte)) % 65_521;
            b = (b + a) % 65_521;
        }
        out.extend_from_slice(&((b << 16) | a).to_be_bytes());
        out
    }
}
