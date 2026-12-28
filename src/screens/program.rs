use rune::{El, Haptic, col, el, icon, row, text};

use crate::icons;
use crate::models::*;
use crate::state::{ProgramTab, ScopeFilter, Sheet, State};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, button_icon, card, chip_tab, detail_block, divider, empty_state,
    error_state, icon_button, info_row, loading_state, markdown_blocks, scroll_body, section_header,
    section_label, status_pill, tag_pill, top_bar,
};

use super::common::{meta_item, status_banners};
use super::report::attachment_row;

fn scope_key(s: &StructuredScope) -> String {
    if !s.id.is_empty() {
        s.id.clone()
    } else {
        format!("{}:{}", s.asset_type, s.asset_identifier)
    }
}

fn scope_card(ui: &Ui, scope: &StructuredScope) -> El {
    let mut body = col()
        .w_full()
        .gap(S2)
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
                    .font(ui.ty.body_small())
                    .color(ui.text2())
                    .wrap()
                    .selectable(true),
            );
        }
    }
    if let Some(v) = &scope.confidentiality_requirement {
        body = body.child(info_row(ui, "Confidentiality", &title_case(v)));
    }
    if let Some(v) = &scope.integrity_requirement {
        body = body.child(info_row(ui, "Integrity", &title_case(v)));
    }
    if let Some(v) = &scope.availability_requirement {
        body = body.child(info_row(ui, "Availability", &title_case(v)));
    }
    if let Some(v) = &scope.reference {
        if !v.trim().is_empty() {
            body = body.child(info_row(ui, "Reference", v));
        }
    }
    card(ui, body)
}

fn bounty_amount_label(row: &BountyRow, severity: &str, currency: &str) -> Option<String> {
    let amount = row.amount_for(severity);
    let min = row.minimum_for(severity);
    match (min, amount) {
        (Some(lo), Some(hi)) if row.use_range && lo != hi => {
            Some(format!("{} – {}", format_money(lo, currency), format_money(hi, currency)))
        }
        (_, Some(hi)) => Some(format_money(hi, currency)),
        (Some(lo), None) => Some(format!("from {}", format_money(lo, currency))),
        _ => None,
    }
}

fn bounty_table_card(ui: &Ui, table: &BountyTable, currency: &str) -> El {
    let mut body = col()
        .w_full()
        .gap(S3)
        .child(section_label(ui, "Bounty table"));
    if let Some(desc) = &table.description {
        if !desc.trim().is_empty() {
            body = body.child(
                text(desc.clone())
                    .font(ui.ty.body_small())
                    .color(ui.text2())
                    .wrap(),
            );
        }
    }
    for (i, brow) in table.rows.iter().enumerate() {
        if i > 0 {
            body = body.child(divider(ui));
        }
        let mut rb = col()
            .w_full()
            .gap(S2)
            .child(
                row()
                    .w_full()
                    .center_y()
                    .gap(S2)
                    .child(
                        text(brow.name.clone())
                            .font(ui.ty.card_title())
                            .color(ui.p.text)
                            .grow(1.0)
                            .min_w(0.0)
                            .wrap(),
                    )
                    .children(brow.default.then(|| status_pill(ui, "Default", ui.accent_text()))),
            );
        if let Some(asset) = &brow.asset_identifier {
            if !asset.trim().is_empty() {
                rb = rb.child(
                    text(asset.clone())
                        .font(ui.ty.mono_small())
                        .color(ui.text3())
                        .wrap()
                        .selectable(true),
                );
            }
        }
        if let Some(desc) = &brow.description {
            if !desc.trim().is_empty() {
                rb = rb.child(
                    text(desc.clone())
                        .font(ui.ty.caption())
                        .color(ui.text2())
                        .wrap(),
                );
            }
        }
        for sev in ["critical", "high", "medium", "low"] {
            if let Some(amount) = bounty_amount_label(brow, sev, currency) {
                rb = rb.child(info_row(ui, &severity_label(sev), &amount));
            }
        }
        body = body.child(rb);
    }
    if let Some(updated) = &table.updated_at {
        body = body.child(
            text(format!("Updated {}", format_date(Some(updated))))
                .font(ui.ty.caption())
                .color(ui.text3()),
        );
    }
    card(ui, body)
}

pub fn program(s: &State, ui: &Ui, insets: Insets, handle: &str) -> El {
    let handle_owned = handle.to_string();
    let top = top_bar(
        ui,
        insets,
        format!("@{handle}"),
        true,
        Some(icon_button(ui, &icons::ELLIPSIS, "Program actions", move |s, tx| {
            s.sheet = Some(Sheet::ProgramActions(handle_owned.clone()));
            tx.haptic(Haptic::Selection);
        })),
    );

    let detail = s.program_details.get(handle);
    let extras = s.program_extras.get(handle);
    let summary = detail.map(|d| &d.summary).or_else(|| s.program_by_handle(handle));
    let loading = s.program_loading.contains(handle);
    let error = s.program_errors.get(handle);
    let stale = s.program_detail_stale(handle);

    let mut content = col().w_full().gap(S4);

    if let Some(p) = summary {
        let mut tags = row().w_full().gap(S2).flex_wrap().center_y();
        if !p.is_open() {
            tags = tags.child(status_pill(ui, "Paused", ui.p.warning));
        }
        for tag in p.tags() {
            tags = tags.child(tag_pill(ui, &tag));
        }
        if p.bookmarked {
            tags = tags.child(status_pill(ui, "Bookmarked", ui.accent_text()));
        }
        let mut meta = row().w_full().gap(S3).flex_wrap().center_y();
        if let Some(n) = p.number_of_reports_for_user {
            meta = meta.child(meta_item(
                ui,
                &icons::FILE_TEXT,
                &format!("{n} report{}", if n == 1 { "" } else { "s" }),
            ));
        }
        if let Some(n) = p.number_of_valid_reports_for_user {
            meta = meta.child(meta_item(ui, &icons::BADGE_CHECK, &format!("{n} valid")));
        }
        if let Some(amount) = p.bounty_earned_for_user {
            meta = meta.child(meta_item(
                ui,
                &icons::DOLLAR_SIGN,
                &format_money(amount, p.currency.as_deref().unwrap_or("USD")),
            ));
        }
        if let Some(started) = &p.started_accepting_at {
            meta = meta.child(meta_item(ui, &icons::CALENDAR, &format!("Since {}", format_date(Some(started)))));
        }
        content = content.child(
            col()
                .w_full()
                .gap(S3)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .gap(S3)
                        .child(
                            el()
                                .size(48.0, 48.0)
                                .radius(R_LG)
                                .fill(ui.p.surface2)
                                .center()
                                .child(
                                    text(p.initials())
                                        .font(ui.ty.card_title())
                                        .color(ui.p.text),
                                ),
                        )
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(2.0)
                                .child(
                                    text(p.display_name())
                                        .font(ui.ty.title())
                                        .color(ui.p.text)
                                        .wrap(),
                                )
                                .child(
                                    text(format!("@{}", p.handle))
                                        .font(ui.ty.mono_small())
                                        .color(ui.text3())
                                        .truncate(),
                                ),
                        ),
                )
                .child(tags)
                .child(meta),
        );
    }

    if let Some(d) = detail {
        let mut tabs = row().w_full().gap(S2).flex_wrap().center_y();
        tabs = tabs
            .child(chip_tab(ui, "Overview", s.program_tab == ProgramTab::Overview, |s, tx| {
                s.program_tab = ProgramTab::Overview;
                tx.haptic(Haptic::Selection);
            }))
            .child(chip_tab(ui, "Scope", s.program_tab == ProgramTab::Scope, |s, tx| {
                s.program_tab = ProgramTab::Scope;
                tx.haptic(Haptic::Selection);
            }))
            .child(chip_tab(ui, "Rewards", s.program_tab == ProgramTab::Rewards, |s, tx| {
                s.program_tab = ProgramTab::Rewards;
                tx.haptic(Haptic::Selection);
            }))
            .child(chip_tab(ui, "Policy", s.program_tab == ProgramTab::Policy, |s, tx| {
                s.program_tab = ProgramTab::Policy;
                tx.haptic(Haptic::Selection);
            }))
            .child(crate::ui::chip_tab_key(
                ui,
                "program-updates",
                &format!("Updates {}", extras.map(|e| e.updates.len()).unwrap_or(0)),
                s.program_tab == ProgramTab::Updates,
                |s, tx| {
                    s.program_tab = ProgramTab::Updates;
                    tx.haptic(Haptic::Selection);
                },
            ))
            .child(crate::ui::chip_tab_key(
                ui,
                "program-weaknesses",
                &format!("Weaknesses {}", extras.map(|e| e.weaknesses.len()).unwrap_or(0)),
                s.program_tab == ProgramTab::Weaknesses,
                |s, tx| {
                    s.program_tab = ProgramTab::Weaknesses;
                    tx.haptic(Haptic::Selection);
                },
            ))
            .child(crate::ui::chip_tab_key(
                ui,
                "program-fields",
                &format!("Fields {}", extras.map(|e| e.custom_fields.len()).unwrap_or(0)),
                s.program_tab == ProgramTab::CustomFields,
                |s, tx| {
                    s.program_tab = ProgramTab::CustomFields;
                    tx.haptic(Haptic::Selection);
                },
            ));
        content = content.child(tabs);

        let needs_extras = matches!(
            s.program_tab,
            ProgramTab::Scope
                | ProgramTab::Rewards
                | ProgramTab::Policy
                | ProgramTab::Updates
                | ProgramTab::Weaknesses
                | ProgramTab::CustomFields
        );
        let extras_ready = extras.map(|e| e.loaded && e.error.is_none()).unwrap_or(false);

        match s.program_tab {
            ProgramTab::Overview => {
                let intro = d
                    .introduction
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| d.summary.policy.clone().filter(|s| !s.trim().is_empty()));
                let mut overview = col()
                    .w_full()
                    .gap(S3)
                    .child(section_label(ui, "About"));
                if let Some(intro) = intro {
                    overview = overview.child(markdown_blocks(ui, &intro));
                } else {
                    overview = overview.child(
                        text("No introduction provided.")
                            .font(ui.ty.body_small())
                            .color(ui.text2()),
                    );
                }
                if let Some(decl) = &d.disclosure_declaration {
                    if !decl.trim().is_empty() {
                        overview = overview.child(detail_block(ui, "Disclosure", decl));
                    }
                }
                content = content.child(card(ui, overview));

                if !d.platform_standards_exclusions.is_empty() {
                    let mut ex = col()
                        .w_full()
                        .gap(S2)
                        .child(section_label(ui, "Platform standard exclusions"));
                    for item in &d.platform_standards_exclusions {
                        ex = ex.child(
                            row()
                                .w_full()
                                .gap(S2)
                                .items_start()
                                .child(el().size(5.0, 5.0).radius(R_PILL).fill(ui.p.warning).mt(8.0))
                                .child(
                                    text(item.clone())
                                        .font(ui.ty.body_small())
                                        .color(ui.text2())
                                        .grow(1.0)
                                        .min_w(0.0)
                                        .wrap(),
                                ),
                        );
                    }
                    content = content.child(card(ui, ex));
                }
                if !d.exemplary_standards_exclusions.is_empty() {
                    let mut ex = col()
                        .w_full()
                        .gap(S2)
                        .child(section_label(ui, "Exemplary standard exclusions"));
                    for item in &d.exemplary_standards_exclusions {
                        ex = ex.child(
                            row()
                                .w_full()
                                .gap(S2)
                                .items_start()
                                .child(el().size(5.0, 5.0).radius(R_PILL).fill(ui.p.warning).mt(8.0))
                                .child(
                                    text(item.clone())
                                        .font(ui.ty.body_small())
                                        .color(ui.text2())
                                        .grow(1.0)
                                        .min_w(0.0)
                                        .wrap(),
                                ),
                        );
                    }
                    content = content.child(card(ui, ex));
                }

                let mut facts = col().w_full().gap(S2);
                facts = facts.child(info_row(ui, "Submission state", &state_label(d.summary.submission_state.as_deref().unwrap_or(""))));
                facts = facts.child(info_row(ui, "Triage", if d.summary.triage_active.unwrap_or(false) { "Active" } else { "Not active" }));
                facts = facts.child(info_row(ui, "Offers bounties", if d.summary.offers_bounties { "Yes" } else { "No" }));
                facts = facts.child(info_row(ui, "Currency", &d.summary.currency.as_deref().unwrap_or("USD").to_uppercase()));
                facts = facts.child(info_row(ui, "Bounty splitting", if d.summary.allows_bounty_splitting { "Allowed" } else { "Not allowed" }));
                facts = facts.child(info_row(ui, "Fast payments", if d.summary.fast_payments { "Yes" } else { "No" }));
                facts = facts.child(info_row(ui, "Open scope", if d.summary.open_scope { "Yes" } else { "No" }));
                facts = facts.child(info_row(
                    ui,
                    "Critical submissions",
                    if d.critical_submissions_enabled { "Accepted" } else { "Not accepted" },
                ));
                facts = facts.child(info_row(ui, "Gold standard safe harbor", if d.summary.gold_standard_safe_harbor { "Yes" } else { "No" }));
                facts = facts.child(info_row(ui, "AI safe harbor", if d.summary.ai_safe_harbor { "Yes" } else { "No" }));
                if let Some(email) = &d.contact_email {
                    facts = facts.child(info_row(ui, "Contact", email));
                }
                if d.credentials_available {
                    facts = facts.child(info_row(ui, "Credentials", "Available"));
                }
                content = content.child(card(ui, facts));

                if let Some(creds) = &d.credential_instructions {
                    if !creds.trim().is_empty() {
                        content = content.child(card(
                            ui,
                            col()
                                .w_full()
                                .gap(S2)
                                .child(section_label(ui, "Credential instructions"))
                                .child(
                                    text(creds.clone())
                                        .font(ui.ty.body_small())
                                        .color(ui.text2())
                                        .wrap()
                                        .selectable(true),
                                ),
                        ));
                    }
                }

                let req = &d.submission_requirements;
                let elig = &d.submission_eligibility;
                let has_req = req.signal_requirement.is_some()
                    || req.asset_required
                    || req.weakness_required
                    || !req.severity_calculation_methods.is_empty()
                    || elig.identity_verification_needed
                    || elig.subject_to_signal_requirement
                    || elig.remaining_trial_reports.is_some()
                    || elig.trial_reports_exhausted_reason.is_some();
                if has_req {
                    let mut r = col()
                        .w_full()
                        .gap(S2)
                        .child(section_label(ui, "Submission requirements"));
                    if let Some(sig) = req.signal_requirement {
                        r = r.child(info_row(ui, "Signal requirement", &format!("{sig:.1}")));
                    }
                    if req.asset_required {
                        r = r.child(info_row(ui, "Asset", "Required"));
                    }
                    if req.weakness_required {
                        r = r.child(info_row(ui, "Weakness", "Required"));
                    }
                    if !req.severity_calculation_methods.is_empty() {
                        r = r.child(info_row(ui, "Severity methods", &req.severity_calculation_methods.join(", ")));
                    }
                    if elig.identity_verification_needed {
                        r = r.child(info_row(ui, "Identity verification", "Required"));
                    }
                    if elig.subject_to_signal_requirement {
                        r = r.child(info_row(ui, "Signal requirement", "Applies"));
                    }
                    if let Some(n) = elig.remaining_trial_reports {
                        r = r.child(info_row(ui, "Trial reports left", &n.to_string()));
                    }
                    if let Some(reason) = &elig.trial_reports_exhausted_reason {
                        r = r.child(info_row(ui, "Trial reports", reason));
                    }
                    content = content.child(card(ui, r));
                }

                if !d.attachments.is_empty() {
                    content = content.child(
                        col()
                            .w_full()
                            .gap(S2)
                            .child(section_label(ui, "Program attachments"))
                            .children(d.attachments.iter().map(|a| {
                                let h = handle.to_string();
                                attachment_row(ui, a, stale, move |s, tx| {
                                    s.reload_program(&h);
                                    tx.instant();
                                })
                            })),
                    );
                }

                let h_link = handle.to_string();
                let h_copy = handle.to_string();
                content = content.child(
                    row()
                        .w_full()
                        .gap(S2)
                        .child(
                            button_icon(ui, &icons::EXTERNAL_LINK, "Open on HackerOne", ButtonKind::Secondary, move |s, tx| {
                                s.open_external(tx, &format!("https://hackerone.com/{h_link}"));
                                tx.haptic(Haptic::Selection);
                            })
                            .grow(1.0),
                        )
                        .child(
                            button_icon(ui, &icons::COPY, "Copy handle", ButtonKind::Ghost, move |s, tx| {
                                s.copy_text(tx, &h_copy, "Program handle");
                                tx.haptic(Haptic::Selection);
                            })
                            .grow(1.0),
                        ),
                );
            }
            _ if needs_extras && !extras_ready => {
                if let Some(e) = extras {
                    if let Some(err) = &e.error {
                        let h = handle.to_string();
                        content = content.child(card(
                            ui,
                            error_state(
                                ui,
                                "Couldn't load program details",
                                err,
                                "Scope, rewards, policy, updates, weaknesses, and custom fields are fetched separately.",
                                Some(button(ui, "Retry", ButtonKind::Primary, move |s, tx| {
                                    s.start_program_extras(&h);
                                    tx.haptic(Haptic::Selection);
                                })),
                            ),
                        ));
                    } else {
                        content = content.child(card(ui, loading_state(ui, "Loading program details…")));
                    }
                } else {
                    content = content.child(card(ui, loading_state(ui, "Loading program details…")));
                }
            }
            ProgramTab::Scope => {
                let mut scopes: Vec<StructuredScope> = Vec::new();
                for sc in d.structured_scopes.iter().chain(
                    extras
                        .map(|e| e.structured_scopes.iter())
                        .into_iter()
                        .flatten(),
                ) {
                    let key = scope_key(sc);
                    if !scopes.iter().any(|x| scope_key(x) == key) {
                        scopes.push(sc.clone());
                    }
                }
                let filtered: Vec<StructuredScope> = scopes
                    .into_iter()
                    .filter(|sc| match s.scope_filter {
                        ScopeFilter::All => true,
                        ScopeFilter::Bounty => sc.eligible_for_bounty,
                        ScopeFilter::Submission => sc.eligible_for_submission,
                    })
                    .collect();
                content = content.child(
                    row()
                        .w_full()
                        .gap(S2)
                        .flex_wrap()
                        .center_y()
                        .child(chip_tab(ui, "All", s.scope_filter == ScopeFilter::All, |s, tx| {
                            s.scope_filter = ScopeFilter::All;
                            tx.haptic(Haptic::Selection);
                        }))
                        .child(chip_tab(ui, "Bounty", s.scope_filter == ScopeFilter::Bounty, |s, tx| {
                            s.scope_filter = ScopeFilter::Bounty;
                            tx.haptic(Haptic::Selection);
                        }))
                        .child(chip_tab(ui, "Submission", s.scope_filter == ScopeFilter::Submission, |s, tx| {
                            s.scope_filter = ScopeFilter::Submission;
                            tx.haptic(Haptic::Selection);
                        })),
                );
                if filtered.is_empty() {
                    content = content.child(card(
                        ui,
                        empty_state(
                            ui,
                            &icons::TARGET,
                            "No structured scopes",
                            "No assets match this filter, or the program has not published structured scopes.",
                            None,
                        ),
                    ));
                } else {
                    for sc in &filtered {
                        content = content.child(scope_card(ui, sc));
                    }
                }
                if let Some(e) = extras {
                    if !e.scope_exclusions.is_empty() {
                        content = content.child(section_header(
                            ui,
                            &format!("Out of scope ({})", e.scope_exclusions.len()),
                            None,
                        ));
                        for ex in &e.scope_exclusions {
                            content = content.child(card(
                                ui,
                                col()
                                    .w_full()
                                    .gap(S2)
                                    .child(
                                        text(ex.category.clone())
                                            .font(ui.ty.card_title())
                                            .color(ui.p.text)
                                            .wrap(),
                                    )
                                    .child(
                                        text(ex.details.clone())
                                            .font(ui.ty.body_small())
                                            .color(ui.text2())
                                            .wrap()
                                            .selectable(true),
                                    ),
                            ));
                        }
                    }
                }
            }
            ProgramTab::Rewards => {
                let currency = d.summary.currency.as_deref().unwrap_or("USD").to_uppercase();
                let mut facts = col().w_full().gap(S2);
                facts = facts.child(info_row(ui, "Offers bounties", if d.summary.offers_bounties { "Yes" } else { "No" }));
                facts = facts.child(info_row(ui, "Currency", &currency));
                facts = facts.child(info_row(ui, "Bounty splitting", if d.summary.allows_bounty_splitting { "Allowed" } else { "Not allowed" }));
                facts = facts.child(info_row(ui, "Fast payments", if d.summary.fast_payments { "Yes" } else { "No" }));
                content = content.child(card(ui, facts));
                if let Some(table) = extras.and_then(|e| e.bounty_table.as_ref()) {
                    content = content.child(bounty_table_card(ui, table, &currency));
                } else {
                    content = content.child(card(
                        ui,
                        empty_state(
                            ui,
                            &icons::DOLLAR_SIGN,
                            "No bounty table",
                            "This program has not published a structured reward table, or does not offer bounties.",
                            None,
                        ),
                    ));
                }
            }
            ProgramTab::Policy => {
                let pv = extras.and_then(|e| {
                    e.policy_versions.iter().max_by_key(|p| {
                        parse_timestamp(p.created_at.as_deref().unwrap_or("")).unwrap_or(0)
                    })
                });
                if let Some(pv) = pv {
                    let mut body = col()
                        .w_full()
                        .gap(S3)
                        .child(section_label(ui, "Policy"));
                    if let Some(intro) = &pv.introduction {
                        if !intro.trim().is_empty() {
                            body = body.child(
                                text(intro.clone())
                                    .font(ui.ty.body_small())
                                    .color(ui.text2())
                                    .wrap()
                                    .selectable(true),
                            );
                        }
                    }
                    if !pv.policy.trim().is_empty() {
                        body = body.child(markdown_blocks(ui, &pv.policy));
                    }
                    let mut flags = row().w_full().gap(S2).flex_wrap().center_y();
                    if pv.has_open_scope {
                        flags = flags.child(tag_pill(ui, "Open scope"));
                    }
                    if pv.pays_within_one_month {
                        flags = flags.child(tag_pill(ui, "Pays within one month"));
                    }
                    if pv.protected_by_gold_standard_safe_harbor {
                        flags = flags.child(tag_pill(ui, "Gold standard safe harbor"));
                    }
                    if pv.protected_by_ai_safe_harbor {
                        flags = flags.child(tag_pill(ui, "AI safe harbor"));
                    }
                    body = body.child(flags);
                    if let Some(decl) = &pv.disclosure_declaration {
                        if !decl.trim().is_empty() {
                            body = body.child(detail_block(ui, "Disclosure declaration", decl));
                        }
                    }
                    if let Some(created) = &pv.created_at {
                        body = body.child(
                            text(format!("Policy version {}", format_date(Some(created))))
                                .font(ui.ty.caption())
                                .color(ui.text3()),
                        );
                    }
                    content = content.child(card(ui, body));
                } else if let Some(policy) = &d.summary.policy {
                    if !policy.trim().is_empty() {
                        content = content.child(card(
                            ui,
                            col()
                                .w_full()
                                .gap(S2)
                                .child(section_label(ui, "Policy"))
                                .child(
                                    text(policy.clone())
                                        .font(ui.ty.body_small())
                                        .color(ui.p.text)
                                        .wrap()
                                        .selectable(true),
                                ),
                        ));
                    } else {
                        content = content.child(card(
                            ui,
                            empty_state(
                                ui,
                                &icons::BOOK_OPEN,
                                "No policy available",
                                "This program has not published a policy through the API.",
                                None,
                            ),
                        ));
                    }
                } else {
                    content = content.child(card(
                        ui,
                        empty_state(
                            ui,
                            &icons::BOOK_OPEN,
                            "No policy available",
                            "This program has not published a policy through the API.",
                            None,
                        ),
                    ));
                }
            }
            ProgramTab::Updates => {
                let updates = extras.map(|e| e.updates.as_slice()).unwrap_or(&[]);
                if updates.is_empty() {
                    content = content.child(card(
                        ui,
                        empty_state(
                            ui,
                            &icons::NEWSPAPER,
                            "No program updates",
                            "Updates published by this program will appear here.",
                            None,
                        ),
                    ));
                } else {
                    for u in updates {
                        content = content.child(card(
                            ui,
                            col()
                                .w_full()
                                .gap(S2)
                                .child(
                                    row()
                                        .w_full()
                                        .center_y()
                                        .gap(S2)
                                        .child(
                                            text(u.title.clone())
                                                .font(ui.ty.card_title())
                                                .color(ui.p.text)
                                                .grow(1.0)
                                                .min_w(0.0)
                                                .wrap(),
                                        )
                                        .child(
                                            text(relative_time(u.created_at.as_deref()))
                                                .font(ui.ty.caption())
                                                .color(ui.text3()),
                                        ),
                                )
                                .child(markdown_blocks(ui, &u.message)),
                        ));
                    }
                }
            }
            ProgramTab::Weaknesses => {
                let weaknesses = extras.map(|e| e.weaknesses.as_slice()).unwrap_or(&[]);
                if weaknesses.is_empty() {
                    content = content.child(card(
                        ui,
                        empty_state(
                            ui,
                            &icons::BUG,
                            "No weaknesses listed",
                            "Weaknesses accepted by this program will appear here.",
                            None,
                        ),
                    ));
                } else {
                    for w in weaknesses {
                        let mut body = col()
                            .w_full()
                            .gap(S2)
                            .child(
                                row()
                                    .w_full()
                                    .center_y()
                                    .gap(S2)
                                    .child(
                                        text(w.name.clone())
                                            .font(ui.ty.card_title())
                                            .color(ui.p.text)
                                            .grow(1.0)
                                            .min_w(0.0)
                                            .wrap(),
                                    )
                                    .children(w.external_id.as_ref().map(|id| tag_pill(ui, id))),
                            );
                        if let Some(desc) = &w.description {
                            if !desc.trim().is_empty() {
                                body = body.child(
                                    text(desc.clone())
                                        .font(ui.ty.body_small())
                                        .color(ui.text2())
                                        .wrap()
                                        .selectable(true),
                                );
                            }
                        }
                        content = content.child(card(ui, body));
                    }
                }
            }
            ProgramTab::CustomFields => {
                let fields = extras.map(|e| e.custom_fields.as_slice()).unwrap_or(&[]);
                if d.has_required_custom_fields {
                    content = content.child(card(
                        ui,
                        row()
                            .w_full()
                            .gap(S2)
                            .center_y()
                            .child(icon(&icons::INFO, 16.0).color(ui.p.info))
                            .child(
                                text("This program uses required custom fields when you submit a report.")
                                    .font(ui.ty.caption())
                                    .color(ui.text2())
                                    .grow(1.0)
                                    .wrap(),
                            ),
                    ));
                }
                if fields.is_empty() {
                    content = content.child(card(
                        ui,
                        empty_state(
                            ui,
                            &icons::CLIPBOARD_LIST,
                            "No custom fields",
                            if d.has_required_custom_fields {
                                "This program uses custom fields, but their definitions were not published through the API."
                            } else {
                                "This program does not require extra fields when submitting."
                            },
                            None,
                        ),
                    ));
                } else {
                    for f in fields {
                        let mut body = col()
                            .w_full()
                            .gap(S2)
                            .child(
                                row()
                                    .w_full()
                                    .center_y()
                                    .gap(S2)
                                    .child(
                                        text(f.label.clone())
                                            .font(ui.ty.card_title())
                                            .color(ui.p.text)
                                            .grow(1.0)
                                            .min_w(0.0)
                                            .wrap(),
                                    )
                                    .children(f.required.then(|| status_pill(ui, "Required", ui.p.warning)))
                                    .child(tag_pill(ui, &f.field_type)),
                            );
                        if let Some(helper) = &f.helper_text {
                            if !helper.trim().is_empty() {
                                body = body.child(
                                    text(helper.clone())
                                        .font(ui.ty.caption())
                                        .color(ui.text2())
                                        .wrap(),
                                );
                            }
                        }
                        if let Some(cb) = &f.checkbox_text {
                            if !cb.trim().is_empty() {
                                body = body.child(
                                    text(cb.clone())
                                        .font(ui.ty.caption())
                                        .color(ui.text2())
                                        .wrap(),
                                );
                            }
                        }
                        if !f.items.is_empty() {
                            let mut items = row().w_full().gap(S2).flex_wrap().center_y();
                            for item in &f.items {
                                items = items.child(tag_pill(ui, item));
                            }
                            body = body.child(items);
                        }
                        if let Some(err) = &f.error_message {
                            if !err.trim().is_empty() {
                                body = body.child(
                                    text(err.clone())
                                        .font(ui.ty.caption())
                                        .color(ui.danger_text())
                                        .wrap(),
                                );
                            }
                        }
                        content = content.child(card(ui, body));
                    }
                }
            }
        }
    } else if loading {
        content = content.child(card(ui, loading_state(ui, "Loading program…")));
    } else if let Some(err) = error {
        let h = handle.to_string();
        content = content.child(card(
            ui,
            error_state(
                ui,
                err.title(),
                &err.message,
                &err.guidance(),
                Some(button(ui, "Retry", ButtonKind::Primary, move |s, tx| {
                    s.start_program_detail(&h);
                    tx.haptic(Haptic::Selection);
                })),
            ),
        ));
    } else {
        let h = handle.to_string();
        content = content.child(card(
            ui,
            col()
                .w_full()
                .gap(S3)
                .child(
                    text("Program details aren't loaded yet.")
                        .font(ui.ty.body_small())
                        .color(ui.text2())
                        .wrap(),
                )
                .child(button(ui, "Load program", ButtonKind::Primary, move |s, tx| {
                    s.start_program_detail(&h);
                    tx.haptic(Haptic::Selection);
                })),
        ));
    }

    content = content.child(
        row()
            .w_full()
            .center_y()
            .gap(S2)
            .child(icon(&icons::INFO, 14.0).color(ui.text3()))
            .child(
                text("Program data from the HackerOne API. Always confirm current policy and scope on HackerOne before testing.")
                    .font(ui.ty.caption())
                    .color(ui.text3())
                    .grow(1.0)
                    .min_w(0.0)
                    .wrap(),
            ),
    );

    let mut main = col().w_full().h_full().fill(ui.p.bg).child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, content, insets, insets.bottom + S6))
}
