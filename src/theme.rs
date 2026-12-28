//! Dither Void design system: black void, white halftone, 8px geometry, Futurist type.

use rune::tok::{Family, TextStyle};
use rune::{Color, Spring};

pub const MOTION: Spring = Spring::from_response(0.32, 0.9);
pub const MOTION_FAST: Spring = Spring::from_response(0.22, 0.92);

pub const S1: f32 = 4.0;
pub const S2: f32 = 8.0;
pub const S3: f32 = 12.0;
pub const S4: f32 = 16.0;
pub const S5: f32 = 20.0;
pub const S6: f32 = 24.0;

pub const R_SM: f32 = 8.0;
pub const R_MD: f32 = 8.0;
pub const R_LG: f32 = 8.0;
pub const R_XL: f32 = 8.0;
pub const R_PILL: f32 = 8.0;

pub const HIT: f32 = 44.0;
pub const CONTROL: f32 = 48.0;
pub const TAB_BAR: f32 = 60.0;
pub const TOP_BAR: f32 = 48.0;
pub const PAGE_PAD: f32 = 16.0;

pub const BORDER: f32 = 1.5;
pub const SHADOW_Y: f32 = 4.0;
pub const SHADOW_BLUR: f32 = 16.0;

const SYSTEM_SANS: &str = "\"Helvetica Neue\", \"SF Pro Text\", \"Segoe UI\", Roboto, \"Noto Sans\", \"DejaVu Sans\", \"Liberation Sans\", sans-serif";

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg: Color,
    pub surface: Color,
    pub surface2: Color,
    pub surface3: Color,
    pub border: Color,
    pub border_strong: Color,
    pub text: Color,
    pub text2: Color,
    pub text3: Color,
    pub accent: Color,
    pub accent_pressed: Color,
    pub accent_text: Color,
    pub on_accent: Color,
    pub mint: Color,
    pub pink: Color,
    pub warning: Color,
    pub danger: Color,
    pub danger_text: Color,
    pub success: Color,
    pub info: Color,
    pub scrim: Color,
    pub nav: Color,
    pub nav_border: Color,
    pub shadow: Color,
}

impl Palette {
    pub fn dark() -> Self {
        Self {
            bg: Color::srgb(0x050505),
            surface: Color::srgb(0x0B0B0B),
            surface2: Color::srgb(0x141414),
            surface3: Color::srgb(0x1E1E1E),
            border: Color::srgba(0xFFFFFF30),
            border_strong: Color::srgba(0xFFFFFF66),
            text: Color::srgb(0xFFFFFF),
            text2: Color::srgb(0xD2D2D2),
            text3: Color::srgb(0x9E9E9E),
            accent: Color::srgb(0xFFFFFF),
            accent_pressed: Color::srgb(0xE6E6E6),
            accent_text: Color::srgb(0xFFFFFF),
            on_accent: Color::srgb(0x050505),
            mint: Color::srgb(0xB6FF3B),
            pink: Color::srgb(0xFF9AD5),
            warning: Color::srgb(0xFFD166),
            danger: Color::srgb(0xFF5C7A),
            danger_text: Color::srgb(0xFFB3C0),
            success: Color::srgb(0xB6FF3B),
            info: Color::srgb(0x9AD7FF),
            scrim: Color::srgba(0x000000CC),
            nav: Color::srgb(0x050505),
            nav_border: Color::srgba(0xFFFFFF30),
            shadow: Color::srgba(0x000000CC),
        }
    }

    pub fn light() -> Self {
        Self {
            bg: Color::srgb(0xF4F4F4),
            surface: Color::srgb(0xFFFFFF),
            surface2: Color::srgb(0xEBEBEB),
            surface3: Color::srgb(0xDEDEDE),
            border: Color::srgb(0xC8C8C8),
            border_strong: Color::srgb(0x8E8E8E),
            text: Color::srgb(0x0A0A0A),
            text2: Color::srgb(0x3A3A3A),
            text3: Color::srgb(0x5B5B5B),
            accent: Color::srgb(0x0A0A0A),
            accent_pressed: Color::srgb(0x2A2A2A),
            accent_text: Color::srgb(0x0A0A0A),
            on_accent: Color::srgb(0xFFFFFF),
            mint: Color::srgb(0x087565),
            pink: Color::srgb(0xB81576),
            warning: Color::srgb(0x7A5D00),
            danger: Color::srgb(0xC21F3A),
            danger_text: Color::srgb(0xC21F3A),
            success: Color::srgb(0x066B5B),
            info: Color::srgb(0x0A0A0A),
            scrim: Color::srgba(0x0000007A),
            nav: Color::srgb(0xFFFFFF),
            nav_border: Color::srgb(0xC8C8C8),
            shadow: Color::srgba(0x00000030),
        }
    }

    pub fn for_dark(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }

    pub fn severity(&self, rating: &str) -> Color {
        match rating.to_ascii_lowercase().as_str() {
            "critical" => self.danger_text,
            "high" => self.pink,
            "medium" => self.warning,
            "low" => self.mint,
            _ => self.text3,
        }
    }

    pub fn state_color(&self, state: &str) -> Color {
        match state.to_ascii_lowercase().as_str() {
            "needs-more-info" => self.warning,
            "triaged" | "retesting" => self.accent_text,
            "resolved" => self.success,
            "informative" | "not-applicable" | "duplicate" | "spam" => self.text3,
            "new" | "pending-program-review" => self.info,
            _ => self.text3,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Type {
    pub scale: f32,
    pub system: bool,
}

impl Type {
    pub fn new(scale: f32, system: bool) -> Self {
        Self { scale: scale.clamp(0.9, 1.3), system }
    }

    fn s(&self, v: f32) -> f32 { (v * self.scale * 100.0).round() / 100.0 }

    fn sans_family(&self) -> Family {
        if self.system { Family::Named(SYSTEM_SANS) } else { Family::Sans }
    }

    fn display_family(&self) -> Family {
        if self.system { Family::Named(SYSTEM_SANS) } else { Family::Named("Unbounded") }
    }

    fn mono_family(&self) -> Family {
        if self.system { Family::SystemMono } else { Family::Mono }
    }

    pub fn display(&self) -> TextStyle {
        TextStyle::new(self.s(30.0), 600.0)
            .family(self.display_family())
            .lh(self.s(34.0))
            .tracking(-0.75)
    }

    pub fn title(&self) -> TextStyle {
        TextStyle::new(self.s(21.0), 600.0)
            .family(self.display_family())
            .lh(self.s(26.0))
            .tracking(-0.25)
    }

    pub fn section(&self) -> TextStyle {
        TextStyle::new(self.s(18.0), 600.0)
            .family(self.display_family())
            .lh(self.s(22.0))
            .tracking(-0.1)
    }

    pub fn card_title(&self) -> TextStyle {
        TextStyle::new(self.s(15.0), 600.0)
            .family(self.sans_family())
            .lh(self.s(20.0))
            .tracking(-0.05)
    }

    pub fn body(&self) -> TextStyle {
        TextStyle::new(self.s(15.0), 400.0)
            .family(self.sans_family())
            .lh(self.s(22.0))
    }

    pub fn body_medium(&self) -> TextStyle {
        TextStyle::new(self.s(15.0), 500.0)
            .family(self.sans_family())
            .lh(self.s(22.0))
    }

    pub fn body_small(&self) -> TextStyle {
        TextStyle::new(self.s(13.5), 400.0)
            .family(self.sans_family())
            .lh(self.s(19.0))
    }

    pub fn button(&self) -> TextStyle {
        TextStyle::new(self.s(14.0), 600.0)
            .family(self.sans_family())
            .lh(self.s(18.0))
            .tracking(0.0)
    }

    pub fn label(&self) -> TextStyle {
        TextStyle::new(self.s(11.0), 600.0)
            .family(self.sans_family())
            .lh(self.s(15.0))
            .tracking(0.99)
    }

    pub fn caption(&self) -> TextStyle {
        TextStyle::new(self.s(12.0), 400.0)
            .family(self.sans_family())
            .lh(self.s(16.0))
    }

    pub fn caption_medium(&self) -> TextStyle {
        TextStyle::new(self.s(12.0), 500.0)
            .family(self.sans_family())
            .lh(self.s(16.0))
    }

    pub fn mono(&self) -> TextStyle {
        TextStyle::new(self.s(12.0), 500.0)
            .family(self.mono_family())
            .lh(self.s(18.0))
    }

    pub fn mono_small(&self) -> TextStyle {
        TextStyle::new(self.s(11.0), 500.0)
            .family(self.mono_family())
            .lh(self.s(16.0))
    }

    pub fn stat(&self) -> TextStyle {
        TextStyle::new(self.s(22.0), 600.0)
            .family(self.display_family())
            .lh(self.s(26.0))
            .tracking(-0.4)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Ui {
    pub p: Palette,
    pub ty: Type,
    pub reduced_motion: bool,
    pub high_contrast: bool,
    pub touch: bool,
    pub compact: bool,
}

impl Ui {
    pub fn new(dark: bool, scale: f32, reduced_motion: bool, high_contrast: bool, touch: bool, system_font: bool) -> Self {
        Self {
            p: Palette::for_dark(dark),
            ty: Type::new(scale, system_font),
            reduced_motion,
            high_contrast,
            touch,
            compact: true,
        }
    }

    pub fn border(&self) -> Color {
        if self.high_contrast { self.p.border_strong } else { self.p.border }
    }

    pub fn text2(&self) -> Color {
        if self.high_contrast { self.p.text } else { self.p.text2 }
    }

    pub fn text3(&self) -> Color {
        if self.high_contrast { self.p.text2 } else { self.p.text3 }
    }

    pub fn slop(&self, points: f32) -> f32 {
        if self.touch { points } else { 0.0 }
    }

    pub fn accent_text(&self) -> Color {
        if self.high_contrast { self.p.text } else { self.p.accent_text }
    }

    pub fn danger_text(&self) -> Color {
        if self.high_contrast { self.p.text } else { self.p.danger_text }
    }
}
