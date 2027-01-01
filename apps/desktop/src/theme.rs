use gpui_kit::{
    component::{Theme, ThemeMode},
    px, rgb, App, Window,
};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Palette {
    pub(crate) bg: u32,
    pub(crate) sidebar: u32,
    pub(crate) surface: u32,
    pub(crate) raised: u32,
    pub(crate) panel_bar: u32,
    pub(crate) hover: u32,
    pub(crate) nav_active_bg: u32,
    pub(crate) ink: u32,
    pub(crate) nav_muted: u32,
    pub(crate) muted: u32,
    pub(crate) green: u32,
    pub(crate) green_soft: u32,
    pub(crate) line: u32,
    pub(crate) line_subtle: u32,
    pub(crate) danger: u32,
    pub(crate) danger_bg: u32,
    pub(crate) danger_border: u32,
    pub(crate) danger_text: u32,
    pub(crate) warn: u32,
    pub(crate) warn_bg: u32,
    pub(crate) warn_border: u32,
    pub(crate) warn_text: u32,
    pub(crate) json_key: u32,
    pub(crate) json_num: u32,
    pub(crate) diff_add_bg: u32,
    pub(crate) diff_add_fg: u32,
    pub(crate) diff_del_bg: u32,
    pub(crate) diff_del_fg: u32,
    pub(crate) diff_hdr_bg: u32,
    pub(crate) diff_hdr_fg: u32,
    pub(crate) code_bg: u32,
}

impl Palette {
    pub(crate) const fn light() -> Self {
        Self {
            bg: 0xf9faf7,
            sidebar: 0xf0f4ef,
            surface: 0xffffff,
            raised: 0xf4f7f2,
            panel_bar: 0xf4f7f2,
            hover: 0xe4ede3,
            nav_active_bg: 0xddebe1,
            ink: 0x23342e,
            nav_muted: 0x5c6b63,
            muted: 0x7b8983,
            green: 0x28745a,
            green_soft: 0xe6efe4,
            line: 0xe2e9e3,
            line_subtle: 0xf0f4f0,
            danger: 0xb74e42,
            danger_bg: 0xfdf2f0,
            danger_border: 0xf1c7c1,
            danger_text: 0x8d372e,
            warn: 0x9c6b17,
            warn_bg: 0xfdf7e7,
            warn_border: 0xead7a7,
            warn_text: 0x7c5512,
            json_key: 0x8c2d8f,
            json_num: 0xc94a38,
            diff_add_bg: 0xe8f6ec,
            diff_add_fg: 0x1b6442,
            diff_del_bg: 0xfdecec,
            diff_del_fg: 0xa6362b,
            diff_hdr_bg: 0xedf2ee,
            diff_hdr_fg: 0x586960,
            code_bg: 0xf1f5f0,
        }
    }

    pub(crate) const fn dark() -> Self {
        Self {
            bg: 0x141816,
            sidebar: 0x1a201d,
            surface: 0x1f2622,
            raised: 0x252d28,
            panel_bar: 0x222a25,
            hover: 0x2a342e,
            nav_active_bg: 0x243b30,
            ink: 0xe6ece8,
            nav_muted: 0xa8b5ae,
            muted: 0x8d9b94,
            green: 0x4fb38a,
            green_soft: 0x1f362c,
            line: 0x313c36,
            line_subtle: 0x28322c,
            danger: 0xe5796d,
            danger_bg: 0x35201e,
            danger_border: 0x5c3430,
            danger_text: 0xf2a59c,
            warn: 0xe0b25c,
            warn_bg: 0x342c1c,
            warn_border: 0x5c4c2d,
            warn_text: 0xf0cc82,
            json_key: 0xd68fd9,
            json_num: 0xf08a7a,
            diff_add_bg: 0x1b3326,
            diff_add_fg: 0x7bdba8,
            diff_del_bg: 0x3a2020,
            diff_del_fg: 0xf28d82,
            diff_hdr_bg: 0x242d28,
            diff_hdr_fg: 0x9ab0a4,
            code_bg: 0x19201c,
        }
    }
}

pub(crate) fn apply_gpui_theme(dark: bool, window: Option<&mut Window>, cx: &mut App) {
    let p = if dark {
        Palette::dark()
    } else {
        Palette::light()
    };
    Theme::change(
        if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        window,
        cx,
    );
    Theme::update(cx, |t| {
        t.font_family = "Microsoft YaHei UI".into();
        t.font_size = px(14.);
        t.radius = px(8.);
        t.primary = rgb(p.green).into();
        t.button_primary = rgb(p.green).into();
        t.button_primary_foreground = rgb(if dark { 0x0f1a15 } else { 0xffffff }).into();
        t.border = rgb(p.line).into();
    });
}
