use rune::{El, Haptic, col, row, text};

use crate::icons;
use crate::state::{ProgramFilter, State};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, card, chip_tab, empty_state, error_state, loading_state,
    notifications_button, refresh_button, scroll_body, tab_bar, text_field, top_bar,
};

use super::common::{program_card, status_banners};

pub fn programs(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(
        ui,
        insets,
        "Programs",
        false,
        Some(
            row()
                .gap(0.0)
                .child(refresh_button(ui))
                .child(notifications_button(ui, s.unread_count())),
        ),
    );

    let list = s.filtered_programs();
    let query = s.program_query.text.trim().to_string();
    let bounties = list.iter().filter(|p| p.offers_bounties).count();

    let mut content = col()
        .w_full()
        .gap(S3)
        .child(text_field(
            ui,
            &s.program_query,
            "Search programs or handles",
            Some(&icons::SEARCH),
            |s: &mut State| &mut s.program_query,
        ))
        .child(
            row()
                .w_full()
                .gap(S2)
                .flex_wrap()
                .center_y()
                .child(chip_tab(ui, "All", s.program_filter == ProgramFilter::All, |s, tx| {
                    s.program_filter = ProgramFilter::All;
                    tx.haptic(Haptic::Selection);
                }))
                .child(chip_tab(ui, "Bounties", s.program_filter == ProgramFilter::Bounties, |s, tx| {
                    s.program_filter = ProgramFilter::Bounties;
                    tx.haptic(Haptic::Selection);
                }))
                .child(chip_tab(ui, "Bookmarked", s.program_filter == ProgramFilter::Bookmarked, |s, tx| {
                    s.program_filter = ProgramFilter::Bookmarked;
                    tx.haptic(Haptic::Selection);
                }))
                .child(chip_tab(ui, "Gateway", s.program_filter == ProgramFilter::Gateway, |s, tx| {
                    s.program_filter = ProgramFilter::Gateway;
                    tx.haptic(Haptic::Selection);
                })),
        )
        .child(
            text(format!(
                "{} program{} · {} offer bounties",
                list.len(),
                if list.len() == 1 { "" } else { "s" },
                bounties
            ))
            .font(ui.ty.caption())
            .color(ui.text2()),
        );

    if list.is_empty() {
        if s.programs.is_empty() {
            if s.syncing {
                content = content.child(card(ui, loading_state(ui, "Loading programs…")));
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
                    &icons::LAYOUT_GRID,
                    "No programs yet",
                    "Programs you can submit to will appear here after a sync.",
                    Some(button(ui, "Refresh", ButtonKind::Secondary, |s, tx| {
                        s.start_sync();
                        tx.haptic(Haptic::Selection);
                    })),
                ));
            }
        } else if !query.is_empty() || s.program_filter != ProgramFilter::All {
            content = content.child(empty_state(
                ui,
                &icons::SEARCH,
                "No matching programs",
                "Try a different search or clear the filters.",
                Some(button(ui, "Clear filters", ButtonKind::Secondary, |s, tx| {
                    s.program_query = rune::TextEdit::new("");
                    s.program_filter = ProgramFilter::All;
                    tx.instant();
                    tx.haptic(Haptic::Selection);
                })),
            ));
        } else {
            content = content.child(empty_state(
                ui,
                &icons::LAYOUT_GRID,
                "No programs yet",
                "Programs you can submit to will appear here after a sync.",
                Some(button(ui, "Refresh", ButtonKind::Secondary, |s, tx| {
                    s.start_sync();
                    tx.haptic(Haptic::Selection);
                })),
            ));
        }
    } else {
        for p in &list {
            content = content.child(program_card(ui, p));
        }
    }

    let mut main = col().w_full().h_full().fill(ui.p.bg).child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, content, insets, S6))
        .child(tab_bar(ui, s, insets))
}
