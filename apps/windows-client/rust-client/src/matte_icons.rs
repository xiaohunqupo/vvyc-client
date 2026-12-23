use dioxus::prelude::*;
pub use piulink_matte_ui::icons::IconKind;

/// VV远程 mark used by the product window, tray, and VV远程 mode.
#[component]
pub fn VvRemoteMark(
    #[props(default = 18)] size: u32,
    #[props(default = "".to_string())] class: String,
) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{size}",
            height: "{size}",
            view_box: "0 0 32 32",
            role: "img",
            "aria-label": "VV远程",
            class: "{class}",
            rect { x: "1", y: "1", width: "30", height: "30", rx: "8", fill: "#124ec4" }
            path {
                d: "M7.2 9.2 11.4 22.4 16 12.6 20.6 22.4 24.8 9.2",
                fill: "none",
                stroke: "#ffffff",
                stroke_width: "2.6",
                stroke_linecap: "round",
                stroke_linejoin: "round",
            }
        }
    }
}

/// Official PiuLink portal mark from `assets/brand/piulink-mark.svg`,
/// backed by the shared `piulink-matte-ui` crate.
#[component]
pub fn PiuLinkMark(
    #[props(default = 18)] size: u32,
    #[props(default = "".to_string())] class: String,
) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{size}",
            height: "{size}",
            view_box: piulink_matte_ui::icons::PIULINK_MARK_VIEWBOX,
            role: "img",
            "aria-label": "PiuLink",
            class: "{class}",
            dangerous_inner_html: piulink_matte_ui::icons::PIULINK_MARK_INNER_SVG,
        }
    }
}

#[component]
pub fn Icon(
    kind: IconKind,
    #[props(default = 18)] size: u32,
    #[props(default = "".to_string())] class: String,
    #[props(default = false)] filled: bool,
) -> Element {
    let inner = piulink_matte_ui::icons::icon_inner_svg(kind, filled);
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "{size}",
            height: "{size}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.7",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            class: "{class}",
            dangerous_inner_html: "{inner}",
        }
    }
}
