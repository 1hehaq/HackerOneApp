use rune::{Color, El, Haptic, ScrollSpec, col, el, icon, row, text};

use crate::icons;
use crate::state::{OnboardingStep, Sheet, State};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, card, link_button, loading_state, section_label, token_field,
    username_field_with,
};

fn welcome(ui: &Ui, insets: Insets) -> El {
    let void = Color::srgb(0x050505);
    let white = Color::WHITE;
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
            s.open_onboarding_connect();
            tx.haptic(Haptic::Selection);
        })
        .child(text("Get started").font(ui.ty.button()).color(void));
    col()
        .w_full()
        .h_full()
        .pt(insets.top + 48.0)
        .pr(insets.right + 20.0)
        .pb(insets.bottom + 24.0)
        .pl(insets.left + 20.0)
        .items_center()
        .child(
            el()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .fill(Color::srgba(0x00000080))
                .a11y_hidden(),
        )
        .child(wordmark)
        .child(el().h(150.0))
        .child(mark)
        .child(el().grow(1.0))
        .child(primary)
}

pub fn onboarding(
    s: &State,
    ui: &Ui,
    insets: Insets,
    step: OnboardingStep,
    _width: f32,
    _height: f32,
) -> El {
    if matches!(step, OnboardingStep::Welcome) {
        return welcome(ui, insets);
    }

    let white = Color::WHITE;
    let brand = row()
        .w_full()
        .h(28.0)
        .items_center()
        .child(icon(&icons::HACKERONE_WORDMARK, 132.0).color(white));

    let mut form = col()
        .w_full()
        .gap(S4)
        .child(
            text("Connect HackerOne")
                .font(ui.ty.title())
                .color(white)
                .wrap(),
        )
        .child(
            col()
                .w_full()
                .gap(S2)
                .child(section_label(ui, "Username"))
                .child(username_field_with(
                    ui,
                    &s.username_input,
                    "Username",
                    false,
                    |s: &mut State| &mut s.username_input,
                )),
        )
        .child(
            col()
                .w_full()
                .gap(S2)
                .child(section_label(ui, "API token"))
                .child(token_field(
                    ui,
                    &s.token_input,
                    "API token",
                    |s: &mut State| &mut s.token_input,
                ))
                .child(
                    text("Token stays on this device.")
                        .font(ui.ty.caption())
                        .color(ui.text3()),
                ),
        );

    if let Some(err) = &s.connect_error {
        form = form.child(card(
            ui,
            col()
                .w_full()
                .gap(2.0)
                .child(text(err.title()).font(ui.ty.card_title()).color(ui.p.text).wrap())
                .child(text(err.guidance()).font(ui.ty.caption()).color(ui.text2()).wrap()),
        ));
    }

    if s.connecting {
        form = form.child(card(ui, loading_state(ui, "Checking token…")));
    } else {
        form = form.child(
            button(ui, "Connect", ButtonKind::Primary, |s, tx| {
                s.submit_connect();
                tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                tx.instant();
            })
            .w_full()
            .h(52.0),
        );
    }

    form = form
        .child(
            row().w_full().center().child(link_button(ui, "Token help", |s, tx| {
                s.sheet = Some(Sheet::TokenHelp);
                tx.haptic(Haptic::Selection);
            })),
        )
        .child(
            button(ui, "Back", ButtonKind::Ghost, |s, tx| {
                s.back_to_welcome();
                tx.haptic(Haptic::Selection);
            })
            .w_full(),
        );

    col()
        .w_full()
        .h_full()
        .pt(insets.top + S4)
        .pb(insets.bottom + S4)
        .pr(insets.right + S5)
        .pl(insets.left + S5)
        .gap(S4)
        .child(
            el()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .fill(Color::srgba(0x00000099))
                .a11y_hidden(),
        )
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
                        .pb(S6)
                        .child(form),
                ),
        )
}
