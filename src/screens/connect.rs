use rune::{Align, El, Haptic, col, el, icon, row, text};

use crate::icons;
use crate::state::{Sheet, State};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, card, loading_state, page, scroll_body, section_label, token_field,
    top_bar, username_field,
};

pub fn connect(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(ui, insets, "Connect", true, None);

    let mut form = col()
        .w_full()
        .gap(S4)
        .child(
            col()
                .w_full()
                .gap(S2)
                .child(
                    el()
                        .size(52.0, 52.0)
                        .radius(R_LG)
                        .fill(ui.p.surface2)
                        .center()
                        .child(icon(&icons::KEY_ROUND, 24.0).color(ui.accent_text())),
                )
                .child(text("Connect your account").font(ui.ty.title()).color(ui.p.text).wrap())
                .child(
                    text("Use your HackerOne username and a personal API token. The token stays on this device.")
                        .font(ui.ty.body_small())
                        .color(ui.text2())
                        .wrap(),
                ),
        )
        .child(
            card(
                ui,
                col()
                    .w_full()
                    .gap(S3)
                    .child(
                        col()
                            .w_full()
                            .gap(S1)
                            .child(section_label(ui, "Username"))
                            .child(username_field(
                                ui,
                                &s.username_input,
                                "HackerOne username",
                                |s: &mut State| &mut s.username_input,
                            )),
                    )
                    .child(
                        col()
                            .w_full()
                            .gap(S1)
                            .child(section_label(ui, "API token"))
                            .child(token_field(
                                ui,
                                &s.token_input,
                                "Paste your API token",
                                |s: &mut State| &mut s.token_input,
                            ))
                            .child(
                                text("Stored in the OS credential store. Never logged or sent anywhere except HackerOne.")
                                    .font(ui.ty.caption())
                                    .color(ui.text3())
                                    .wrap(),
                            ),
                    ),
            ),
        );

    if let Some(err) = &s.connect_error {
        form = form.child(
            card(
                ui,
                row()
                    .w_full()
                    .gap(S3)
                    .items_start()
                    .child(icon(&icons::CIRCLE_ALERT, 20.0).color(ui.danger_text()))
                    .child(
                        col()
                            .grow(1.0)
                            .min_w(0.0)
                            .gap(2.0)
                            .child(text(err.title()).font(ui.ty.card_title()).color(ui.p.text).wrap())
                            .child(text(err.message.clone()).font(ui.ty.caption()).color(ui.text2()).wrap())
                            .child(text(err.guidance()).font(ui.ty.caption()).color(ui.text2()).wrap()),
                    ),
            ),
        );
    }

    if s.connecting {
        form = form.child(card(ui, loading_state(ui, "Checking your token with HackerOne…")));
    } else {
        form = form.child(
            button(ui, "Connect", ButtonKind::Primary, |s, tx| {
                s.submit_connect();
                tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                tx.instant();
            })
            .w_full()
            .h(HIT),
        );
    }

    form = form
        .child(
            button(ui, "Token help", ButtonKind::Ghost, |s, tx| {
                s.sheet = Some(Sheet::TokenHelp);
                tx.haptic(Haptic::Selection);
            })
            .w_full(),
        )
        .child(
            card(
                ui,
                col()
                    .w_full()
                    .gap(S2)
                    .child(section_label(ui, "Where to find your token"))
                    .child(
                        text("1. Sign in to HackerOne and open Settings → API Token.")
                            .font(ui.ty.caption())
                            .color(ui.text2())
                            .wrap(),
                    )
                    .child(
                        text("2. Create a new token and copy it immediately — HackerOne shows it once.")
                            .font(ui.ty.caption())
                            .color(ui.text2())
                            .wrap(),
                    )
                    .child(
                        text("3. Paste it here. Creating a new token revokes the previous one.")
                            .font(ui.ty.caption())
                            .color(ui.text2())
                            .wrap(),
                    ),
            ),
        )
        .child(
            text("Independent, unofficial client. Not affiliated with or endorsed by HackerOne.")
                .font(ui.ty.caption())
                .color(ui.text3())
                .w_full()
                .align(Align::Center)
                .wrap(),
        );

    page(ui, top, scroll_body(ui, form, insets, insets.bottom + S6))
}
