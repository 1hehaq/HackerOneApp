use rune::{El, Haptic, col, row, text};

use crate::state::{InboxFilter, Sheet, State};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, card, chip_tab, empty_state, error_state, link_button, loading_state,
    notifications_button, refresh_button, scroll_body, tab_bar, text_field, top_bar,
};

use super::common::{report_card, status_banners};

pub fn inbox(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(
        ui,
        insets,
        "Inbox",
        false,
        Some(
            row()
                .gap(0.0)
                .child(refresh_button(ui))
                .child(notifications_button(ui, s.unread_count())),
        ),
    );

    let list = s.filtered_reports();
    let needs = s.needs_action_count();
    let list_needs = list.iter().filter(|r| r.needs_action()).count();
    let query = s.inbox_query.text.trim().to_string();

    let mut content = col()
        .w_full()
        .gap(S3)
        .child(text_field(
            ui,
            &s.inbox_query,
            "Search reports",
            None,
            |s: &mut State| &mut s.inbox_query,
        ))
        .child(
            row()
                .w_full()
                .gap(S2)
                .center_y()
                .child(
                    row()
                        .gap(S2)
                        .center_y()
                        .flex_wrap()
                        .grow(1.0)
                        .min_w(0.0)
                        .child(chip_tab(ui, "All", s.inbox_filter == InboxFilter::All, |s, tx| {
                            s.inbox_filter = InboxFilter::All;
                            tx.haptic(Haptic::Selection);
                        }))
                        .child(crate::ui::chip_tab_key(
                            ui,
                            "inbox-needs-action",
                            &if needs > 0 {
                                format!("Needs action {needs}")
                            } else {
                                "Needs action".to_string()
                            },
                            s.inbox_filter == InboxFilter::NeedsAction,
                            |s, tx| {
                                s.inbox_filter = InboxFilter::NeedsAction;
                                tx.haptic(Haptic::Selection);
                            },
                        ))
                        .child(chip_tab(ui, "Resolved", s.inbox_filter == InboxFilter::Resolved, |s, tx| {
                            s.inbox_filter = InboxFilter::Resolved;
                            tx.haptic(Haptic::Selection);
                        })),
                )
                .child(link_button(ui, "Sort", |s, tx| {
                    s.sheet = Some(Sheet::Sort);
                    tx.haptic(Haptic::Selection);
                })),
        );

    if !list.is_empty() {
        content = content.child(
            text(format!(
                "{} report{} · {} need action",
                list.len(),
                if list.len() == 1 { "" } else { "s" },
                list_needs
            ))
            .font(ui.ty.caption())
            .color(ui.text3()),
        );
    }

    if list.is_empty() {
        if s.reports.is_empty() {
            if s.syncing {
                content = content.child(card(ui, loading_state(ui, "Loading reports…")));
            } else if let Some(err) = &s.sync_error {
                content = content.child(card(
                    ui,
                    error_state(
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
                content = content.child(empty_state(
                    ui,
                    "No reports yet",
                    "Your reports will appear here.",
                    Some(button(ui, "Refresh", ButtonKind::Secondary, |s, tx| {
                        s.start_sync();
                        tx.haptic(Haptic::Selection);
                    })),
                ));
            }
        } else if !query.is_empty() || s.inbox_filter != InboxFilter::All {
            content = content.child(empty_state(
                ui,
                "Nothing matches",
                "Try another search or filter.",
                Some(button(ui, "Clear filters", ButtonKind::Secondary, |s, tx| {
                    s.inbox_query = rune::TextEdit::new("");
                    s.inbox_filter = InboxFilter::All;
                    tx.instant();
                    tx.haptic(Haptic::Selection);
                })),
            ));
        } else {
            content = content.child(empty_state(
                ui,
                "No reports yet",
                "Your reports will appear here.",
                Some(button(ui, "Refresh", ButtonKind::Secondary, |s, tx| {
                    s.start_sync();
                    tx.haptic(Haptic::Selection);
                })),
            ));
        }
    } else {
        for r in &list {
            content = content.child(report_card(ui, r));
        }
    }

    let mut main = col().w_full().h_full().child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, content, insets, S6))
        .child(tab_bar(ui, s, insets))
}
