use rune::{Align, Color, El, Haptic, col, el, icon, row, text};

use crate::icons;
use crate::state::State;
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, spinner, toast_transition, toast_view,
};

fn dither_bg(s: &State, width: f32, height: f32) -> Option<El> {
    s.dither.as_ref().map(|img| {
        el()
            .key("overlay-dither")
            .absolute(0.0, 0.0)
            .w(width)
            .h(height)
            .pixels(img.pixels())
            .a11y_hidden()
    })
}

pub fn splash(s: &State, ui: &Ui, width: f32, height: f32) -> El {
    let void = Color::srgb(0x050505);
    let white = Color::WHITE;
    let mut root = el().w_full().h_full().fill(void);
    if let Some(layer) = dither_bg(s, width, height) {
        root = root.child(layer);
    }
    root = root.child(
        el()
            .absolute(0.0, 0.0)
            .w(width)
            .h(height)
            .fill(Color::srgba(0x000000A6))
            .a11y_hidden(),
    );
    root.child(
        col()
            .w_full()
            .h_full()
            .center()
            .gap(S4)
            .child(icon(&icons::HACKERONE_MARK, 72.0).color(white))
            .child(icon(&icons::HACKERONE_WORDMARK, 132.0).color(white))
            .child(
                row()
                    .center()
                    .gap(S2)
                    .child(spinner(ui, 20.0, white))
                    .child(
                        text("Opening your workspace…")
                            .font(ui.ty.caption())
                            .color(Color::WHITE.alpha(0.8)),
                    ),
            ),
    )
}

pub fn privacy_cover(s: &State, ui: &Ui) -> El {
    let void = Color::srgb(0x050505);
    let mut root = el().w_full().h_full().fill(void);
    if let Some(img) = &s.dither {
        root = root.child(
            el()
                .key("privacy-dither")
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .pixels(img.pixels())
                .a11y_hidden(),
        );
    }
    root = root.child(
        el()
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .fill(Color::srgba(0x000000B3))
            .a11y_hidden(),
    );
    if s.locked {
        let mut content = col()
            .w_full()
            .max_w(340.0)
            .items_center()
            .gap(S4)
            .child(
                el()
                    .size(72.0, 72.0)
                    .radius(R_LG)
                    .fill(ui.p.surface2)
                    .border(1.0, ui.border())
                    .center()
                    .child(icon(&icons::LOCK, 32.0).color(ui.p.text)),
            )
            .child(
                text("HackerOne is locked")
                    .font(ui.ty.title())
                    .color(ui.p.text)
                    .w_full()
                    .align(Align::Center)
                    .wrap(),
            )
            .child(
                text("Confirm it's you to view your reports and notifications.")
                    .font(ui.ty.body_small())
                    .color(ui.text2())
                    .w_full()
                    .align(Align::Center)
                    .wrap(),
            );
        if let Some(err) = &s.lock_error {
            content = content.child(
                text(err.clone())
                    .font(ui.ty.caption())
                    .color(ui.danger_text())
                    .w_full()
                    .align(Align::Center)
                    .wrap(),
            );
        }
        content = content.child(
            button(ui, "Unlock", ButtonKind::Primary, |s, tx| {
                s.request_unlock(tx);
                tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
            })
            .w_full()
            .h(CONTROL),
        );
        if s.lock_unavailable {
            content = content.child(
                button(ui, "Turn off app lock", ButtonKind::Ghost, |s, tx| {
                    s.disable_lock_and_unlock(tx);
                    tx.haptic(Haptic::Selection);
                })
                .w_full(),
            );
        }
        return root.child(
            col()
                .w_full()
                .h_full()
                .center()
                .px(S6)
                .child(content),
        );
    }

    root.child(
        col()
            .w_full()
            .h_full()
            .center()
            .gap(S4)
            .px(S6)
            .child(
                el()
                    .size(72.0, 72.0)
                    .radius(R_LG)
                    .fill(ui.p.accent)
                    .center()
                    .child(icon(&icons::HACKERONE_MARK, 44.0).color(ui.p.on_accent)),
            )
            .child(text("HackerOne").font(ui.ty.title()).color(ui.p.text))
            .child(
                text("Content hidden while the app is in the background.")
                    .font(ui.ty.body_small())
                    .color(ui.text2())
                    .align(Align::Center)
                    .wrap(),
            ),
    )
}

pub fn toast_overlay(s: &State, ui: &Ui, insets: Insets) -> Option<El> {
    let toast = s.toast.as_ref()?;
    Some(
        col()
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .justify_end()
            .items_center()
            .pb(if s.shows_tab_bar() { insets.bottom + TAB_BAR + S4 } else { insets.bottom + S4 })
            .pl(insets.left + S4)
            .pr(insets.right + S4)
            .child(if ui.reduced_motion {
                toast_view(ui, toast)
            } else {
                toast_view(ui, toast).transition(toast_transition())
            }),
    )
}
