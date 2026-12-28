use rune::{Color, El, Haptic, ScrollSpec, col, el, icon, row, text};

use crate::icons;
use crate::state::{OnboardingStep, Screen, State};
use crate::theme::*;
use crate::ui::Insets;

fn dither_layer(s: &State, width: f32, height: f32) -> Option<El> {
    s.dither.as_ref().map(|img| {
        el()
            .key("onboarding-dither")
            .absolute(0.0, 0.0)
            .w(width)
            .h(height)
            .pixels(img.pixels())
            .a11y_hidden()
    })
}

fn welcome(s: &State, ui: &Ui, insets: Insets, width: f32, height: f32) -> El {
    let void = Color::srgb(0x050505);
    let white = Color::WHITE;
    let mut root = el().w_full().h_full().fill(void);
    if let Some(layer) = dither_layer(s, width, height) {
        root = root.child(layer);
    }
    let wordmark = row()
        .h(28.0)
        .items_center()
        .child(icon(&icons::HACKERONE_WORDMARK, 148.0).color(white));
    let mark = icon(&icons::HACKERONE_MARK, 112.0).color(white);
    let primary = row()
        .key("btn-get-started")
        .w_full()
        .max_w(320.0)
        .h(52.0)
        .radius(R_MD)
        .center()
        .fill(white)
        .hover_fill(Color::srgb(0xE6E6E6))
        .press_fill(Color::srgb(0xCCCCCC))
        .press_scale(0.98)
        .hit_slop(ui.slop(2.0))
        .focusable(true)
        .role("button")
        .label("Get started")
        .on_press(|s: &mut State, tx: &mut rune::Tx| {
            s.screen = Screen::Onboarding(OnboardingStep::Privacy);
            tx.haptic(Haptic::Selection);
        })
        .child(text("Get started").font(ui.ty.button()).color(void));
    root.child(
        col()
            .w_full()
            .h_full()
            .pt(insets.top + 48.0)
            .pr(insets.right + 20.0)
            .pb(insets.bottom + 24.0)
            .pl(insets.left + 20.0)
            .items_center()
            .child(wordmark)
            .child(el().h(150.0))
            .child(mark)
            .child(el().grow(1.0))
            .child(primary),
    )
}

pub fn onboarding(
    s: &State,
    ui: &Ui,
    insets: Insets,
    step: OnboardingStep,
    width: f32,
    height: f32,
) -> El {
    if matches!(step, OnboardingStep::Welcome) {
        return welcome(s, ui, insets, width, height);
    }

    let void = Color::srgb(0x050505);
    let white = Color::WHITE;
    let mut root = el().w_full().h_full().fill(void);
    if let Some(layer) = dither_layer(s, width, height) {
        root = root.child(layer);
    }

    let brand = row()
        .w_full()
        .h(28.0)
        .items_center()
        .child(icon(&icons::HACKERONE_WORDMARK, 132.0).color(white));

    let mut points = col()
        .w_full()
        .fill(ui.p.surface)
        .radius(R_LG)
        .border(1.0, ui.border())
        .clip_rounded(R_LG);
    let lines = [
        "Token stays in your keychain.",
        "Cache encrypted on device.",
        "Direct to HackerOne.",
        "Screens protected.",
    ];
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            points = points.child(el().w_full().h(1.0).fill(ui.border()));
        }
        points = points.child(
            row()
                .w_full()
                .px(S4)
                .py(S3)
                .child(text(*line).font(ui.ty.body_small()).color(ui.p.text).wrap()),
        );
    }

    let content = col()
        .w_full()
        .gap(S5)
        .child(
            text("Private by design.")
                .font(ui.ty.display())
                .color(white)
                .wrap(),
        )
        .child(points);

    let actions = col()
                .w_full()
                .gap(S2)
                .child(
                    row()
                        .key("btn-connect-api-token")
                        .w_full()
                        .h(52.0)
                        .radius(R_MD)
                        .center()
                        .fill(white)
                        .hover_fill(Color::srgb(0xE6E6E6))
                        .press_fill(Color::srgb(0xCCCCCC))
                        .press_scale(0.98)
                        .hit_slop(ui.slop(2.0))
                        .focusable(true)
                        .role("button")
                        .label("Connect API token")
                        .on_press(|s: &mut State, tx: &mut rune::Tx| {
                            s.open_connect_onboarding();
                            tx.haptic(Haptic::Selection);
                        })
                        .child(text("Connect API token").font(ui.ty.button()).color(void)),
                )
                .child(
                    row()
                        .key("btn-back")
                        .w_full()
                        .h(44.0)
                        .radius(R_MD)
                        .center()
                        .fill(Color::TRANSPARENT)
                        .hover_fill(Color::WHITE.alpha(0.10))
                        .press_fill(Color::WHITE.alpha(0.18))
                        .press_scale(0.98)
                        .hit_slop(ui.slop(2.0))
                        .focusable(true)
                        .role("button")
                        .label("Back")
                        .on_press(|s: &mut State, tx: &mut rune::Tx| {
                            s.back_to_welcome();
                            tx.haptic(Haptic::Selection);
                        })
                        .child(text("Back").font(ui.ty.button()).color(Color::WHITE.alpha(0.9))),
                );

    root.child(
        col()
            .w_full()
            .h_full()
            .pt(insets.top + S4)
            .pb(insets.bottom + S4)
            .pr(insets.right + S5)
            .pl(insets.left + S5)
            .gap(S4)
            .child(brand)
            .child(
                col()
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .scroll(ScrollSpec { stick_bottom: false })
                    .justify_center()
                    .child(content),
            )
            .child(actions),
    )
}
