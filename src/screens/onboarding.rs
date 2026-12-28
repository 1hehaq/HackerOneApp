use rune::{Align, Color, El, Haptic, ScrollSpec, col, el, icon, row, text};

use crate::icons;
use crate::state::{OnboardingStep, Screen, State};
use crate::theme::*;
use crate::ui::Insets;

fn privacy_point(ui: &Ui, ic: &'static rune::Icon, title: &str, body: &str) -> El {
    row()
        .w_full()
        .gap(S3)
        .items_start()
        .child(icon(ic, 18.0).color(Color::WHITE))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text(title).font(ui.ty.card_title()).color(Color::WHITE))
                .child(text(body).font(ui.ty.caption()).color(Color::WHITE.alpha(0.8)).wrap()),
        )
}

fn dither_layer(s: &State, width: f32, height: f32) -> Option<El> {
    s.dither.as_ref().map(|img| {
        el()
            .key("onboarding-dither")
            .absolute(width - 390.0, height - 844.0)
            .w(390.0)
            .h(844.0)
            .pixels(img.pixels())
            .a11y_hidden()
    })
}

fn welcome(s: &State, ui: &Ui, insets: Insets, width: f32, height: f32) -> El {
    let blue = Color::srgb(0x0B1BFF);
    let white = Color::WHITE;
    let mut root = el().w_full().h_full().fill(blue);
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
        .radius(R_PILL)
        .center()
        .fill(white)
        .hover_fill(Color::srgb(0xE8EBFF))
        .press_fill(Color::srgb(0xD6DBFF))
        .press_scale(0.97)
        .hit_slop(ui.slop(4.0))
        .focusable(true)
        .role("button")
        .label("Get started")
        .on_press(|s: &mut State, tx: &mut rune::Tx| {
            s.screen = Screen::Onboarding(OnboardingStep::Privacy);
            tx.haptic(Haptic::Selection);
        })
        .child(text("Get started").font(ui.ty.button()).color(blue));
    let fine = col()
        .fill(blue)
        .px(S3)
        .py(S1)
        .radius(R_PILL)
        .child(
            text("Unofficial client")
                .font(ui.ty.mono_small())
                .color(Color::WHITE.alpha(0.85)),
        );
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
            .child(primary)
            .child(el().h(20.0))
            .child(fine),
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

    let blue = Color::srgb(0x0B1BFF);
    let white = Color::WHITE;
    let mut root = el().w_full().h_full().fill(blue);
    if let Some(layer) = dither_layer(s, width, height) {
        root = root.child(layer);
    }

    let brand = row()
        .w_full()
        .h(24.0)
        .items_center()
        .child(icon(&icons::HACKERONE_WORDMARK, 124.0).color(white));

    let content = col()
        .w_full()
        .gap(S5)
        .child(
            el()
                .size(64.0, 64.0)
                .radius(R_XL)
                .fill(Color::WHITE.alpha(0.14))
                .center()
                .child(icon(&icons::FINGERPRINT, 30.0).color(white)),
        )
        .child(
            text("Private by design.")
                .font(ui.ty.display())
                .color(white)
                .wrap(),
        )
        .child(
            text("Connect directly to HackerOne with your API token. There is no developer server in the middle.")
                .font(ui.ty.body())
                .color(Color::WHITE.alpha(0.85))
                .wrap(),
        )
        .child(
            col()
                .w_full()
                .fill(Color::srgb(0x0814CC))
                .radius(R_LG)
                .border(1.0, Color::WHITE.alpha(0.25))
                .clip_rounded(R_LG)
                .padding(S3)
                .gap(S3)
                .child(privacy_point(
                    ui,
                    &icons::KEY_ROUND,
                    "Token in the OS credential store",
                    "Your token is kept in the platform keychain, never in plain preferences or logs.",
                ))
                .child(privacy_point(
                    ui,
                    &icons::MEMORY_STICK,
                    "Encrypted local cache",
                    "Cached reports and profile data are encrypted at rest with a device-bound key.",
                ))
                .child(privacy_point(
                    ui,
                    &icons::SERVER,
                    "No middleman backend",
                    "Requests go straight from this device to api.hackerone.com over HTTPS.",
                ))
                .child(privacy_point(
                    ui,
                    &icons::EYE_OFF,
                    "Screens protected",
                    "App-switcher privacy cover, optional device lock, and capture blocking on Android.",
                )),
        )
        .child(
            col()
                .w_full()
                .gap(S2)
                .child(
                    row()
                        .key("btn-connect-api-token")
                        .w_full()
                        .h(52.0)
                        .radius(R_PILL)
                        .center()
                        .fill(white)
                        .hover_fill(Color::srgb(0xE8EBFF))
                        .press_fill(Color::srgb(0xD6DBFF))
                        .press_scale(0.97)
                        .hit_slop(ui.slop(4.0))
                        .focusable(true)
                        .role("button")
                        .label("Connect API token")
                        .on_press(|s: &mut State, tx: &mut rune::Tx| {
                            s.open_connect_onboarding();
                            tx.haptic(Haptic::Selection);
                        })
                        .child(text("Connect API token").font(ui.ty.button()).color(blue)),
                )
                .child(
                    row()
                        .key("btn-back")
                        .w_full()
                        .h(44.0)
                        .radius(R_PILL)
                        .center()
                        .fill(blue)
                        .hover_fill(Color::WHITE.alpha(0.12))
                        .press_fill(Color::WHITE.alpha(0.2))
                        .press_scale(0.97)
                        .hit_slop(ui.slop(4.0))
                        .focusable(true)
                        .role("button")
                        .label("Back")
                        .on_press(|s: &mut State, tx: &mut rune::Tx| {
                            s.back_to_welcome();
                            tx.haptic(Haptic::Selection);
                        })
                        .child(text("Back").font(ui.ty.button()).color(Color::WHITE.alpha(0.9))),
                ),
        );

    root.child(
        col()
            .w_full()
            .h_full()
            .pt(insets.top + S4)
            .pb(insets.bottom + S4)
            .gap(S4)
            .child(
                col()
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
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
                            .child(
                                col()
                                    .w_full()
                                    .pt(S2)
                                    .pb(S4)
                                    .child(content),
                            ),
                    ),
            )
            .child(
                col()
                    .w_full()
                    .fill(blue)
                    .py(S2)
                    .px(insets.left + S5)
                    .items_center()
                    .child(
                        text("Independent, unofficial client. Not affiliated with or endorsed by HackerOne.")
                            .font(ui.ty.caption())
                            .color(Color::WHITE.alpha(0.8))
                            .w_full()
                            .align(Align::Center)
                            .wrap(),
                    ),
            ),
    )
}
