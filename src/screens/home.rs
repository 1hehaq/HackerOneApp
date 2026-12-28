use rune::{Align, El, Haptic, col, el, icon, row, text};

use crate::icons;
use crate::models::*;
use crate::state::{InboxFilter, State, Tab};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, card, empty_state, link_button, list_card, loading_state, notifications_button,
    scroll_body, search_button, section_header, settings_button, tab_bar,
};

use super::common::{notification_row, program_card, quick_tile, report_card, status_banners};

pub fn home(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = row()
        .w_full()
        .h(TOP_BAR + insets.top)
        .pt(insets.top)
        .pl(insets.left + S4)
        .pr(insets.right + S4)
        .center_y()
        .gap(S2)
        .fill(ui.p.bg)
        .child(
            row()
                .h(22.0)
                .items_center()
                .child(icon(&icons::HACKERONE_WORDMARK, 112.0).color(ui.p.text)),
        )
        .child(el().grow(1.0))
        .child(search_button(ui))
        .child(notifications_button(ui, s.unread_count()))
        .child(settings_button(ui));

    let name = s
        .profile
        .as_ref()
        .map(|p| {
            if !p.name.trim().is_empty() {
                p.name.clone()
            } else {
                p.username.clone()
            }
        })
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| s.username.clone());
    let first = name.split_whitespace().next().unwrap_or("researcher");
    let sync_line = if s.last_sync.is_some() {
        format!("Synced {}", format_relative_epoch(s.last_sync))
    } else {
        "Not synced yet".to_string()
    };

    let mut content = col()
        .w_full()
        .gap(S5)
        .child(
            col()
                .w_full()
                .gap(S1)
                .child(
                    text(format!("Welcome back, {first}"))
                        .font(ui.ty.large())
                        .color(ui.p.text)
                        .wrap(),
                )
                .child(
                    text(format!("@{} · {sync_line}", s.username))
                        .font(ui.ty.caption())
                        .color(ui.text2())
                        .truncate(),
                ),
        );

    let needs = s.needs_action_count();
    if needs > 0 {
        content = content.child(card(
            ui,
            row()
                .w_full()
                .center_y()
                .gap(S3)
                .child(
                    el()
                        .size(40.0, 40.0)
                        .radius(R_MD)
                        .fill(ui.p.surface2)
                        .center()
                        .child(icon(&icons::CIRCLE_ALERT, 20.0).color(ui.p.warning)),
                )
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(format!(
                                "{needs} report{} need{} your action",
                                if needs == 1 { "" } else { "s" },
                                if needs == 1 { "s" } else { "" }
                            ))
                            .font(ui.ty.card_title())
                            .color(ui.p.text)
                            .wrap(),
                        )
                        .child(
                            text("HackerOne is waiting for more information.")
                                .font(ui.ty.caption())
                                .color(ui.text2())
                                .wrap(),
                        ),
                )
                .child(
                    button(ui, "Review", ButtonKind::Primary, |s, tx| {
                        s.open_inbox_filter(InboxFilter::NeedsAction);
                        tx.haptic(Haptic::Selection);
                    }),
                ),
        ));
    } else {
        content = content.child(card(
            ui,
            row()
                .w_full()
                .center_y()
                .gap(S3)
                .child(
                    el()
                        .size(40.0, 40.0)
                        .radius(R_MD)
                        .fill(ui.p.surface2)
                        .center()
                        .child(icon(&icons::CIRCLE_CHECK, 20.0).color(ui.p.mint)),
                )
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(text("Inbox is clear").font(ui.ty.card_title()).color(ui.p.text))
                        .child(
                            text("No reports are waiting on you right now.")
                                .font(ui.ty.caption())
                                .color(ui.text2())
                                .wrap(),
                        ),
                )
                .child(
                    button(ui, "Open", ButtonKind::Secondary, |s, tx| {
                        s.open_inbox();
                        tx.haptic(Haptic::Selection);
                    }),
                ),
        ));
    }

    let inbox_value = if needs > 0 {
        format!("{needs} need{} action", if needs == 1 { "s" } else { "" })
    } else {
        format!("{} open", s.open_count())
    };
    let unread = s.unread_count();
    let notif_value = if unread > 0 {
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

    let tile_inbox = quick_tile(
        ui,
        &icons::INBOX,
        "Inbox",
        &inbox_value,
        ui.accent_text(),
        |s, tx| {
            s.open_inbox();
            tx.haptic(Haptic::Selection);
        },
    );
    let tile_notifications = quick_tile(
        ui,
        &icons::BELL,
        "Notifications",
        &notif_value,
        ui.p.pink,
        |s, tx| {
            s.open_notifications();
            tx.haptic(Haptic::Selection);
        },
    );
    let tile_programs = quick_tile(
        ui,
        &icons::LAYOUT_GRID,
        "Programs",
        &format!(
            "{} program{}",
            s.programs.len(),
            if s.programs.len() == 1 { "" } else { "s" }
        ),
        ui.p.mint,
        |s, tx| {
            s.open_tab(Tab::Programs);
            tx.haptic(Haptic::Selection);
        },
    );
    let tile_balance = quick_tile(
        ui,
        &icons::WALLET,
        "Balance",
        &balance_value,
        ui.p.warning,
        |s, tx| {
            s.open_earnings();
            tx.haptic(Haptic::Selection);
        },
    );
    if ui.ty.scale > 1.15 {
        content = content.child(
            col()
                .w_full()
                .gap(S3)
                .child(tile_inbox)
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
                        .child(el().grow(1.0).min_w(0.0).child(tile_inbox))
                        .child(el().grow(1.0).min_w(0.0).child(tile_notifications)),
                )
                .child(
                    row()
                        .w_full()
                        .gap(S3)
                        .items_stretch()
                        .child(el().grow(1.0).min_w(0.0).child(tile_programs))
                        .child(el().grow(1.0).min_w(0.0).child(tile_balance)),
                ),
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
                Some(link_button(ui, "Inbox", |s, tx| {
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
                            &icons::CIRCLE_ALERT,
                            "Couldn't load reports",
                            &err.guidance(),
                            Some(button(ui, "Retry", ButtonKind::Primary, |s, tx| {
                                s.start_sync();
                                tx.haptic(Haptic::Selection);
                            })),
                        ),
                    )
                } else {
                    card(
                        ui,
                        empty_state(
                            ui,
                            &icons::INBOX,
                            "No reports yet",
                            "Reports you submit will appear here with their latest state.",
                            None,
                        ),
                    )
                })
            } else {
                None
            })
            .children(recent.iter().map(|r| report_card(ui, r))),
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
                } else {
                    card(
                        ui,
                        row()
                            .w_full()
                            .center_y()
                            .gap(S3)
                            .child(icon(&icons::BELL, 18.0).color(ui.text3()))
                            .child(
                                text("No notifications yet")
                                    .font(ui.ty.body_small())
                                    .color(ui.text2())
                                    .grow(1.0),
                            ),
                    )
                }
            } else {
                list_card(
                    ui,
                    latest_notifications
                        .iter()
                        .map(|n| notification_row(ui, n, s.is_notification_unread(n)))
                        .collect(),
                )
            }),
    );

    let mut programs: Vec<ProgramSummary> = s.programs.clone();
    programs.sort_by(|a, b| {
        b.bookmarked
            .cmp(&a.bookmarked)
            .then_with(|| a.display_name().to_lowercase().cmp(&b.display_name().to_lowercase()))
    });
    programs.truncate(2);
    content = content.child(
        col()
            .w_full()
            .gap(S3)
            .child(section_header(
                ui,
                "Programs",
                Some(link_button(ui, "Browse all", |s, tx| {
                    s.open_tab(Tab::Programs);
                    tx.haptic(Haptic::Selection);
                })),
            ))
            .children(if programs.is_empty() {
                Some(if s.syncing {
                    card(ui, loading_state(ui, "Loading programs…"))
                } else {
                    card(
                        ui,
                        row()
                            .w_full()
                            .center_y()
                            .gap(S3)
                            .child(icon(&icons::LAYOUT_GRID, 18.0).color(ui.text3()))
                            .child(
                                text("Programs you can submit to will appear here.")
                                    .font(ui.ty.body_small())
                                    .color(ui.text2())
                                    .grow(1.0)
                                    .wrap(),
                            ),
                    )
                })
            } else {
                None
            })
            .children(programs.iter().map(|p| program_card(ui, p))),
    );

    content = content.child(
        col()
            .w_full()
            .items_center()
            .gap(S1)
            .pt(S2)
            .child(
                text("Independent, unofficial client. Not affiliated with HackerOne.")
                    .font(ui.ty.caption())
                    .color(ui.text3())
                    .align(Align::Center)
                    .wrap(),
            )
            .child(
                text(if s.last_sync.is_some() {
                    format!("Last sync: {}", format_relative_epoch(s.last_sync))
                } else {
                    "Not synced yet".to_string()
                })
                .font(ui.ty.mono_small())
                .color(ui.text3()),
            ),
    );

    let mut main = col().w_full().h_full().fill(ui.p.bg).child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, content, insets, S6))
        .child(tab_bar(ui, s, insets))
}
