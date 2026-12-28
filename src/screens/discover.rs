use std::sync::Arc;

use rune::{Color, El, Haptic, col, row, text};

use crate::models::*;
use crate::state::{HacktivityFilter, HacktivitySort, ProgramTab, SearchTab, Sheet, State};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, card, card_tap, chip_tab, chip_tab_key, empty_state, error_state,
    info_row, link_button, loading_state, markdown_blocks, scroll_body, section_label, status_pill,
    tag_pill, text_field, top_bar,
};

use super::common::{
    bounty_pill, hacktivity_program_logo, hacktivity_reporter_avatar, program_card, program_logo,
    report_card, severity_pill, status_banners,
};

pub fn search(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(ui, insets, "Search", true, None);
    let query = s.search_query.text.trim().to_string();

    let mut content = col()
        .w_full()
        .gap(S3)
        .child(text_field(
            ui,
            &s.search_query,
            "Search",
            None,
            |s: &mut State| &mut s.search_query,
        ))
        .child(
            row()
                .w_full()
                .gap(S2)
                .flex_wrap()
                .center_y()
                .child(chip_tab(ui, "Reports", s.search_tab == SearchTab::Reports, |s, tx| {
                    s.search_tab = SearchTab::Reports;
                    tx.haptic(Haptic::Selection);
                }))
                .child(chip_tab(ui, "Programs", s.search_tab == SearchTab::Programs, |s, tx| {
                    s.search_tab = SearchTab::Programs;
                    tx.haptic(Haptic::Selection);
                }))
                .child(chip_tab(ui, "Scopes", s.search_tab == SearchTab::Scopes, |s, tx| {
                    s.search_tab = SearchTab::Scopes;
                    tx.haptic(Haptic::Selection);
                })),
        );

    if query.is_empty() {
        content = content.child(card(
            ui,
            empty_state(ui, "Start typing", "Reports, programs, and scopes.", None),
        ));
    } else {
        match s.search_tab {
            SearchTab::Reports => {
                let results = s.search_report_indices(&query);
                if results.is_empty() {
                    content = content.child(card(
                        ui,
                        empty_state(ui, "No matching reports", "Try another query.", None),
                    ));
                } else {
                    content = content.child(
                        text(format!("{} report{}", results.len(), if results.len() == 1 { "" } else { "s" }))
                            .font(ui.ty.caption())
                            .color(ui.text3()),
                    );
                    let indices = Arc::new(results);
                    let key_indices = indices.clone();
                    let build_indices = indices.clone();
                    let ui_copy = *ui;
                    let rows = col()
                        .key("search-report-rows")
                        .w_full()
                        .gap(S3)
                        .growth(rune::GrowthSpec::default())
                        .virtual_rows_key_with(
                            indices.len(),
                            148.0,
                            move |s: &State, i, emit| emit(&s.reports[key_indices[i]].id),
                            move |s: &State, i| report_card(&ui_copy, s, &s.reports[build_indices[i]]),
                        );
                    content = content.child(rows);
                }
            }
            SearchTab::Programs => {
                let results = s.search_program_indices(&query);
                if results.is_empty() {
                    content = content.child(card(
                        ui,
                        empty_state(ui, "No matching programs", "Try another query.", None),
                    ));
                } else {
                    content = content.child(
                        text(format!("{} program{}", results.len(), if results.len() == 1 { "" } else { "s" }))
                            .font(ui.ty.caption())
                            .color(ui.text3()),
                    );
                    let indices = Arc::new(results);
                    let key_indices = indices.clone();
                    let build_indices = indices.clone();
                    let ui_copy = *ui;
                    let rows = col()
                        .key("search-program-rows")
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
            }
            SearchTab::Scopes => {
                let results = s.search_scopes(&query);
                if results.is_empty() {
                    content = content.child(card(
                        ui,
                        empty_state(ui, "No matching scopes", "Open a program to load its scope.", None),
                    ));
                } else {
                    content = content.child(
                        text(format!("{} scope{}", results.len(), if results.len() == 1 { "" } else { "s" }))
                            .font(ui.ty.caption())
                            .color(ui.text3()),
                    );
                    for (handle, scope) in &results {
                        let h = handle.clone();
                        let mut body = col()
                            .w_full()
                            .gap(S2)
                            .child(
                                text(format!("@{}", handle))
                                    .font(ui.ty.caption_medium())
                                    .color(ui.accent_text())
                                    .truncate(),
                            )
                            .child(
                                text(scope.asset_identifier.clone())
                                    .font(ui.ty.mono())
                                    .color(ui.p.text)
                                    .wrap()
                                    .selectable(true),
                            )
                            .child(
                                row()
                                    .w_full()
                                    .gap(S2)
                                    .flex_wrap()
                                    .center_y()
                                    .child(tag_pill(ui, &scope.type_label()))
                                    .children(scope.eligible_for_bounty.then(|| status_pill(ui, "Bounty", ui.p.mint)))
                                    .children(scope.eligible_for_submission.then(|| status_pill(ui, "Submission", ui.accent_text())))
                                    .child(tag_pill(ui, &format!("Max {}", scope.max_severity_label()))),
                            );
                        if let Some(instruction) = &scope.instruction {
                            if !instruction.trim().is_empty() {
                                body = body.child(
                                    text(instruction.clone())
                                        .font(ui.ty.caption())
                                        .color(ui.text2())
                                        .wrap()
                                        .max_lines(3),
                                );
                            }
                        }
                        let scope_key = if scope.id.trim().is_empty() {
                            crate::ui::slug(&scope.asset_identifier)
                        } else {
                            scope.id.clone()
                        };
                        content = content.child(
                            card_tap(
                                ui,
                                format!("Open {} scope {}", handle, scope.asset_identifier),
                                move |s, tx| {
                                    s.open_program_tab(&h, ProgramTab::Scope);
                                    tx.haptic(Haptic::Selection);
                                },
                                body,
                            )
                            .key(format!("scope-{}-{scope_key}", crate::ui::slug(handle))),
                        );
                    }
                }
            }
        }
    }

    let mut main = col().w_full().h_full().child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, s, content, insets, insets.bottom + S6))
}

fn invitation_color(ui: &Ui, state: &str) -> Color {
    match state.to_ascii_lowercase().as_str() {
        "accepted" => ui.p.mint,
        "rejected" | "declined" | "cancelled" | "canceled" | "expired" => ui.text3(),
        _ => ui.p.warning,
    }
}

pub fn invitations(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(ui, insets, "Invitations", true, None);

    let mut content = col().w_full().gap(S3);
    if s.invitations.is_empty() {
        if s.syncing {
            content = content.child(card(ui, loading_state(ui, "Loading…")));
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
            content = content.child(card(
                ui,
                empty_state(ui, "No invitations", "Private program invitations will appear here.", None),
            ));
        }
    } else {
        for inv in &s.invitations {
            let color = invitation_color(ui, &inv.state);
            let mut header = row()
                .w_full()
                .center_y()
                .gap(S2);
            if let Some(handle) = &inv.program_handle {
                if let Some(p) = s.program_by_handle(handle) {
                    header = header.child(program_logo(ui, s, p, 32.0));
                }
            }
            header = header
                .child(
                    text(inv.program_label())
                        .font(ui.ty.card_title())
                        .color(ui.p.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .wrap(),
                )
                .child(status_pill(ui, &title_case(&inv.state.replace('_', " ")), color));
            let mut body = col().w_full().gap(S2).child(header);
            if let Some(source) = &inv.source {
                body = body.child(
                    text(title_case(&source.replace('_', " ")))
                        .font(ui.ty.caption())
                        .color(ui.text3()),
                );
            }
            if let Some(message) = &inv.message {
                if !message.trim().is_empty() {
                    body = body.child(
                        text(message.clone())
                            .font(ui.ty.body_small())
                            .color(ui.text2())
                            .wrap()
                            .selectable(true),
                    );
                }
            }
            if let Some(expires) = &inv.expires_at {
                body = body.child(info_row(ui, "Expires", &format_date(Some(expires))));
            }
            if let Some(accepted) = &inv.accepted_at {
                body = body.child(info_row(ui, "Accepted", &format_date(Some(accepted))));
            }
            if let Some(terms) = &inv.terms_accepted_at {
                body = body.child(info_row(ui, "Terms accepted", &format_date(Some(terms))));
            }
            if let Some(handle) = &inv.program_handle {
                let h = handle.clone();
                body = body.child(button(ui, "Open program", ButtonKind::Secondary, move |s, tx| {
                    s.open_program(&h);
                    tx.haptic(Haptic::Selection);
                }));
            }
            content = content.child(card(ui, body));
        }
    }

    let mut main = col().w_full().h_full().child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, s, content, insets, insets.bottom + S6))
}

fn hacktivity_url(url: &str) -> Option<String> {
    let candidate = if url.starts_with("http://") || url.starts_with("https://") {
        url.to_string()
    } else if url.starts_with('/') {
        format!("https://hackerone.com{url}")
    } else {
        format!("https://hackerone.com/{url}")
    };
    let parsed = url::Url::parse(&candidate).ok()?;
    if parsed.scheme() == "https" && parsed.host_str() == Some("hackerone.com") {
        Some(candidate)
    } else {
        None
    }
}

fn hacktivity_card(ui: &Ui, s: &State, item: &HacktivityItem) -> El {
    let id = item.id.clone();
    let mut pills = row().w_full().gap(S2).flex_wrap().center_y();
    if let Some(sev) = severity_pill(ui, item.severity_rating.as_deref()) {
        pills = pills.child(sev);
    }
    if let Some(amount) = item.total_awarded_amount {
        if amount > 0.0 {
            pills = pills.child(bounty_pill(ui, amount, Some("USD")));
        }
    }
    for cve in item.cve_ids.iter().take(2) {
        pills = pills.child(tag_pill(ui, cve));
    }
    if let Some(cwe) = &item.cwe {
        if !cwe.trim().is_empty() {
            pills = pills.child(tag_pill(ui, cwe));
        }
    }
    let mut body = col()
        .w_full()
        .gap(S2)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(S2)
                .child(hacktivity_program_logo(ui, s, item, 28.0))
                .child(
                    text(item.program_label_ref())
                        .font(ui.ty.caption_medium())
                        .color(ui.accent_text())
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .child(
                    text(relative_time(item.activity_at()))
                        .font(ui.ty.caption())
                        .color(ui.text3()),
                ),
        )
        .child(
            text(item.title.clone())
                .font(ui.ty.card_title())
                .color(ui.p.text)
                .wrap()
                .max_lines(3),
        )
        .child(pills);
    if let Some(summary) = &item.summary {
        if !summary.trim().is_empty() {
            body = body.child(
                text(summary.clone())
                    .font(ui.ty.caption())
                    .color(ui.text2())
                    .wrap()
                    .max_lines(2),
            );
        }
    }
    let mut meta: Vec<String> = Vec::new();
    if let Some(reporter) = &item.reporter_name {
        if !reporter.trim().is_empty() {
            meta.push(reporter.clone());
        }
    }
    if let Some(votes) = item.votes {
        meta.push(format!("{votes} vote{}", if votes == 1 { "" } else { "s" }));
    }
    if !meta.is_empty() {
        body = body.child(
            text(meta.join(" · "))
                .font(ui.ty.caption())
                .color(ui.text2())
                .truncate(),
        );
    }
    card_tap(
        ui,
        format!("Open hacktivity {}", item.title),
        move |s, tx| {
            s.open_hacktivity_item(&id);
            tx.haptic(Haptic::Selection);
        },
        body,
    )
    .key(format!("hacktivity-{}", item.id))
}

pub fn hacktivity(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(
        ui,
        insets,
        "Hacktivity",
        !s.stack.is_empty(),
        Some(link_button(ui, "Sort", |s, tx| {
            s.sheet = Some(Sheet::HacktivitySort);
            tx.haptic(Haptic::Selection);
        })),
    );

    let list = s.filtered_hacktivity_indices();
    let query = s.hacktivity_query.text.trim().to_string();
    let has_filters = !query.is_empty()
        || s.hacktivity_filter != HacktivityFilter::All
        || s.hacktivity_sort != HacktivitySort::Newest;

    let mut content = col()
        .w_full()
        .gap(S3)
        .child(text_field(
            ui,
            &s.hacktivity_query,
            "Search hacktivity",
            None,
            |s: &mut State| &mut s.hacktivity_query,
        ))
        .child(
            row()
                .w_full()
                .gap(S2)
                .flex_wrap()
                .center_y()
                .child(chip_tab_key(
                    ui,
                    "hacktivity-filter-all",
                    "All",
                    s.hacktivity_filter == HacktivityFilter::All,
                    |s, tx| {
                        s.hacktivity_filter = HacktivityFilter::All;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(chip_tab_key(
                    ui,
                    "hacktivity-filter-bounties",
                    "Bounties",
                    s.hacktivity_filter == HacktivityFilter::Bounties,
                    |s, tx| {
                        s.hacktivity_filter = HacktivityFilter::Bounties;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(chip_tab_key(
                    ui,
                    "hacktivity-filter-critical",
                    "Critical",
                    s.hacktivity_filter == HacktivityFilter::Critical,
                    |s, tx| {
                        s.hacktivity_filter = HacktivityFilter::Critical;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(chip_tab_key(
                    ui,
                    "hacktivity-filter-high",
                    "High",
                    s.hacktivity_filter == HacktivityFilter::High,
                    |s, tx| {
                        s.hacktivity_filter = HacktivityFilter::High;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(chip_tab_key(
                    ui,
                    "hacktivity-filter-medium",
                    "Medium",
                    s.hacktivity_filter == HacktivityFilter::Medium,
                    |s, tx| {
                        s.hacktivity_filter = HacktivityFilter::Medium;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(chip_tab_key(
                    ui,
                    "hacktivity-filter-low",
                    "Low",
                    s.hacktivity_filter == HacktivityFilter::Low,
                    |s, tx| {
                        s.hacktivity_filter = HacktivityFilter::Low;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(chip_tab_key(
                    ui,
                    "hacktivity-filter-cve",
                    "CVE",
                    s.hacktivity_filter == HacktivityFilter::Cve,
                    |s, tx| {
                        s.hacktivity_filter = HacktivityFilter::Cve;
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
                        "{} disclosure{} · {}",
                        list.len(),
                        if list.len() == 1 { "" } else { "s" },
                        s.hacktivity_sort.label()
                    ))
                    .font(ui.ty.caption())
                    .color(ui.text2())
                    .grow(1.0)
                    .min_w(0.0)
                    .truncate(),
                )
                .children(has_filters.then(|| {
                    link_button(ui, "Clear", |s, tx| {
                        s.hacktivity_query = rune::TextEdit::new("");
                        s.hacktivity_filter = HacktivityFilter::All;
                        s.hacktivity_sort = HacktivitySort::Newest;
                        tx.instant();
                        tx.haptic(Haptic::Selection);
                    })
                })),
        );

    if list.is_empty() {
        if s.hacktivity.is_empty() {
            if s.syncing {
                content = content.child(card(ui, loading_state(ui, "Loading hacktivity…")));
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
                content = content.child(card(
                    ui,
                    empty_state(ui, "No hacktivity", "Public disclosures will appear here.", None),
                ));
            }
        } else {
            content = content.child(card(
                ui,
                empty_state(
                    ui,
                    "Nothing matches",
                    "Try another search or filter.",
                    Some(button(ui, "Clear filters", ButtonKind::Secondary, |s, tx| {
                        s.hacktivity_query = rune::TextEdit::new("");
                        s.hacktivity_filter = HacktivityFilter::All;
                        s.hacktivity_sort = HacktivitySort::Newest;
                        tx.instant();
                        tx.haptic(Haptic::Selection);
                    })),
                ),
            ));
        }
    } else {
        let indices = Arc::new(list);
        let key_indices = indices.clone();
        let build_indices = indices.clone();
        let ui_copy = *ui;
        let rows = col()
            .key("hacktivity-rows")
            .w_full()
            .gap(S3)
            .growth(rune::GrowthSpec::default())
            .virtual_rows_key_with(
                indices.len(),
                168.0,
                move |s: &State, i, emit| emit(&s.hacktivity[key_indices[i]].id),
                move |s: &State, i| hacktivity_card(&ui_copy, s, &s.hacktivity[build_indices[i]]),
            );
        content = content.child(rows);
    }

    let mut main = col().w_full().h_full().child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, s, content, insets, insets.bottom + S6))
        .child(crate::ui::tab_bar(ui, s, insets))
}

pub fn hacktivity_detail(s: &State, ui: &Ui, insets: Insets, id: &str) -> El {
    let top = top_bar(ui, insets, "Hacktivity", true, None);
    let mut content = col().w_full().gap(S4);
    let Some(item) = s.hacktivity_by_id(id) else {
        content = content.child(card(
            ui,
            empty_state(ui, "Disclosure not found", "It may have been removed.", None),
        ));
        let mut main = col().w_full().h_full().child(top);
        if let Some(b) = status_banners(s, ui) {
            main = main.child(b);
        }
        return main.child(scroll_body(ui, s, content, insets, insets.bottom + S6));
    };

    let mut header = col()
        .w_full()
        .gap(S3)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(S3)
                .child(hacktivity_program_logo(ui, s, item, 44.0))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(item.program_label_ref())
                                .font(ui.ty.card_title())
                                .color(ui.p.text)
                                .wrap(),
                        )
                        .children(item.program_handle.as_ref().map(|handle| {
                            text(format!("@{handle}"))
                                .font(ui.ty.mono_small())
                                .color(ui.text3())
                                .truncate()
                        })),
                ),
        )
        .child(
            text(item.title.clone())
                .font(ui.ty.title())
                .color(ui.p.text)
                .wrap(),
        );
    let mut pills = row().w_full().gap(S2).flex_wrap().center_y();
    if let Some(sev) = severity_pill(ui, item.severity_rating.as_deref()) {
        pills = pills.child(sev);
    }
    if let Some(amount) = item.total_awarded_amount {
        if amount > 0.0 {
            pills = pills.child(bounty_pill(ui, amount, Some("USD")));
        }
    }
    for cve in &item.cve_ids {
        pills = pills.child(tag_pill(ui, cve));
    }
    if let Some(cwe) = &item.cwe {
        if !cwe.trim().is_empty() {
            pills = pills.child(tag_pill(ui, cwe));
        }
    }
    if let Some(votes) = item.votes {
        pills = pills.child(tag_pill(ui, &format!("{votes} vote{}", if votes == 1 { "" } else { "s" })));
    }
    header = header.child(pills);
    content = content.child(card(ui, header));

    if let Some(summary) = &item.summary {
        if !summary.trim().is_empty() {
            content = content.child(card(
                ui,
                col()
                    .w_full()
                    .gap(S3)
                    .child(section_label(ui, "Summary"))
                    .child(markdown_blocks(ui, summary)),
            ));
        }
    }

    let mut details = col().w_full().gap(S2);
    if let Some(reporter) = &item.reporter_name {
        if !reporter.trim().is_empty() {
            details = details.child(
                row()
                    .w_full()
                    .center_y()
                    .gap(S2)
                    .child(hacktivity_reporter_avatar(ui, s, item, 28.0))
                    .child(
                        text(reporter.clone())
                            .font(ui.ty.card_title())
                            .color(ui.p.text)
                            .grow(1.0)
                            .min_w(0.0)
                            .truncate(),
                    ),
            );
        }
    }
    if let Some(substate) = &item.substate {
        if !substate.trim().is_empty() {
            details = details.child(info_row(ui, "Substate", &title_case(&substate.replace(['_', '-'], " "))));
        }
    }
    if let Some(disclosed) = &item.disclosed_at {
        details = details.child(info_row(ui, "Disclosed", &format_date(Some(disclosed))));
    }
    if let Some(submitted) = &item.submitted_at {
        details = details.child(info_row(ui, "Submitted", &format_date(Some(submitted))));
    }
    if let Some(activity) = &item.latest_disclosable_activity_at {
        details = details.child(info_row(ui, "Latest activity", &format_date(Some(activity))));
    }
    if let Some(action) = &item.latest_disclosable_action {
        if !action.trim().is_empty() {
            details = details.child(info_row(ui, "Latest action", action));
        }
    }
    if let Some(votes) = item.votes {
        details = details.child(info_row(ui, "Votes", &votes.to_string()));
    }
    if let Some(amount) = item.total_awarded_amount {
        if amount > 0.0 {
            details = details.child(info_row(ui, "Bounty", &format_money(amount, "USD")));
        }
    }
    if !item.cve_ids.is_empty() {
        details = details.child(info_row(ui, "CVE IDs", &item.cve_ids.join(", ")));
    }
    if let Some(cwe) = &item.cwe {
        if !cwe.trim().is_empty() {
            details = details.child(info_row(ui, "CWE", cwe));
        }
    }
    details = details.child(info_row(ui, "Report ID", &format!("#{}", item.id)));
    content = content.child(card(ui, details));

    let mut actions = row().w_full().gap(S2).flex_wrap().center_y();
    if let Some(handle) = &item.program_handle {
        if !handle.trim().is_empty() {
            let h = handle.clone();
            actions = actions.child(button(ui, "Open program", ButtonKind::Secondary, move |s, tx| {
                s.open_program(&h);
                tx.haptic(Haptic::Selection);
            }));
        }
    }
    let link = item
        .url
        .as_deref()
        .and_then(hacktivity_url)
        .unwrap_or_else(|| format!("https://hackerone.com/reports/{}", item.id));
    let link_open = link.clone();
    actions = actions.child(button(ui, "Open on HackerOne", ButtonKind::Secondary, move |s, tx| {
        s.open_external(tx, &link_open);
        tx.haptic(Haptic::Selection);
    }));
    let link_copy = link.clone();
    actions = actions.child(button(ui, "Copy link", ButtonKind::Ghost, move |s, tx| {
        s.copy_text(tx, &link_copy, "Report link");
        tx.haptic(Haptic::Selection);
    }));
    content = content.child(actions);

    let mut main = col().w_full().h_full().child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, s, content, insets, insets.bottom + S6))
}

fn intent_color(ui: &Ui, state: &str) -> Color {
    match state {
        "ready_to_submit" => ui.p.mint,
        "pending" => ui.p.warning,
        "submitted" => ui.accent_text(),
        _ => ui.text3(),
    }
}

pub fn intents(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(ui, insets, "Report intents", true, None);

    let mut content = col().w_full().gap(S3);
    if s.intents.is_empty() {
        if s.syncing {
            content = content.child(card(ui, loading_state(ui, "Loading…")));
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
            content = content.child(card(
                ui,
                empty_state(ui, "No report intents", "Structured drafts will appear here.", None),
            ));
        }
    } else {
        for intent in &s.intents {
            let resolved = s.programs.iter().find(|p| {
                intent
                    .program_id
                    .as_deref()
                    .map(|id| id == p.id)
                    .unwrap_or(false)
                    || intent
                        .program_handle
                        .as_deref()
                        .map(|h| h == p.handle)
                        .unwrap_or(false)
            });
            let program_handle = intent
                .program_handle
                .clone()
                .or_else(|| resolved.map(|p| p.handle.clone()));
            let program_name = intent
                .program_name
                .clone()
                .or_else(|| resolved.map(|p| p.display_name()));
            let color = intent_color(ui, &intent.state);
            let mut body = col()
                .w_full()
                .gap(S2)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .gap(S2)
                        .child(
                            text(intent.title.clone())
                                .font(ui.ty.card_title())
                                .color(ui.p.text)
                                .grow(1.0)
                                .min_w(0.0)
                                .wrap(),
                        )
                        .child(status_pill(ui, &intent.state_label(), color)),
                );
            if let Some(program) = program_name.clone().or_else(|| program_handle.clone()) {
                body = body.child(
                    text(program)
                        .font(ui.ty.caption_medium())
                        .color(ui.accent_text())
                        .truncate(),
                );
            }
            if !intent.description.trim().is_empty() {
                body = body.child(markdown_blocks(ui, &intent.description));
            }
            let mut flags = row().w_full().gap(S2).flex_wrap().center_y();
            if intent.has_failing_jobs {
                flags = flags.child(status_pill(ui, "Failing jobs", ui.danger_text()));
            }
            if intent.has_canceled_jobs {
                flags = flags.child(status_pill(ui, "Canceled jobs", ui.p.warning));
            }
            if intent.has_failing_jobs || intent.has_canceled_jobs {
                body = body.child(flags);
            }
            if !intent.job_status_by_type.is_empty() {
                let mut jobs = col().w_full().gap(S2).child(section_label(ui, "Jobs"));
                for (kind, status) in &intent.job_status_by_type {
                    jobs = jobs.child(info_row(ui, &title_case(&kind.replace('_', " ")), &title_case(status)));
                }
                body = body.child(jobs);
            }
            if !intent.metadata.is_empty() {
                let mut meta = col().w_full().gap(S2).child(section_label(ui, "Metadata"));
                for (key, value) in &intent.metadata {
                    meta = meta.child(info_row(ui, &title_case(&key.replace('_', " ")), value));
                }
                body = body.child(meta);
            }
            let mut actions = row().w_full().gap(S2).flex_wrap().center_y();
            if let Some(report_id) = &intent.report_id {
                let id = report_id.clone();
                actions = actions.child(button(ui, "Open report", ButtonKind::Secondary, move |s, tx| {
                    s.open_report(&id);
                    tx.haptic(Haptic::Selection);
                }));
            }
            if let Some(handle) = &program_handle {
                let h = handle.clone();
                actions = actions.child(button(ui, "Open program", ButtonKind::Ghost, move |s, tx| {
                    s.open_program(&h);
                    tx.haptic(Haptic::Selection);
                }));
            }
            body = body.child(actions);
            content = content.child(card(ui, body));
        }
    }

    let mut main = col().w_full().h_full().child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, s, content, insets, insets.bottom + S6))
}
