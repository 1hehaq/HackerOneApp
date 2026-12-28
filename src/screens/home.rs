use rune::{El, Haptic, col, el, icon, row, text};

use crate::icons;
use crate::models::*;
use crate::state::{InboxFilter, State, Tab};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, card, empty_state, link_button, list_card, loading_state,
    notifications_button, scroll_body, search_button, section_header, tab_bar,
};

use super::common::{notification_row, quick_tile, report_card, status_banners};

pub fn home(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = row()
        .w_full()
        .h(TOP_BAR + insets.top)
        .pt(insets.top)
        .pl(insets.left + S4)
        .pr(insets.right + S2)
        .center_y()
        .gap(S1)
        .child(
            row()
                .h(22.0)
                .items_center()
                .child(icon(&icons::HACKERONE_WORDMARK, 112.0).color(ui.p.text)),
        )
        .child(el().grow(1.0))
        .child(search_button(ui))
        .child(notifications_button(ui, s.unread_count()));

    let mut content = col().w_full().gap(S5);

    let needs = s.needs_action_count();
    if needs > 0 {
        content = content.child(card(
            ui,
            row()
                .w_full()
                .center_y()
                .gap(S3)
                .child(
                    text(format!(
                        "{needs} report{} need{} action",
                        if needs == 1 { "" } else { "s" },
                        if needs == 1 { "s" } else { "" }
                    ))
                    .font(ui.ty.card_title())
                    .color(ui.p.text)
                    .grow(1.0)
                    .min_w(0.0)
                    .wrap(),
                )
                .child(button(ui, "Review", ButtonKind::Primary, |s, tx| {
                    s.open_inbox_filter(InboxFilter::NeedsAction);
                    tx.haptic(Haptic::Selection);
                })),
        ));
    }

    let unread = s.unread_count();
    let notif_value = if s.notifications_error.is_some() && s.notifications.is_empty() {
        "Unavailable".to_string()
    } else if unread > 0 {
        format!("{unread} unread")
    } else {
        "All read".to_string()
    };
    let balance_value = if let Some(b) = s.balance {
        format_money(b, "USD")
    } else if !s.earnings.is_empty() {
        format_money(s.total_earnings(), "USD")
    } else {
        "—".to_string()
    };

    let tile_notifications = quick_tile(ui, "Notifications", &notif_value, |s, tx| {
        s.open_notifications();
        tx.haptic(Haptic::Selection);
    });
    let tile_programs = quick_tile(
        ui,
        "Programs",
        &format!(
            "{} program{}",
            s.programs.len(),
            if s.programs.len() == 1 { "" } else { "s" }
        ),
        |s, tx| {
            s.open_tab(Tab::Programs);
            tx.haptic(Haptic::Selection);
        },
    );
    let tile_balance = quick_tile(ui, "Balance", &balance_value, |s, tx| {
        s.open_earnings();
        tx.haptic(Haptic::Selection);
    });
    if ui.ty.scale > 1.15 {
        content = content.child(
            col()
                .w_full()
                .gap(S3)
                .child(tile_notifications)
                .child(tile_programs)
                .child(tile_balance),
        );
    } else {
        content = content.child(
            col()
                .w_full()
                .gap(S3)
                .child(
                    row()
                        .w_full()
                        .gap(S3)
                        .items_stretch()
                        .child(el().grow(1.0).min_w(0.0).child(tile_notifications))
                        .child(el().grow(1.0).min_w(0.0).child(tile_programs)),
                )
                .child(tile_balance),
        );
    }

    let mut recent: Vec<ReportSummary> = s.reports.clone();
    recent.sort_by(|a, b| {
        parse_timestamp(b.activity_at().unwrap_or(""))
            .unwrap_or(0)
            .cmp(&parse_timestamp(a.activity_at().unwrap_or("")).unwrap_or(0))
    });
    recent.truncate(3);

    content = content.child(
        col()
            .w_full()
            .gap(S3)
            .child(section_header(
                ui,
                "Recent activity",
                Some(link_button(ui, "View all", |s, tx| {
                    s.open_inbox();
                    tx.haptic(Haptic::Selection);
                })),
            ))
            .children(if recent.is_empty() {
                Some(if s.syncing {
                    card(ui, loading_state(ui, "Loading reports…"))
                } else if let Some(err) = &s.sync_error {
                    card(
                        ui,
                        empty_state(
                            ui,
                            "Couldn't load reports",
                            &err.guidance(),
                            Some(button(ui, "Retry", ButtonKind::Primary, |s, tx| {
                                s.start_sync();
                                tx.haptic(Haptic::Selection);
                            })),
                        ),
                    )
                } else {
                    card(ui, empty_state(ui, "No reports yet", "Your reports will appear here.", None))
                })
            } else {
                None
            })
            .children(recent.iter().map(|r| report_card(ui, s, r))),
    );

    let mut latest_notifications: Vec<Notification> = s.notifications.clone();
    latest_notifications.sort_by(|a, b| {
        parse_timestamp(b.created_at.as_deref().unwrap_or(""))
            .unwrap_or(0)
            .cmp(&parse_timestamp(a.created_at.as_deref().unwrap_or("")).unwrap_or(0))
    });
    latest_notifications.truncate(2);
    content = content.child(
        col()
            .w_full()
            .gap(S3)
            .child(section_header(
                ui,
                "Notifications",
                Some(link_button(ui, "View all", |s, tx| {
                    s.open_notifications();
                    tx.haptic(Haptic::Selection);
                })),
            ))
            .child(if latest_notifications.is_empty() {
                if s.syncing {
                    card(ui, loading_state(ui, "Loading notifications…"))
                } else if s.notifications_error.is_some() {
                    card(
                        ui,
                        row()
                            .w_full()
                            .center_y()
                            .gap(S3)
                            .child(
                                text("Couldn't load notifications")
                                    .font(ui.ty.body_small())
                                    .color(ui.text2())
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .wrap(),
                            )
                            .child(link_button(ui, "Retry", |s, tx| {
                                s.start_sync();
                                tx.haptic(Haptic::Selection);
                            })),
                    )
                } else {
                    card(
                        ui,
                        text("No notifications yet")
                            .font(ui.ty.body_small())
                            .color(ui.text2()),
                    )
                }
            } else {
                list_card(
                    ui,
                    latest_notifications
                        .iter()
                        .map(|n| notification_row(ui, s, n, s.is_notification_unread(n)))
                        .collect(),
                )
            }),
    );

    let mut main = col().w_full().h_full().child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, s, content, insets, S6))
        .child(tab_bar(ui, s, insets))
}
