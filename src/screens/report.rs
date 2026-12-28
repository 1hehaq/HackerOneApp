use rune::{El, Haptic, Tx, col, el, icon, row, text};

use crate::icons;
use crate::models::*;
use crate::state::{ReportTab, Sheet, State, ToastKind};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, button, button_icon, card, chip_tab, detail_block, detail_markdown,
    empty_state, error_state, icon_badge, icon_button, info_row, list_card, loading_state,
    markdown_blocks, scroll_body, section_label, status_pill, tag_pill, top_bar,
};

use super::common::{
    bounty_pill, meta_item, report_state_pill, severity_pill, status_banners,
};

fn activity_visual(kind: &str) -> &'static rune::Icon {
    let k = kind.to_ascii_lowercase();
    if k.contains("comment") {
        &icons::MESSAGE_SQUARE
    } else if k.contains("bounty") {
        &icons::CIRCLE_DOLLAR_SIGN
    } else if k.contains("resolved") {
        &icons::CIRCLE_CHECK
    } else if k.contains("triaged") {
        &icons::ACTIVITY
    } else if k.contains("more-info") {
        &icons::CIRCLE_ALERT
    } else if k.contains("disclos") {
        &icons::EYE
    } else {
        &icons::CLOCK
    }
}

fn activity_color(ui: &Ui, kind: &str) -> rune::Color {
    let k = kind.to_ascii_lowercase();
    if k.contains("comment") {
        ui.accent_text()
    } else if k.contains("bounty") {
        ui.p.mint
    } else if k.contains("resolved") {
        ui.p.success
    } else if k.contains("triaged") {
        ui.accent_text()
    } else if k.contains("more-info") {
        ui.p.warning
    } else if k.contains("disclos") {
        ui.p.info
    } else {
        ui.text2()
    }
}

pub fn attachment_row(
    ui: &Ui,
    a: &Attachment,
    stale: bool,
    refresh: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let url = a.expiring_url.clone();
    let risky = a.is_risky();
    let name = a.file_name.clone();
    let key = if a.id.trim().is_empty() {
        crate::ui::slug(&name)
    } else {
        a.id.clone()
    };
    row()
        .w_full()
        .min_h(52.0)
        .px(S3)
        .py(S2)
        .gap(S3)
        .center_y()
        .fill(ui.p.surface2)
        .radius(R_MD)
        .hover_fill(ui.p.surface3)
        .press_fill(ui.p.surface3)
        .focusable(true)
        .role("button")
        .label(format!("Open attachment {name}"))
        .key(format!("attachment-{key}"))
        .on_press(move |s: &mut State, tx: &mut Tx| {
            if stale {
                refresh(s, tx);
                s.toast("Attachment link expired — refreshing", ToastKind::Info);
                tx.haptic(Haptic::Selection);
                return;
            }
            if url.trim().is_empty() {
                s.toast("Attachment link unavailable", ToastKind::Error);
                return;
            }
            if risky {
                s.sheet = Some(Sheet::AttachmentWarning(url.clone()));
            } else {
                s.open_external(tx, &url);
            }
            tx.haptic(Haptic::Selection);
        })
        .child(
            el()
                .size(36.0, 36.0)
                .radius(R_SM)
                .fill(ui.p.surface)
                .center()
                .child(icon(&icons::PAPERCLIP, 17.0).color(ui.accent_text())),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(1.0)
                .child(
                    text(a.file_name.clone())
                        .font(ui.ty.card_title())
                        .color(ui.p.text)
                        .truncate(),
                )
                .child(
                    text(format!("{} · {}", a.size_display(), a.content_type))
                        .font(ui.ty.caption())
                        .color(ui.text2())
                        .truncate(),
                ),
        )
        .child(icon(&icons::DOWNLOAD, 16.0).color(ui.text3()))
}

fn activity_card(ui: &Ui, a: &Activity, report_id: &str, stale: bool) -> El {
    let ic = activity_visual(&a.kind);
    let color = activity_color(ui, &a.kind);
    let mut body = col()
        .w_full()
        .gap(S2)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(S2)
                .child(icon_badge(ui, ic, color, ui.p.surface2))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.0)
                        .child(
                            text(a.actor_label())
                                .font(ui.ty.card_title())
                                .color(ui.p.text)
                                .truncate(),
                        )
                        .child(
                            row()
                                .gap(S2)
                                .center_y()
                                .child(text(a.kind_label()).font(ui.ty.label()).color(color))
                                .child(
                                    text(relative_time(a.created_at.as_deref()))
                                        .font(ui.ty.caption())
                                        .color(ui.text3()),
                                ),
                        ),
                )
                .children(a.internal.then(|| status_pill(ui, "Internal", ui.text3()))),
        );
    if let Some(msg) = &a.message {
        if !msg.trim().is_empty() {
            body = body.child(markdown_blocks(ui, msg));
        }
    }
    if !a.attachments.is_empty() {
        let rid = report_id.to_string();
        body = body.child(
            col()
                .w_full()
                .gap(S2)
                .children(a.attachments.iter().map(|att| {
                    let rid = rid.clone();
                    attachment_row(ui, att, stale, move |s, tx| {
                        s.reload_report(&rid);
                        tx.instant();
                    })
                })),
        );
    }
    card(ui, body).key(format!("activity-{}", a.id))
}

pub fn report(s: &State, ui: &Ui, insets: Insets, id: &str) -> El {
    let id_owned = id.to_string();
    let top = top_bar(
        ui,
        insets,
        format!("#{id}"),
        true,
        Some(icon_button(ui, &icons::ELLIPSIS, "Report actions", move |s, tx| {
            s.sheet = Some(Sheet::ReportActions(id_owned.clone()));
            tx.haptic(Haptic::Selection);
        })),
    );

    let summary = s.report_by_id(id);
    let detail = s.report_details.get(id);
    let loading = s.report_loading.contains(id);
    let error = s.report_errors.get(id);
    let stale = s.report_detail_stale(id);

    let mut content = col().w_full().gap(S4);

    if let Some(r) = summary {
        let mut pills = row().w_full().gap(S2).flex_wrap().center_y();
        pills = pills.child(report_state_pill(ui, &r.state));
        if let Some(p) = severity_pill(ui, r.severity_rating.as_deref()) {
            pills = pills.child(p);
        }
        if let Some(amount) = r.bounty_amount {
            if amount > 0.0 {
                pills = pills.child(bounty_pill(ui, amount, r.bounty_currency.as_deref()));
            }
        }
        content = content.child(
            col()
                .w_full()
                .gap(S2)
                .child(
                    text(r.program_label())
                        .font(ui.ty.caption_medium())
                        .color(ui.accent_text())
                        .truncate(),
                )
                .child(
                    text(r.title.clone())
                        .font(ui.ty.title())
                        .color(ui.p.text)
                        .wrap(),
                )
                .child(pills)
                .child(
                    row()
                        .w_full()
                        .gap(S3)
                        .flex_wrap()
                        .center_y()
                        .child(meta_item(ui, &icons::CLOCK, &relative_time(r.activity_at())))
                        .child(meta_item(
                            ui,
                            &icons::CALENDAR,
                            &format!("Submitted {}", format_date(r.submitted_at.as_deref())),
                        ))
                        .child(meta_item(ui, &icons::HASH, &r.id)),
                ),
        );
    } else if let Some(d) = detail {
        let mut pills = row().w_full().gap(S2).flex_wrap().center_y();
        if let Some(p) = severity_pill(ui, d.severity_rating.as_deref()) {
            pills = pills.child(p);
        }
        content = content.child(
            col()
                .w_full()
                .gap(S2)
                .child(
                    text(format!("Report #{id}"))
                        .font(ui.ty.title())
                        .color(ui.p.text)
                        .wrap(),
                )
                .child(pills),
        );
    }

    if let Some(d) = detail {
        let mut tabs = row().w_full().gap(S2).flex_wrap().center_y();
        tabs = tabs
            .child(chip_tab(ui, "Overview", s.report_tab == ReportTab::Overview, |s, tx| {
                s.report_tab = ReportTab::Overview;
                tx.haptic(Haptic::Selection);
            }))
            .child(crate::ui::chip_tab_key(
                ui,
                "report-activity",
                &format!("Activity {}", d.activities.len()),
                s.report_tab == ReportTab::Activity,
                |s, tx| {
                    s.report_tab = ReportTab::Activity;
                    tx.haptic(Haptic::Selection);
                },
            ))
            .child(crate::ui::chip_tab_key(
                ui,
                "report-attachments",
                &format!("Attachments {}", d.attachments.len()),
                s.report_tab == ReportTab::Attachments,
                |s, tx| {
                    s.report_tab = ReportTab::Attachments;
                    tx.haptic(Haptic::Selection);
                },
            ));
        content = content.child(tabs);

        match s.report_tab {
            ReportTab::Overview => {
                let info = summary
                    .and_then(|r| r.vulnerability_information.clone())
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "No summary provided.".to_string());
                let mut summary_card = col()
                    .w_full()
                    .gap(S3)
                    .child(section_label(ui, "Summary"))
                    .child(markdown_blocks(ui, &info));
                if let Some(w) = &d.weakness_name {
                    summary_card = summary_card.child(detail_block(ui, "Weakness", w));
                }
                if let Some(w) = &d.weakness_description {
                    if !w.trim().is_empty() {
                        summary_card = summary_card.child(detail_markdown(ui, "Weakness description", w));
                    }
                }
                content = content.child(card(ui, summary_card));

                let mut details = col().w_full().gap(S2);
                if let Some(r) = summary {
                    details = details.child(info_row(ui, "State", &r.state_label()));
                }
                if let Some(rating) = &d.severity_rating {
                    let mut sev = severity_label(rating);
                    if let Some(score) = d.severity_score {
                        sev = format!("{sev} · CVSS {score:.1}");
                    }
                    details = details.child(info_row(ui, "Severity", &sev));
                }
                if let Some(scope) = &d.structured_scope {
                    details = details.child(info_row(ui, "Scope", &scope.asset_identifier));
                }
                if let Some(v) = &d.reporter_name {
                    details = details.child(info_row(ui, "Reporter", v));
                }
                if let Some(v) = &d.assignee_name {
                    details = details.child(info_row(ui, "Assignee", v));
                }
                if let Some(r) = summary {
                    details = details.child(info_row(ui, "Submitted", &format_date(r.submitted_at.as_deref())));
                    details = details.child(info_row(ui, "Last activity", &relative_time(r.activity_at())));
                    if r.disclosed {
                        details = details.child(info_row(ui, "Disclosed", &format_date(r.disclosed_at.as_deref())));
                    }
                    if let Some(b) = r.bounty_display() {
                        details = details.child(info_row(ui, "Bounty", &b));
                    }
                    if !r.cve_ids.is_empty() {
                        details = details.child(info_row(ui, "CVE IDs", &r.cve_ids.join(", ")));
                    }
                }
                if let Some(src) = &d.source {
                    details = details.child(info_row(ui, "Source", src));
                }
                let mut flags = row().w_full().gap(S2).flex_wrap().center_y();
                if d.subscribed {
                    flags = flags.child(tag_pill(ui, "Subscribed"));
                }
                if d.comments_closed {
                    flags = flags.child(status_pill(ui, "Comments closed", ui.text3()));
                }
                if d.self_closed {
                    flags = flags.child(status_pill(ui, "Self-closed", ui.text3()));
                }
                if d.permissions_known
                    && !d.permissions.can_set_severity
                    && !d.permissions.can_change_weakness
                    && !d.permissions.can_change_structured_scope
                    && !d.permissions.can_manage_collaborators
                {
                    flags = flags.child(tag_pill(ui, "Read-only fields"));
                }
                details = details.child(flags);
                content = content.child(card(ui, details));

                if !d.bounties.is_empty() {
                    let mut bounties = col().w_full().gap(S2).child(section_label(ui, "Bounties"));
                    for b in &d.bounties {
                        bounties = bounties.child(
                            row()
                                .w_full()
                                .center_y()
                                .gap(S2)
                                .child(icon(&icons::CIRCLE_DOLLAR_SIGN, 16.0).color(ui.p.mint))
                                .child(
                                    text(b.display())
                                        .font(ui.ty.card_title())
                                        .color(ui.p.text)
                                        .grow(1.0)
                                        .min_w(0.0)
                                        .truncate(),
                                )
                                .child(
                                    text(format_date(b.created_at.as_deref()))
                                        .font(ui.ty.caption())
                                        .color(ui.text3()),
                                ),
                        );
                    }
                    content = content.child(card(ui, bounties).key("bounties-card"));
                }

                if let Some(dup) = &d.duplicate_of {
                    let dup_id = dup.id.clone();
                    let mut dup_body = col()
                        .w_full()
                        .gap(S2)
                        .child(section_label(ui, "Duplicate of"))
                        .child(
                            text(format!("#{} {}", dup.id, dup.title.clone().unwrap_or_default()))
                                .font(ui.ty.card_title())
                                .color(ui.p.text)
                                .wrap(),
                        );
                    if let Some(state) = &dup.state {
                        dup_body = dup_body.child(report_state_pill(ui, state));
                    }
                    if !dup_id.is_empty() {
                        dup_body = dup_body.child(
                            button(ui, "Open original report", ButtonKind::Secondary, move |s, tx| {
                                s.open_report(&dup_id);
                                tx.haptic(Haptic::Selection);
                            }),
                        );
                    }
                    content = content.child(card(ui, dup_body).key("duplicate-card"));
                }

                if let Some(scope) = &d.structured_scope {
                    let mut scope_body = col()
                        .w_full()
                        .gap(S2)
                        .child(section_label(ui, "Structured scope"))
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
                                .children(scope.eligible_for_bounty.then(|| status_pill(ui, "Bounty eligible", ui.p.mint)))
                                .children(scope.eligible_for_submission.then(|| status_pill(ui, "Submission eligible", ui.accent_text())))
                                .child(tag_pill(ui, &format!("Max {}", scope.max_severity_label()))),
                        );
                    if let Some(instruction) = &scope.instruction {
                        if !instruction.trim().is_empty() {
                            scope_body = scope_body.child(
                                text(instruction.clone())
                                    .font(ui.ty.body_small())
                                    .color(ui.text2())
                                    .wrap()
                                    .selectable(true),
                            );
                        }
                    }
                    content = content.child(card(ui, scope_body));
                }

                if !d.swag.is_empty() {
                    let mut swag = col().w_full().gap(S2).child(section_label(ui, "Swag"));
                    for s in &d.swag {
                        swag = swag.child(
                            row()
                                .gap(S2)
                                .center_y()
                                .child(icon(&icons::GIFT, 15.0).color(ui.p.pink))
                                .child(text(s.clone()).font(ui.ty.body_small()).color(ui.p.text).wrap()),
                        );
                    }
                    content = content.child(card(ui, swag).key("swag-card"));
                }

                if !d.summaries.is_empty() {
                    let mut sums = col().w_full().gap(S2).child(section_label(ui, "Program summaries"));
                    for s in &d.summaries {
                        sums = sums.child(
                            text(s.clone())
                                .font(ui.ty.body_small())
                                .color(ui.text2())
                                .wrap()
                                .selectable(true),
                        );
                    }
                    content = content.child(card(ui, sums).key("summaries-card"));
                }

                let id_copy = id.to_string();
                let id_link = id.to_string();
                content = content.child(
                    row()
                        .w_full()
                        .gap(S2)
                        .child(
                            button_icon(ui, &icons::EXTERNAL_LINK, "Open on HackerOne", ButtonKind::Secondary, move |s, tx| {
                                s.open_external(tx, &format!("https://hackerone.com/reports/{id_link}"));
                                tx.haptic(Haptic::Selection);
                            })
                            .grow(1.0),
                        )
                        .child(
                            button_icon(ui, &icons::COPY, "Copy ID", ButtonKind::Ghost, move |s, tx| {
                                s.copy_text(tx, &id_copy, "Report ID");
                                tx.haptic(Haptic::Selection);
                            })
                            .grow(1.0),
                        ),
                );
            }
            ReportTab::Activity => {
                if d.activities.is_empty() {
                    content = content.child(card(
                        ui,
                        empty_state(
                            ui,
                            &icons::MESSAGE_SQUARE,
                            "No activity yet",
                            "Comments, state changes, and bounty awards will appear here.",
                            None,
                        ),
                    ));
                } else {
                    let mut acts = d.activities.clone();
                    acts.sort_by(|a, b| {
                        parse_timestamp(b.created_at.as_deref().unwrap_or(""))
                            .unwrap_or(0)
                            .cmp(&parse_timestamp(a.created_at.as_deref().unwrap_or("")).unwrap_or(0))
                    });
                    for a in &acts {
                        content = content.child(activity_card(ui, a, id, stale));
                    }
                }
            }
            ReportTab::Attachments => {
                if d.attachments.is_empty() {
                    content = content.child(card(
                        ui,
                        empty_state(
                            ui,
                            &icons::PAPERCLIP,
                            "No attachments",
                            "Files shared on this report will appear here.",
                            None,
                        ),
                    ));
                } else {
                    let rid = id.to_string();
                    content = content.child(list_card(
                        ui,
                        d.attachments
                            .iter()
                            .map(|a| {
                                let rid = rid.clone();
                                attachment_row(ui, a, stale, move |s, tx| {
                                    s.reload_report(&rid);
                                    tx.instant();
                                })
                            })
                            .collect(),
                    ));
                }
            }
        }
    } else if loading {
        content = content.child(card(ui, loading_state(ui, "Loading report…")));
    } else if let Some(err) = error {
        let id_retry = id.to_string();
        content = content.child(card(
            ui,
            error_state(
                ui,
                err.title(),
                &err.message,
                &err.guidance(),
                Some(button(ui, "Retry", ButtonKind::Primary, move |s, tx| {
                    s.start_report_detail(&id_retry);
                    tx.haptic(Haptic::Selection);
                })),
            ),
        ));
    } else {
        let id_load = id.to_string();
        content = content.child(card(
            ui,
            col()
                .w_full()
                .gap(S3)
                .child(
                    text("Report details aren't loaded yet.")
                        .font(ui.ty.body_small())
                        .color(ui.text2())
                        .wrap(),
                )
                .child(button(ui, "Load report", ButtonKind::Primary, move |s, tx| {
                    s.start_report_detail(&id_load);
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
                text("Report data from the HackerOne API. Attachments open in your browser.")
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
