use std::sync::Arc;

use rune::{El, Haptic, col, row, text};

use crate::state::{ProgramFilter, ProgramSort, Sheet, State};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, card, chip_tab_key, empty_state, error_state, link_button,
    loading_state, notifications_button, scroll_body, tab_bar, text_field, top_bar,
};

use super::common::{program_card, status_banners};

pub fn programs(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(
        ui,
        insets,
        "Programs",
        false,
        Some(
            notifications_button(ui, s.unread_count()),
        ),
    );

    let list = s.filtered_program_indices();
    let query = s.program_query.text.trim().to_string();
    let has_filters = !query.is_empty()
        || s.program_filter != ProgramFilter::All
        || s.program_sort != ProgramSort::Name;

    let mut content = col()
        .w_full()
        .gap(S3)
        .child(text_field(
            ui,
            &s.program_query,
            "Search programs",
            None,
            |s: &mut State| &mut s.program_query,
        ))
        .child(
            row()
                .w_full()
                .gap(S2)
                .flex_wrap()
                .center_y()
                .child(chip_tab_key(
                    ui,
                    "program-filter-all",
                    "All",
                    s.program_filter == ProgramFilter::All,
                    |s, tx| {
                        s.program_filter = ProgramFilter::All;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(chip_tab_key(
                    ui,
                    "program-filter-bounties",
                    "Bounties",
                    s.program_filter == ProgramFilter::Bounties,
                    |s, tx| {
                        s.program_filter = ProgramFilter::Bounties;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(chip_tab_key(
                    ui,
                    "program-filter-bookmarked",
                    "Bookmarked",
                    s.program_filter == ProgramFilter::Bookmarked,
                    |s, tx| {
                        s.program_filter = ProgramFilter::Bookmarked;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(chip_tab_key(
                    ui,
                    "program-filter-gateway",
                    "Gateway",
                    s.program_filter == ProgramFilter::Gateway,
                    |s, tx| {
                        s.program_filter = ProgramFilter::Gateway;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(chip_tab_key(
                    ui,
                    "program-filter-open-scope",
                    "Open scope",
                    s.program_filter == ProgramFilter::OpenScope,
                    |s, tx| {
                        s.program_filter = ProgramFilter::OpenScope;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(chip_tab_key(
                    ui,
                    "program-filter-fast",
                    "Fast payouts",
                    s.program_filter == ProgramFilter::FastPayouts,
                    |s, tx| {
                        s.program_filter = ProgramFilter::FastPayouts;
                        tx.haptic(Haptic::Selection);
                    },
                )),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .gap(S2)
                .child(
                    text(format!(
                        "{} program{}",
                        list.len(),
                        if list.len() == 1 { "" } else { "s" }
                    ))
                    .font(ui.ty.caption())
                    .color(ui.text2())
                    .grow(1.0)
                    .min_w(0.0)
                    .truncate(),
                )
                .child(link_button(ui, "Sort", |s, tx| {
                    s.sheet = Some(Sheet::ProgramSort);
                    tx.haptic(Haptic::Selection);
                }))
                .children(has_filters.then(|| {
                    link_button(ui, "Clear", |s, tx| {
                        s.program_query = rune::TextEdit::new("");
                        s.program_filter = ProgramFilter::All;
                        s.program_sort = ProgramSort::Name;
                        tx.instant();
                        tx.haptic(Haptic::Selection);
                    })
                })),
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
                    "No programs yet",
                    "Programs will appear here after a sync.",
                    Some(button(ui, "Refresh", ButtonKind::Secondary, |s, tx| {
                        s.start_sync();
                        tx.haptic(Haptic::Selection);
                    })),
                ));
            }
        } else if has_filters {
            content = content.child(empty_state(
                ui,
                "Nothing matches",
                "Try another search or filter.",
                Some(button(ui, "Clear filters", ButtonKind::Secondary, |s, tx| {
                    s.program_query = rune::TextEdit::new("");
                    s.program_filter = ProgramFilter::All;
                    s.program_sort = ProgramSort::Name;
                    tx.instant();
                    tx.haptic(Haptic::Selection);
                })),
            ));
        } else {
            content = content.child(empty_state(
                ui,
                "No programs yet",
                "Programs will appear here after a sync.",
                Some(button(ui, "Refresh", ButtonKind::Secondary, |s, tx| {
                    s.start_sync();
                    tx.haptic(Haptic::Selection);
                })),
            ));
        }
    } else {
        let indices = Arc::new(list);
        let key_indices = indices.clone();
        let build_indices = indices.clone();
        let ui_copy = *ui;
        let rows = col()
            .key("programs-rows")
            .w_full()
            .gap(S3)
            .growth(rune::GrowthSpec::default())
            .virtual_rows_key_with(
                indices.len(),
                148.0,
                move |s: &State, i, emit| emit(&s.programs[key_indices[i]].handle),
                move |s: &State, i| program_card(&ui_copy, s, &s.programs[build_indices[i]]),
            );
        content = content.child(rows);
    }

    let mut main = col().w_full().h_full().child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, s, content, insets, S6))
        .child(tab_bar(ui, s, insets))
}
