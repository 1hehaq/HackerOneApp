use rune::{El, Haptic, HapticOutcome, col, el, icon, row, text};

use crate::icons;
use crate::state::{NotificationFilter, State};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, card, chip_tab, empty_state, icon_button, list_card, refresh_button,
    scroll_body, top_bar,
};

use super::common::{notification_row, status_banners};

pub fn notifications(s: &State, ui: &Ui, insets: Insets) -> El {
    let unread = s.unread_count();
    let mut trailing = row().gap(0.0);
    trailing = trailing.child(icon_button(ui, &icons::INFO, "How notifications work", |s, tx| {
        s.sheet = Some(crate::state::Sheet::NotificationHelp);
        tx.haptic(Haptic::Selection);
    }));
    if unread > 0 {
        trailing = trailing.child(icon_button(ui, &icons::CHECK_CHECK, "Mark all read", |s, tx| {
            s.mark_all_notifications_read();
            tx.haptic(Haptic::Notify(HapticOutcome::Success));
        }));
    }
    trailing = trailing.child(refresh_button(ui));
    let top = top_bar(ui, insets, "Notifications", true, Some(trailing));

    let list = s.filtered_notifications();
    let mut content = col()
        .w_full()
        .gap(S3);
    if s.settings.notifications_enabled
        && !s.notification_permission.allowed()
        && s.notification_permission != crate::state::PermissionState::Requesting
    {
        let (title, body, action) = match s.notification_permission {
            crate::state::PermissionState::Denied => (
                "Notifications are blocked",
                "Allow notifications for HackerOne in system settings to get on-device alerts.",
                Some(button(ui, "Open settings", ButtonKind::Secondary, |s, tx| {
                    s.open_notification_settings();
                    tx.haptic(Haptic::Selection);
                })),
            ),
            crate::state::PermissionState::Unavailable => (
                "Notifications unavailable",
                "This device or build does not support local notifications.",
                None,
            ),
            _ => (
                "Enable notifications",
                "Allow HackerOne to post on-device notifications for new activity.",
                Some(button(ui, "Allow", ButtonKind::Secondary, |s, tx| {
                    s.request_notification_permission();
                    tx.haptic(Haptic::Selection);
                })),
            ),
        };
        content = content.child(card(
            ui,
            row()
                .w_full()
                .gap(S3)
                .items_start()
                .child(icon(&icons::BELL, 18.0).color(ui.p.warning))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(text(title).font(ui.ty.card_title()).color(ui.p.text))
                        .child(text(body).font(ui.ty.caption()).color(ui.text2()).wrap())
                        .children(action),
                ),
        ));
    }
    content = content
        .child(
            row()
                .w_full()
                .gap(S2)
                .center_y()
                .child(chip_tab(ui, "All", s.notification_filter == NotificationFilter::All, |s, tx| {
                    s.notification_filter = NotificationFilter::All;
                    tx.haptic(Haptic::Selection);
                }))
                .child(crate::ui::chip_tab_key(
                    ui,
                    "notifications-unread",
                    &if unread > 0 { format!("Unread {unread}") } else { "Unread".to_string() },
                    s.notification_filter == NotificationFilter::Unread,
                    |s, tx| {
                        s.notification_filter = NotificationFilter::Unread;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(el().grow(1.0)),
        );

    if list.is_empty() {
        if s.notifications.is_empty() && s.syncing {
            content = content.child(card(ui, crate::ui::loading_state(ui, "Loading notifications…")));
        } else if s.notifications.is_empty() && s.sync_error.is_some() {
            let err = s.sync_error.as_ref().unwrap();
            content = content.child(card(
                ui,
                crate::ui::error_state(
                    ui,
                    err.title(),
                    &err.message,
                    &err.guidance(),
                    Some(button(ui, "Retry", ButtonKind::Primary, |s, tx| {
                        s.start_sync();
                        tx.haptic(Haptic::Selection);
                    })),
                ),
            ));
        } else {
            content = content.child(card(
                ui,
                empty_state(
                    ui,
                    &icons::BELL,
                    if s.notification_filter == NotificationFilter::Unread {
                        "No unread notifications"
                    } else {
                        "No notifications yet"
                    },
                    if s.notification_filter == NotificationFilter::Unread {
                        "You're all caught up. Switch to All to see older updates."
                    } else {
                        "New comments, state changes, and bounty awards will appear here."
                    },
                    (s.notification_filter == NotificationFilter::Unread).then(|| {
                        button(ui, "Show all", ButtonKind::Secondary, |s, tx| {
                            s.notification_filter = NotificationFilter::All;
                            tx.haptic(Haptic::Selection);
                        })
                    }),
                ),
            ));
        }
    } else {
        content = content.child(list_card(
            ui,
            list.iter()
                .map(|n| notification_row(ui, n, s.is_notification_unread(n)))
                .collect(),
        ));
    }

    content = content.child(
        card(
            ui,
            row()
                .w_full()
                .gap(S3)
                .items_start()
                .child(icon(&icons::INFO, 18.0).color(ui.p.info))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text("How notifications work")
                                .font(ui.ty.card_title())
                                .color(ui.p.text),
                        )
                        .child(
                            text(format!(
                                "HackerOne checks for new activity every {} seconds while the app is open and posts local notifications on this device. HackerOne does not provide remote push for personal API tokens.",
                                s.poll_seconds()
                            ))
                            .font(ui.ty.caption())
                            .color(ui.text2())
                            .wrap(),
                        ),
                ),
        ),
    );

    let mut main = col().w_full().h_full().fill(ui.p.bg).child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, content, insets, insets.bottom + S6))
}
