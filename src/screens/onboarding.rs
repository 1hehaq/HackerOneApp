use rune::{Color, El, Haptic, ScrollSpec, col, el, icon, row, text};

use crate::icons;
use crate::state::{OnboardingStep, PermissionState, Sheet, State};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, card, divider, link_button, loading_state, section_label,
    setting_row, setting_row_switch, status_pill, token_field, username_field_with,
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

fn bottom_form_shell(insets: Insets, brand: El, form: El) -> El {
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
                .justify_end()
                .child(
                    col()
                        .w_full()
                        .pt(S2)
                        .pb(S6)
                        .child(form),
                ),
        )
}

fn permissions(s: &State, ui: &Ui, insets: Insets) -> El {
    let white = Color::WHITE;
    let brand = row()
        .w_full()
        .h(28.0)
        .items_center()
        .child(icon(&icons::HACKERONE_WORDMARK, 132.0).color(white));

    let permission_trailing = if s.notification_permission.allowed() {
        status_pill(ui, "Allowed", ui.p.mint)
    } else if s.notification_permission == PermissionState::Requesting {
        status_pill(ui, "Requesting…", ui.p.warning)
    } else if s.notification_permission == PermissionState::Denied {
        status_pill(ui, "Blocked", ui.danger_text())
    } else if s.notification_permission == PermissionState::Unavailable {
        status_pill(ui, "Unavailable", ui.text3())
    } else {
        text("Allow")
            .font(ui.ty.caption_medium())
            .color(ui.accent_text())
    };

    let rows = col()
        .w_full()
        .gap(S2)
        .child(setting_row(
            ui,
            "Notifications",
            Some("Program replies, bounty awards, and report updates"),
            permission_trailing,
            |s, tx| {
                if s.notification_permission == PermissionState::Denied {
                    s.open_notification_settings();
                } else if !s.notification_permission.allowed() {
                    s.request_notification_permission();
                }
                tx.haptic(Haptic::Selection);
            },
        ))
        .child(divider(ui))
        .child(setting_row_switch(
            ui,
            "App lock",
            Some("Require device unlock when opening"),
            s.settings.lock_enabled,
            |s, tx| {
                s.set_lock_enabled(!s.settings.lock_enabled, tx);
                tx.haptic(Haptic::Selection);
            },
        ))
        .child(divider(ui))
        .child(setting_row_switch(
            ui,
            "Block screen capture",
            Some("Hide app content from screenshots and recents"),
            s.settings.capture_block,
            |s, tx| {
                s.set_capture_block(!s.settings.capture_block);
                tx.haptic(Haptic::Selection);
            },
        ));

    let allowed = s.notification_permission.allowed();
    let denied = s.notification_permission == PermissionState::Denied;
    let primary_label = if allowed {
        "Continue"
    } else if denied {
        "Open settings"
    } else {
        "Allow notifications"
    };

    let mut form = col()
        .w_full()
        .gap(S4)
        .child(
            text("Permissions")
                .font(ui.ty.title())
                .color(white)
                .wrap(),
        )
        .child(
            text("Choose what HackerOne can do on this device. You can change these later in Settings.")
                .font(ui.ty.caption())
                .color(ui.text2())
                .wrap(),
        )
        .child(card(ui, rows))
        .child(
            button(ui, primary_label, ButtonKind::Primary, |s, tx| {
                if s.notification_permission.allowed() {
                    s.finish_permissions(tx);
                } else if s.notification_permission == PermissionState::Denied {
                    s.open_notification_settings();
                } else {
                    s.request_notification_permission();
                }
                tx.haptic(Haptic::Selection);
            })
            .w_full()
            .h(52.0),
        );
    if !allowed {
        form = form.child(
            button(ui, "Not now", ButtonKind::Ghost, |s, tx| {
                s.finish_permissions(tx);
                tx.haptic(Haptic::Selection);
            })
            .w_full(),
        );
    }

    bottom_form_shell(insets, brand, form)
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
    if matches!(step, OnboardingStep::Permissions) {
        return permissions(s, ui, insets);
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

    bottom_form_shell(insets, brand, form)
}
