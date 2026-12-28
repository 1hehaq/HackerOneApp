//! Futurist design system: Unbounded / Onest / Martian Mono, solid colours, compact spacing.

use rune::tok::{Family, TextStyle};
use rune::{Color, Spring};

pub const MOTION: Spring = Spring::new(0.34, 0.08);
pub const MOTION_FAST: Spring = Spring::new(0.22, 0.04);

pub const S1: f32 = 4.0;
pub const S2: f32 = 8.0;
pub const S3: f32 = 12.0;
pub const S4: f32 = 16.0;
pub const S5: f32 = 20.0;
pub const S6: f32 = 24.0;
pub const S8: f32 = 32.0;

pub const R_SM: f32 = 8.0;
pub const R_MD: f32 = 12.0;
pub const R_LG: f32 = 16.0;
pub const R_XL: f32 = 20.0;
pub const R_PILL: f32 = 999.0;

pub const HIT: f32 = 44.0;
pub const CONTROL: f32 = 40.0;
pub const TAB_BAR: f32 = 58.0;
pub const TOP_BAR: f32 = 48.0;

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
}

impl Palette {
    pub fn dark() -> Self {
        Self {
            bg: Color::srgb(0x0E1020),
            surface: Color::srgb(0x171A2E),
            surface2: Color::srgb(0x20243D),
            surface3: Color::srgb(0x2A2F4D),
            border: Color::srgb(0x2E3352),
            border_strong: Color::srgb(0x454B70),
            text: Color::srgb(0xF4F6FF),
            text2: Color::srgb(0xB9C0D8),
            text3: Color::srgb(0x7F88A6),
            accent: Color::srgb(0x4C5BF0),
            accent_pressed: Color::srgb(0x3B49D6),
            accent_text: Color::srgb(0x9AA6FF),
            on_accent: Color::srgb(0xFFFFFF),
            mint: Color::srgb(0x5CE6C8),
            pink: Color::srgb(0xFF7AC8),
            warning: Color::srgb(0xF4C95D),
            danger: Color::srgb(0xC92A46),
            danger_text: Color::srgb(0xFF8A9B),
            success: Color::srgb(0x5CE6C8),
            info: Color::srgb(0x8C9AFF),
            scrim: Color::srgba(0x05060DB8),
            nav: Color::srgb(0x111426),
            nav_border: Color::srgb(0x262B45),
        }
    }

    pub fn light() -> Self {
        Self {
            bg: Color::srgb(0xF5F7FC),
            surface: Color::srgb(0xFFFFFF),
            surface2: Color::srgb(0xEDF1FA),
            surface3: Color::srgb(0xE2E8F5),
            border: Color::srgb(0xD5DBE8),
            border_strong: Color::srgb(0xB4BDD0),
            text: Color::srgb(0x14172B),
            text2: Color::srgb(0x4A526B),
            text3: Color::srgb(0x5E677F),
            accent: Color::srgb(0x3F3AFC),
            accent_pressed: Color::srgb(0x2B27D6),
            accent_text: Color::srgb(0x3F3AFC),
            on_accent: Color::srgb(0xFFFFFF),
            mint: Color::srgb(0x087565),
            pink: Color::srgb(0xB81576),
            warning: Color::srgb(0x7A5D00),
            danger: Color::srgb(0xC21F3A),
            danger_text: Color::srgb(0xC21F3A),
            success: Color::srgb(0x066B5B),
            info: Color::srgb(0x3F3AFC),
            scrim: Color::srgba(0x0B0D1A7A),
            nav: Color::srgb(0xFFFFFF),
            nav_border: Color::srgb(0xD5DBE8),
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
}

impl Type {
    pub fn new(scale: f32) -> Self {
        Self { scale: scale.clamp(0.9, 1.3) }
    }

    fn s(&self, v: f32) -> f32 { (v * self.scale * 100.0).round() / 100.0 }

    pub fn display(&self) -> TextStyle {
        TextStyle::new(self.s(30.0), 600.0)
            .family(Family::Named("Unbounded"))
            .lh(self.s(34.0))
            .tracking(-0.75)
    }

    pub fn large(&self) -> TextStyle {
        TextStyle::new(self.s(25.0), 600.0)
            .family(Family::Named("Unbounded"))
            .lh(self.s(30.0))
            .tracking(-0.55)
    }

    pub fn title(&self) -> TextStyle {
        TextStyle::new(self.s(21.0), 600.0)
            .family(Family::Named("Unbounded"))
            .lh(self.s(26.0))
            .tracking(-0.25)
    }

    pub fn section(&self) -> TextStyle {
        TextStyle::new(self.s(18.0), 600.0)
            .family(Family::Named("Unbounded"))
            .lh(self.s(22.0))
            .tracking(-0.1)
    }

    pub fn card_title(&self) -> TextStyle {
        TextStyle::new(self.s(15.0), 600.0)
            .family(Family::Sans)
            .lh(self.s(20.0))
            .tracking(-0.05)
    }

    pub fn body(&self) -> TextStyle {
        TextStyle::new(self.s(15.0), 400.0)
            .family(Family::Sans)
            .lh(self.s(22.0))
    }

    pub fn body_medium(&self) -> TextStyle {
        TextStyle::new(self.s(15.0), 500.0)
            .family(Family::Sans)
            .lh(self.s(22.0))
    }

    pub fn body_small(&self) -> TextStyle {
        TextStyle::new(self.s(13.5), 400.0)
            .family(Family::Sans)
            .lh(self.s(19.0))
    }

    pub fn button(&self) -> TextStyle {
        TextStyle::new(self.s(14.0), 600.0)
            .family(Family::Sans)
            .lh(self.s(18.0))
            .tracking(0.0)
    }

    pub fn label(&self) -> TextStyle {
        TextStyle::new(self.s(11.0), 600.0)
            .family(Family::Sans)
            .lh(self.s(15.0))
            .tracking(0.99)
    }

    pub fn caption(&self) -> TextStyle {
        TextStyle::new(self.s(12.0), 400.0)
            .family(Family::Sans)
            .lh(self.s(16.0))
    }

    pub fn caption_medium(&self) -> TextStyle {
        TextStyle::new(self.s(12.0), 500.0)
            .family(Family::Sans)
            .lh(self.s(16.0))
    }

    pub fn mono(&self) -> TextStyle {
        TextStyle::new(self.s(12.0), 500.0)
            .family(Family::Mono)
            .lh(self.s(18.0))
    }

    pub fn mono_small(&self) -> TextStyle {
        TextStyle::new(self.s(11.0), 500.0)
            .family(Family::Mono)
            .lh(self.s(16.0))
    }

    pub fn stat(&self) -> TextStyle {
        TextStyle::new(self.s(22.0), 600.0)
            .family(Family::Named("Unbounded"))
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
    pub fn new(dark: bool, scale: f32, reduced_motion: bool, high_contrast: bool, touch: bool) -> Self {
        Self {
            p: Palette::for_dark(dark),
            ty: Type::new(scale),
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
