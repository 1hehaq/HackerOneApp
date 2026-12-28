use rune::{El, Haptic, col, text};

use crate::state::{Sheet, State};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, card, loading_state, page, scroll_body, token_field, top_bar,
    username_field,
};

pub fn connect(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(ui, insets, "Connect", true, None);

    let mut form = col()
        .w_full()
        .gap(S4)
        .child(
            text("Connect HackerOne")
                .font(ui.ty.title())
                .color(ui.p.text)
                .wrap(),
        )
        .child(
            card(
                ui,
                col()
                    .w_full()
                    .gap(S3)
                    .child(username_field(
                        ui,
                        &s.username_input,
                        "Username",
                        |s: &mut State| &mut s.username_input,
                    ))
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
            ),
        );

    if let Some(err) = &s.connect_error {
        form = form.child(
            card(
                ui,
                col()
                    .w_full()
                    .gap(2.0)
                    .child(text(err.title()).font(ui.ty.card_title()).color(ui.p.text).wrap())
                    .child(text(err.guidance()).font(ui.ty.caption()).color(ui.text2()).wrap()),
            ),
        );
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
            .h(CONTROL),
        );
    }

    form = form.child(
        button(ui, "Token help", ButtonKind::Ghost, |s, tx| {
            s.sheet = Some(Sheet::TokenHelp);
            tx.haptic(Haptic::Selection);
        })
        .w_full(),
    );

    page(ui, top, scroll_body(ui, s, form, insets, insets.bottom + S6))
}
