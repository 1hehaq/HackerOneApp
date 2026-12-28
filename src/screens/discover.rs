use rune::{Align, El, Haptic, col, icon, row, text};

use crate::icons;
use crate::models::*;
use crate::state::{ProgramTab, SearchTab, State};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, button_icon, card, card_tap, chip_tab, empty_state, error_state,
    info_row, loading_state, markdown_blocks, refresh_button, scroll_body, section_label,
    status_pill, tag_pill, text_field, top_bar,
};

use super::common::{bounty_pill, program_card, report_card, severity_pill, status_banners};

pub fn search(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(ui, insets, "Search", true, None);
    let query = s.search_query.text.trim().to_string();

    let mut content = col()
        .w_full()
        .gap(S3)
        .child(text_field(
            ui,
            &s.search_query,
            "Search reports, programs, scopes",
            Some(&icons::SEARCH),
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
            empty_state(
                ui,
                &icons::SEARCH,
                "Search your workspace",
                "Find reports by title, program, ID, weakness, or text; programs by name or handle; scopes by asset identifier.",
                None,
            ),
        ));
    } else {
        match s.search_tab {
            SearchTab::Reports => {
                let results = s.search_reports(&query);
                if results.is_empty() {
                    content = content.child(card(
                        ui,
                        empty_state(
                            ui,
                            &icons::FILE_SEARCH,
                            "No matching reports",
                            "Try a shorter query, a report ID, or a program name.",
                            None,
                        ),
                    ));
                } else {
                    content = content.child(
                        text(format!("{} report{}", results.len(), if results.len() == 1 { "" } else { "s" }))
                            .font(ui.ty.caption())
                            .color(ui.text2()),
                    );
                    for r in &results {
                        content = content.child(report_card(ui, r));
                    }
                }
            }
            SearchTab::Programs => {
                let results = s.search_programs(&query);
                if results.is_empty() {
                    content = content.child(card(
                        ui,
                        empty_state(
                            ui,
                            &icons::FILE_SEARCH,
                            "No matching programs",
                            "Try a program name or handle.",
                            None,
                        ),
                    ));
                } else {
                    content = content.child(
                        text(format!("{} program{}", results.len(), if results.len() == 1 { "" } else { "s" }))
                            .font(ui.ty.caption())
                            .color(ui.text2()),
                    );
                    for p in &results {
                        content = content.child(program_card(ui, p));
                    }
                }
            }
            SearchTab::Scopes => {
                let results = s.search_scopes(&query);
                if results.is_empty() {
                    content = content.child(card(
                        ui,
                        empty_state(
                            ui,
                            &icons::TARGET,
                            "No matching scopes",
                            "Scopes are searched from programs you've opened. Open a program to load its scope.",
                            None,
                        ),
                    ));
                } else {
                    content = content.child(
                        text(format!("{} scope{}", results.len(), if results.len() == 1 { "" } else { "s" }))
                            .font(ui.ty.caption())
                            .color(ui.text2()),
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

    content = content.child(
        text("Search runs locally on data already loaded on this device.")
            .font(ui.ty.caption())
            .color(ui.text3())
            .w_full()
            .align(Align::Center)
            .wrap(),
    );

    let mut main = col().w_full().h_full().fill(ui.p.bg).child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, content, insets, insets.bottom + S6))
}

fn invitation_color(ui: &Ui, state: &str) -> rune::Color {
    match state.to_ascii_lowercase().as_str() {
        "accepted" => ui.p.mint,
        "rejected" | "declined" | "cancelled" | "canceled" | "expired" => ui.text3(),
        _ => ui.p.warning,
    }
}

pub fn invitations(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(ui, insets, "Invitations", true, Some(refresh_button(ui)));

    let mut content = col().w_full().gap(S3);
    if s.invitations.is_empty() {
        if s.syncing {
            content = content.child(card(ui, loading_state(ui, "Loading invitations…")));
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
                empty_state(
                    ui,
                    &icons::MAIL,
                    "No open invitations",
                    "Open private program and pentest invitations will appear here when HackerOne sends them.",
                    None,
                ),
            ));
        }
    } else {
        content = content.child(
            text(format!(
                "{} invitation{}",
                s.invitations.len(),
                if s.invitations.len() == 1 { "" } else { "s" }
            ))
            .font(ui.ty.caption())
            .color(ui.text2()),
        );
        for inv in &s.invitations {
            let color = invitation_color(ui, &inv.state);
            let mut body = col()
                .w_full()
                .gap(S2)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .gap(S2)
                        .child(
                            text(inv.program_label())
                                .font(ui.ty.card_title())
                                .color(ui.p.text)
                                .grow(1.0)
                                .min_w(0.0)
                                .wrap(),
                        )
                        .child(status_pill(ui, &title_case(&inv.state.replace('_', " ")), color)),
                );
            if let Some(source) = &inv.source {
                body = body.child(
                    text(format!("Source: {}", title_case(&source.replace('_', " "))))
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
                body = body.child(
                    button_icon(ui, &icons::LAYOUT_GRID, "Open program", ButtonKind::Secondary, move |s, tx| {
                        s.open_program(&h);
                        tx.haptic(Haptic::Selection);
                    }),
                );
            }
            content = content.child(card(ui, body));
        }
    }

    content = content.child(
        text("Invitations are read-only here. Accept or decline them on HackerOne.")
            .font(ui.ty.caption())
            .color(ui.text3())
            .w_full()
            .align(Align::Center)
            .wrap(),
    );

    let mut main = col().w_full().h_full().fill(ui.p.bg).child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, content, insets, insets.bottom + S6))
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

pub fn hacktivity(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(ui, insets, "Hacktivity", true, Some(refresh_button(ui)));

    let mut content = col().w_full().gap(S3);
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
                empty_state(
                    ui,
                    &icons::NEWSPAPER,
                    "No hacktivity yet",
                    "Recent public disclosures from HackerOne Hacktivity will appear here.",
                    None,
                ),
            ));
        }
    } else {
        content = content.child(
            text("Recent public disclosures from HackerOne Hacktivity.")
                .font(ui.ty.caption())
                .color(ui.text2()),
        );
        for item in s.hacktivity.iter().filter(|i| i.disclosed) {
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
                pills = pills.child(tag_pill(ui, cwe));
            }
            let mut body = col()
                .w_full()
                .gap(S2)
                .child(
                    text(
                        item.program_name
                            .clone()
                            .or_else(|| item.program_handle.clone())
                            .unwrap_or_else(|| "HackerOne".to_string()),
                    )
                    .font(ui.ty.caption_medium())
                    .color(ui.accent_text())
                    .truncate(),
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
                            .max_lines(4),
                    );
                }
            }
            let mut meta = row().w_full().gap(S3).flex_wrap().center_y();
            if let Some(reporter) = &item.reporter_name {
                meta = meta.child(
                    row()
                        .gap(4.0)
                        .center_y()
                        .child(icon(&icons::USER, 13.0).color(ui.text3()))
                        .child(text(reporter.clone()).font(ui.ty.caption()).color(ui.text2())),
                );
            }
            if let Some(date) = item.disclosed_at.as_deref().or(item.submitted_at.as_deref()) {
                meta = meta.child(
                    row()
                        .gap(4.0)
                        .center_y()
                        .child(icon(&icons::CALENDAR, 13.0).color(ui.text3()))
                        .child(
                            text(format_date(Some(date)))
                                .font(ui.ty.caption())
                                .color(ui.text2()),
                        ),
                );
            }
            if let Some(votes) = item.votes {
                meta = meta.child(
                    row()
                        .gap(4.0)
                        .center_y()
                        .child(icon(&icons::TRENDING_UP, 13.0).color(ui.text3()))
                        .child(
                            text(format!("{votes} vote{}", if votes == 1 { "" } else { "s" }))
                                .font(ui.ty.caption())
                                .color(ui.text2()),
                        ),
                );
            }
            body = body.child(meta);
            let link = item
                .url
                .as_deref()
                .and_then(hacktivity_url)
                .unwrap_or_else(|| format!("https://hackerone.com/reports/{}", item.id));
            body = body.child(
                button_icon(ui, &icons::EXTERNAL_LINK, "Open on HackerOne", ButtonKind::Secondary, move |s, tx| {
                    s.open_external(tx, &link);
                    tx.haptic(Haptic::Selection);
                }),
            );
            content = content.child(card(ui, body));
        }
    }

    let mut main = col().w_full().h_full().fill(ui.p.bg).child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, content, insets, insets.bottom + S6))
}

fn intent_color(ui: &Ui, state: &str) -> rune::Color {
    match state {
        "ready_to_submit" => ui.p.mint,
        "pending" => ui.p.warning,
        "submitted" => ui.accent_text(),
        _ => ui.text3(),
    }
}

pub fn intents(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(ui, insets, "Report intents", true, Some(refresh_button(ui)));

    let mut content = col().w_full().gap(S3);
    if s.intents.is_empty() {
        if s.syncing {
            content = content.child(card(ui, loading_state(ui, "Loading report intents…")));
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
                empty_state(
                    ui,
                    &icons::CLIPBOARD_LIST,
                    "No report intents",
                    "Structured report drafts from HackerOne Report Intents will appear here.",
                    None,
                ),
            ));
        }
    } else {
        content = content.child(
            text("Report intents are HackerOne's structured report drafts. This client is read-only; open HackerOne to continue an intent.")
                .font(ui.ty.caption())
                .color(ui.text2())
                .wrap(),
        );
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
                actions = actions.child(button_icon(
                    ui,
                    &icons::FILE_TEXT,
                    "Open report",
                    ButtonKind::Secondary,
                    move |s, tx| {
                        s.open_report(&id);
                        tx.haptic(Haptic::Selection);
                    },
                ));
            }
            if let Some(handle) = &program_handle {
                let h = handle.clone();
                actions = actions.child(button_icon(
                    ui,
                    &icons::LAYOUT_GRID,
                    "Open program",
                    ButtonKind::Ghost,
                    move |s, tx| {
                        s.open_program(&h);
                        tx.haptic(Haptic::Selection);
                    },
                ));
            }
            body = body.child(actions);
            content = content.child(card(ui, body));
        }
    }

    content = content.child(
        text("Report intents are read-only in HackerOne. Submitting or editing an intent requires HackerOne.")
            .font(ui.ty.caption())
            .color(ui.text3())
            .w_full()
            .align(Align::Center)
            .wrap(),
    );

    let mut main = col().w_full().h_full().fill(ui.p.bg).child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, content, insets, insets.bottom + S6))
}
