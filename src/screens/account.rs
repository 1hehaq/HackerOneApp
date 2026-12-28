use rune::{Align, El, Haptic, HapticOutcome, Tx, col, el, icon, row, text};

use crate::icons;
use crate::models::*;
use crate::state::{PermissionState, Sheet, State};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, action_row, button, card, chip_tab, divider, empty_state, info_row,
    list_card, row_item, scroll_body, section_header, section_label, setting_row,
    setting_row_switch, settings_button, spinner, stat_tile, status_pill, tab_bar, tag_pill,
    top_bar,
};
use crate::update::{current_version, UpdateStatus};

use super::common::{program_logo, status_banners, user_avatar};

fn earning_row(ui: &Ui, s: &State, e: &Earning) -> El {
    let amount = format_money(e.amount, e.currency.as_deref().unwrap_or("USD"));
    let mut r = row()
        .w_full()
        .min_h(60.0)
        .px(S4)
        .py(S3)
        .gap(S3)
        .center_y()
        .fill(rune::Color::TRANSPARENT)
        .hover_fill(ui.p.surface2)
        .press_fill(ui.p.surface3);
    if let Some(id) = &e.report_id {
        let id = id.clone();
        r = r
            .focusable(true)
            .role("button")
            .label(format!("Open report {}", id))
            .on_press(move |s: &mut State, tx: &mut Tx| {
                s.open_report(&id);
                tx.haptic(Haptic::Selection);
            });
    }
    if let Some(handle) = &e.program_handle {
        if let Some(p) = s.program_by_handle(handle) {
            r = r.child(program_logo(ui, s, p, 32.0));
        }
    }
    r.child(
        col()
            .grow(1.0)
            .min_w(0.0)
            .gap(2.0)
            .child(
                text(e.program_label())
                    .font(ui.ty.card_title())
                    .color(ui.p.text)
                    .truncate(),
            )
            .child(
                row()
                    .gap(S2)
                    .center_y()
                    .child(text(e.type_label()).font(ui.ty.label()).color(ui.text3()))
                    .children(e.report_title.as_ref().map(|t| {
                        text(t.clone())
                            .font(ui.ty.caption())
                            .color(ui.text2())
                            .truncate()
                    })),
            )
            .child(
                text(format_date(e.created_at.as_deref()))
                    .font(ui.ty.caption())
                    .color(ui.text3()),
            ),
    )
    .child(
        col()
            .items_end()
            .gap(2.0)
            .child(text(amount).font(ui.ty.card_title()).color(ui.p.mint))
            .children(e.report_id.as_ref().map(|id| {
                text(format!("#{id}"))
                    .font(ui.ty.mono_small())
                    .color(ui.text3())
            })),
    )
}

fn payout_row(ui: &Ui, p: &Payout) -> El {
    let raw = p
        .status
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            if p.paid_out_at.is_some() {
                "sent".to_string()
            } else {
                "pending".to_string()
            }
        });
    let lower = raw.to_ascii_lowercase();
    let color = if lower.contains("paid") || lower.contains("sent") || lower.contains("complete") {
        ui.p.mint
    } else if lower.contains("fail") || lower.contains("cancel") || lower.contains("reject") {
        ui.danger_text()
    } else {
        ui.p.warning
    };
    let status = title_case(&raw.replace(['_', '-'], " "));
    let mut body = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(S2)
                .child(
                    text(format_money(p.amount, "USD"))
                        .font(ui.ty.card_title())
                        .color(ui.p.text)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .child(status_pill(ui, &status, color)),
        )
        .child(
            row()
                .gap(S2)
                .center_y()
                .children(p.payout_provider.as_ref().map(|v| {
                    text(v.clone())
                        .font(ui.ty.caption())
                        .color(ui.text2())
                        .truncate()
                }))
                .child(
                    text(format_date(p.paid_out_at.as_deref()))
                        .font(ui.ty.caption())
                        .color(ui.text3()),
                ),
        );
    if let Some(reference) = &p.reference {
        if !reference.trim().is_empty() {
            body = body.child(
                text(reference.clone())
                    .font(ui.ty.mono_small())
                    .color(ui.text3())
                    .truncate(),
            );
        }
    }
    row()
        .w_full()
        .px(S4)
        .py(S3)
        .gap(S3)
        .center_y()
        .child(body)
}

pub fn earnings(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(ui, insets, "Earnings", true, None);

    let balance = s
        .balance
        .map(|b| format_money(b, "USD"))
        .unwrap_or_else(|| "—".to_string());
    let total_earned = format_money(s.total_earnings(), "USD");
    let total_paid = format_money(s.total_payouts(), "USD");

    let mut content = col()
        .w_full()
        .gap(S4)
        .child(card(
            ui,
            col()
                .w_full()
                .gap(S3)
                .child(section_label(ui, "Available"))
                .child(text(balance).font(ui.ty.display()).color(ui.p.text).truncate())
                .child(
                    row()
                        .w_full()
                        .gap(S4)
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(1.0)
                                .child(
                                    text(total_earned)
                                        .font(ui.ty.card_title())
                                        .color(ui.p.text)
                                        .truncate(),
                                )
                                .child(
                                    text("Earned")
                                        .font(ui.ty.caption())
                                        .color(ui.text2()),
                                ),
                        )
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(1.0)
                                .child(
                                    text(total_paid)
                                        .font(ui.ty.card_title())
                                        .color(ui.p.text)
                                        .truncate(),
                                )
                                .child(
                                    text("Paid out")
                                        .font(ui.ty.caption())
                                        .color(ui.text2()),
                                ),
                        ),
                ),
        ));

    content = content.child(
        col()
            .w_full()
            .gap(S3)
            .child(section_header(
                ui,
                "Earnings",
                Some(
                    text(format!("{}", s.earnings.len()))
                        .font(ui.ty.caption())
                        .color(ui.text3()),
                ),
            ))
            .child(if s.earnings.is_empty() {
                card(ui, empty_state(ui, "No earnings yet", "Bounties will appear here.", None))
            } else {
                list_card(ui, s.earnings.iter().map(|e| earning_row(ui, s, e)).collect())
            }),
    );

    content = content.child(
        col()
            .w_full()
            .gap(S3)
            .child(section_header(
                ui,
                "Payouts",
                Some(
                    text(format!("{}", s.payouts.len()))
                        .font(ui.ty.caption())
                        .color(ui.text3()),
                ),
            ))
            .child(if s.payouts.is_empty() {
                card(ui, empty_state(ui, "No payouts yet", "Payouts will appear here.", None))
            } else {
                list_card(ui, s.payouts.iter().map(|p| payout_row(ui, p)).collect())
            }),
    );

    let mut main = col().w_full().h_full().child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, s, content, insets, insets.bottom + S6))
}

pub fn profile(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(
        ui,
        insets,
        "Account",
        false,
        Some(
            settings_button(ui),
        ),
    );

    let p = s.profile.as_ref();
    let display_name = p
        .map(|p| {
            if !p.name.trim().is_empty() {
                p.name.clone()
            } else if !p.username.trim().is_empty() {
                p.username.clone()
            } else {
                s.username.clone()
            }
        })
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| s.username.clone());
    let username = p
        .map(|p| p.username.clone())
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| s.username.clone());

    let mut hero = col()
        .w_full()
        .gap(S3)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(S3)
                .child(user_avatar(
                    ui,
                    s,
                    p.and_then(|p| p.profile_picture_url()),
                    &initials(&display_name),
                    64.0,
                ))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(display_name.clone())
                                .font(ui.ty.title())
                                .color(ui.p.text)
                                .wrap(),
                        )
                        .child(
                            text(format!("@{username}"))
                                .font(ui.ty.mono_small())
                                .color(ui.text3())
                                .truncate(),
                        )
                        .child(
                            row()
                                .gap(S2)
                                .flex_wrap()
                                .center_y()
                                .children(p.and_then(|p| p.user_type.as_ref()).map(|t| tag_pill(ui, &title_case(t))))
                                .children(p.and_then(|p| p.hackerone_triager.then(|| status_pill(ui, "Triager", ui.p.pink)))),
                        ),
                ),
        );
    if let Some(p) = p {
        if let Some(bio) = &p.bio {
            if !bio.trim().is_empty() {
                hero = hero.child(
                    text(bio.clone())
                        .font(ui.ty.body_small())
                        .color(ui.text2())
                        .wrap()
                        .selectable(true),
                );
            }
        }
        let mut meta = row().w_full().gap(S3).flex_wrap().center_y();
        if let Some(loc) = &p.location {
            meta = meta.child(text(loc.clone()).font(ui.ty.caption()).color(ui.text2()));
        }
        if let Some(web) = &p.website {
            let web_url = if web.starts_with("http://") || web.starts_with("https://") {
                web.clone()
            } else {
                format!("https://{web}")
            };
            let web_label = web.clone();
            meta = meta.child(
                row()
                    .center_y()
                    .focusable(true)
                    .role("button")
                    .label(format!("Open website {web_label}"))
                    .key("profile-website")
                    .on_press(move |s: &mut State, tx: &mut Tx| {
                        s.open_external(tx, &web_url);
                        tx.haptic(Haptic::Selection);
                    })
                    .child(text(web.clone()).font(ui.ty.caption()).color(ui.accent_text()).truncate()),
            );
        }
        if let Some(created) = &p.created_at {
            meta = meta.child(
                text(format!("Joined {}", format_date(Some(created))))
                    .font(ui.ty.caption())
                    .color(ui.text2()),
            );
        }
        hero = hero.child(meta);
        if p.disabled {
            hero = hero.child(status_pill(ui, "Account disabled", ui.danger_text()));
        }
    }
    let mut content = col().w_full().gap(S4).child(card(ui, hero));

    if let Some(p) = p {
        let rep = p.reputation.map(|v| format!("{v:.0}")).unwrap_or_else(|| "—".to_string());
        let rank = p.rank.map(|v| format!("#{v}")).unwrap_or_else(|| "—".to_string());
        let signal = p.signal.map(|v| format!("{v:.2}")).unwrap_or_else(|| "—".to_string());
        let signal_label = p
            .signal_percentile
            .map(|v| format!("Signal · {v:.0} pct"))
            .unwrap_or_else(|| "Signal".to_string());
        let impact = p.impact.map(|v| format!("{v:.2}")).unwrap_or_else(|| "—".to_string());
        let impact_label = p
            .impact_percentile
            .map(|v| format!("Impact · {v:.0} pct"))
            .unwrap_or_else(|| "Impact".to_string());
        content = content.child(
            col()
                .w_full()
                .gap(S3)
                .child(
                    row()
                        .w_full()
                        .gap(S3)
                        .items_stretch()
                        .child(el().grow(1.0).min_w(0.0).child(stat_tile(ui, "Reputation", &rep, ui.p.text)))
                        .child(el().grow(1.0).min_w(0.0).child(stat_tile(ui, "Rank", &rank, ui.p.text))),
                )
                .child(
                    row()
                        .w_full()
                        .gap(S3)
                        .items_stretch()
                        .child(el().grow(1.0).min_w(0.0).child(stat_tile(ui, &signal_label, &signal, ui.p.text)))
                        .child(el().grow(1.0).min_w(0.0).child(stat_tile(ui, &impact_label, &impact, ui.p.text))),
                ),
        );
    }

    let mut links = Vec::new();
    links.push(row_item(
        ui,
        None,
        "Earnings",
        Some(if let Some(b) = s.balance {
            format_money(b, "USD")
        } else {
            "Balance and payouts".to_string()
        }),
        None,
        |s, tx| {
            s.open_earnings();
            tx.haptic(Haptic::Selection);
        },
    ));
    links.push(row_item(
        ui,
        None,
        "Invitations",
        Some(format!(
            "{} invitation{}",
            s.invitations.len(),
            if s.invitations.len() == 1 { "" } else { "s" }
        )),
        None,
        |s, tx| {
            s.open_invitations();
            tx.haptic(Haptic::Selection);
        },
    ));
    links.push(row_item(
        ui,
        None,
        "Hacktivity",
        Some(format!(
            "{} recent disclosure{}",
            s.hacktivity.len(),
            if s.hacktivity.len() == 1 { "" } else { "s" }
        )),
        None,
        |s, tx| {
            s.open_hacktivity();
            tx.haptic(Haptic::Selection);
        },
    ));
    links.push(row_item(
        ui,
        None,
        "Report intents",
        Some(format!(
            "{} intent{}",
            s.intents.len(),
            if s.intents.len() == 1 { "" } else { "s" }
        )),
        None,
        |s, tx| {
            s.open_intents();
            tx.haptic(Haptic::Selection);
        },
    ));
    links.push(row_item(
        ui,
        None,
        "Settings",
        None,
        None,
        |s, tx| {
            s.open_settings();
            tx.haptic(Haptic::Selection);
        },
    ));
    links.push(row_item(
        ui,
        None,
        "About",
        None,
        None,
        |s, tx| {
            s.open_about();
            tx.haptic(Haptic::Selection);
        },
    ));
    content = content.child(list_card(ui, links));

    let mut main = col().w_full().h_full().child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, s, content, insets, S6))
        .child(tab_bar(ui, s, insets))
}

fn theme_chip(ui: &Ui, label: &str, value: &str, current: &str) -> El {
    let active = current == value;
    let value = value.to_string();
    chip_tab(ui, label, active, move |s, tx| {
        s.set_theme(&value, tx);
        tx.haptic(Haptic::Selection);
    })
}

fn font_chip(ui: &Ui, label: &str, value: &str, current: &str) -> El {
    let active = current == value;
    let value = value.to_string();
    chip_tab(ui, label, active, move |s, tx| {
        s.set_font(&value);
        tx.haptic(Haptic::Selection);
    })
}

fn poll_chip(ui: &Ui, label: &str, secs: u64, current: u64) -> El {
    let active = current == secs;
    chip_tab(ui, label, active, move |s, tx| {
        s.set_poll_seconds(secs, tx);
        tx.haptic(Haptic::Selection);
    })
}

fn update_status_subtitle(s: &State) -> String {
    let current = current_version();
    match &s.update_status {
        UpdateStatus::Idle => format!("Current v{current}"),
        UpdateStatus::Checking => format!("Checking… · Current v{current}"),
        UpdateStatus::UpToDate => format!("Up to date · v{current}"),
        UpdateStatus::Available(_) => format!("Current v{current} · Tap to check again"),
        UpdateStatus::Failed(e) => {
            format!("Couldn't check — {} · Current v{current}", e.user_message())
        }
    }
}

fn update_check_trailing(ui: &Ui, s: &State) -> El {
    if matches!(s.update_status, UpdateStatus::Checking) {
        spinner(ui, 16.0, ui.accent_text())
    } else {
        text("Check")
            .font(ui.ty.caption_medium())
            .color(ui.accent_text())
    }
}

fn update_rows(ui: &Ui, s: &State) -> Vec<El> {
    let mut rows = Vec::new();
    if let Some(info) = s.available_update() {
        let title = format!("Update available · v{}", info.version);
        let subtitle = format!("You have v{}", current_version());
        rows.push(setting_row(
            ui,
            &title,
            Some(&subtitle),
            text("View")
                .font(ui.ty.caption_medium())
                .color(ui.accent_text()),
            |s, tx| {
                s.open_update_sheet();
                tx.haptic(Haptic::Selection);
            },
        ));
        rows.push(divider(ui));
    }
    let subtitle = update_status_subtitle(s);
    rows.push(setting_row(
        ui,
        "Check for updates",
        Some(&subtitle),
        update_check_trailing(ui, s),
        |s, tx| {
            s.check_updates_manual();
            tx.haptic(Haptic::Selection);
        },
    ));
    rows
}

pub fn settings(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(ui, insets, "Settings", true, None);

    let mut content = col().w_full().gap(S4);

    let account = col()
        .w_full()
        .gap(S3)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(S3)
                .child(user_avatar(
                    ui,
                    s,
                    s.profile.as_ref().and_then(|p| p.profile_picture_url()),
                    &initials(&s.username),
                    44.0,
                ))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(format!("@{}", s.username))
                                .font(ui.ty.card_title())
                                .color(ui.p.text)
                                .truncate(),
                        )
                        .child(
                            text("Connected")
                                .font(ui.ty.caption())
                                .color(ui.text2()),
                        ),
                ),
        )
        .child(
            row()
                .w_full()
                .gap(S2)
                .child(
                    button(ui, "Reconnect", ButtonKind::Secondary, |s, tx| {
                        s.open_connect();
                        tx.haptic(Haptic::Selection);
                    })
                    .grow(1.0),
                )
                .child(
                    button(ui, "Disconnect", ButtonKind::Secondary, |s, tx| {
                        s.sheet = Some(Sheet::DisconnectConfirm);
                        tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
                    })
                    .grow(1.0),
                ),
        );
    content = content.child(card(ui, account));

    let appearance = col()
        .w_full()
        .gap(S3)
        .child(section_label(ui, "Appearance"))
        .child(
            row()
                .w_full()
                .gap(S2)
                .flex_wrap()
                .center_y()
                .child(theme_chip(ui, "Dark", "dark", &s.settings.theme))
                .child(theme_chip(ui, "Light", "light", &s.settings.theme))
                .child(theme_chip(ui, "System", "system", &s.settings.theme)),
        )
        .child(divider(ui))
        .child(section_label(ui, "Font"))
        .child(
            row()
                .w_full()
                .gap(S2)
                .flex_wrap()
                .center_y()
                .child(font_chip(ui, "App", "app", &s.settings.font))
                .child(font_chip(ui, "System", "system", &s.settings.font)),
        );
    content = content.child(card(ui, appearance));

    let permission_trailing = if s.notification_permission.allowed() {
        status_pill(ui, s.notification_permission.label(), ui.p.mint)
    } else if s.notification_permission == PermissionState::Requesting {
        status_pill(ui, "Requesting…", ui.p.warning)
    } else if s.notification_permission == PermissionState::Denied {
        status_pill(ui, "Blocked", ui.danger_text())
    } else if s.notification_permission == PermissionState::Unavailable {
        status_pill(ui, "Unavailable", ui.text3())
    } else {
        status_pill(ui, "Not asked", ui.p.warning)
    };
    let notifications = col()
        .w_full()
        .gap(S2)
        .child(section_label(ui, "Notifications"))
        .child(setting_row_switch(
            ui,
            "Notifications",
            Some("Background checks every 15 min"),
            s.settings.notifications_enabled,
            |s, tx| {
                s.set_notifications_enabled(!s.settings.notifications_enabled);
                tx.haptic(Haptic::Selection);
            },
        ))
        .child(divider(ui))
        .child(setting_row(
            ui,
            "Send test notification",
            None,
            text("Send").font(ui.ty.caption_medium()).color(ui.accent_text()),
            |s, tx| {
                s.post_test_notification();
                tx.haptic(Haptic::Selection);
            },
        ))
        .child(divider(ui))
        .child(setting_row(
            ui,
            "Test burner",
            Some("Trigger every notification type"),
            text("Open").font(ui.ty.caption_medium()).color(ui.accent_text()),
            |s, tx| {
                s.sheet = Some(Sheet::TestNotifications);
                tx.haptic(Haptic::Selection);
            },
        ))
        .child(divider(ui))
        .child(setting_row(
            ui,
            "Permission",
            None,
            permission_trailing,
            |s, tx| {
                if !s.notification_permission.allowed() {
                    s.request_notification_permission();
                }
                tx.haptic(Haptic::Selection);
            },
        ))
        .child(divider(ui))
        .child(
            col()
                .w_full()
                .gap(S2)
                .child(
                    text("Check while open")
                        .font(ui.ty.card_title())
                        .color(ui.p.text),
                )
                .child(
                    row()
                        .w_full()
                        .gap(S2)
                        .flex_wrap()
                        .center_y()
                        .child(poll_chip(ui, "15s", 15, s.poll_seconds()))
                        .child(poll_chip(ui, "30s", 30, s.poll_seconds()))
                        .child(poll_chip(ui, "1m", 60, s.poll_seconds()))
                        .child(poll_chip(ui, "2m", 120, s.poll_seconds()))
                        .child(poll_chip(ui, "5m", 300, s.poll_seconds())),
                ),
        );
    content = content.child(card(ui, notifications));

    let mut privacy = col()
        .w_full()
        .gap(S2)
        .child(section_label(ui, "Privacy"))
        .child(setting_row_switch(
            ui,
            "App lock",
            None,
            s.settings.lock_enabled,
            |s, tx| {
                s.set_lock_enabled(!s.settings.lock_enabled, tx);
                tx.haptic(Haptic::Selection);
            },
        ))
        .child(divider(ui))
        .child(setting_row_switch(
            ui,
            "Block screen capture",
            None,
            s.settings.capture_block,
            |s, tx| {
                s.set_capture_block(!s.settings.capture_block);
                tx.haptic(Haptic::Selection);
            },
        ))
        .child(divider(ui))
        .child(info_row(ui, "Token storage", "OS credential store"))
        .child(info_row(ui, "Local cache", "Encrypted at rest"))
        .child(info_row(ui, "Privacy cover", "On when backgrounded"));
    if s.settings.lock_enabled {
        privacy = privacy.child(
            button(ui, "Lock now", ButtonKind::Secondary, |s, tx| {
                s.lock_now();
                tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
            }),
        );
    }
    content = content.child(card(ui, privacy));

    let accessibility = col()
        .w_full()
        .gap(S2)
        .child(section_label(ui, "Accessibility"))
        .child(setting_row_switch(
            ui,
            "Reduce motion",
            None,
            s.settings.reduce_motion,
            |s, tx| {
                s.set_reduce_motion(!s.settings.reduce_motion);
                tx.haptic(Haptic::Selection);
            },
        ))
        .child(divider(ui))
        .child(setting_row_switch(
            ui,
            "Compact layout",
            None,
            s.settings.compact,
            |s, tx| {
                s.set_compact(!s.settings.compact);
                tx.haptic(Haptic::Selection);
            },
        ))
        .child(divider(ui))
        .child(info_row(ui, "Text size", "System 90–130%"));
    content = content.child(card(ui, accessibility));

    let data = col()
        .w_full()
        .gap(S2)
        .child(section_label(ui, "Data"))
        .child(action_row(ui, "Clear local cache", ui.p.warning, None, |s, tx| {
            s.clear_cache();
            tx.haptic(Haptic::Notify(HapticOutcome::Success));
        }))
        .child(divider(ui))
        .child(action_row(
            ui,
            "Disconnect and erase local data",
            ui.danger_text(),
            None,
            |s, tx| {
                s.sheet = Some(Sheet::DisconnectConfirm);
                tx.haptic(Haptic::Impact(rune::ImpactStrength::Light));
            },
        ));
    content = content.child(card(ui, data));

    let about = col()
        .w_full()
        .gap(S2)
        .child(section_label(ui, "About"))
        .child(action_row(ui, "About HackerOne", ui.accent_text(), None, |s, tx| {
            s.open_about();
            tx.haptic(Haptic::Selection);
        }))
        .child(divider(ui))
        .child(action_row(ui, "Open source licenses", ui.text2(), None, |s, tx| {
            s.sheet = Some(Sheet::About);
            tx.haptic(Haptic::Selection);
        }))
        .child(divider(ui))
        .children(update_rows(ui, s));
    content = content.child(card(ui, about));

    content = content.child(
        text(format!("HackerOne {}", current_version()))
            .font(ui.ty.caption())
            .color(ui.text3())
            .w_full()
            .align(Align::Center)
            .wrap(),
    );

    let mut main = col().w_full().h_full().child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, s, content, insets, insets.bottom + S6))
}

pub fn about(s: &State, ui: &Ui, insets: Insets) -> El {
    let top = top_bar(ui, insets, "About", true, None);

    let mut content = col()
        .w_full()
        .gap(S4)
        .child(
            col()
                .w_full()
                .items_center()
                .gap(S2)
                .py(S2)
                .child(
                    el()
                        .size(64.0, 64.0)
                        .radius(R_LG)
                        .fill(ui.p.accent)
                        .center()
                        .child(icon(&icons::HACKERONE_MARK, 40.0).color(ui.p.on_accent)),
                )
                .child(text("HackerOne").font(ui.ty.title()).color(ui.p.text))
                .child(
                    text(format!("Version {}", current_version()))
                        .font(ui.ty.mono_small())
                        .color(ui.text3()),
                ),
        );

    let updates = col()
        .w_full()
        .gap(S2)
        .child(section_label(ui, "Updates"))
        .children(update_rows(ui, s));
    content = content.child(card(ui, updates));

    content = content.child(card(
        ui,
        col()
            .w_full()
            .gap(S2)
            .child(text("Independent and unofficial").font(ui.ty.card_title()).color(ui.p.text))
            .child(
                text("Not affiliated with, endorsed by, or sponsored by HackerOne. HackerOne is a trademark of its owner. You use your own API token and are responsible for complying with HackerOne's terms and each program's policy.")
                    .font(ui.ty.caption())
                    .color(ui.text2())
                    .wrap(),
            ),
    ));

    let mut privacy = col()
        .w_full()
        .gap(S2)
        .child(section_label(ui, "Privacy"));
    for line in [
        "Token stored in the OS credential store",
        "Local cache encrypted at rest",
        "No backend, analytics, or telemetry",
        "No third-party AI processing",
        "HackerOne requests go directly to api.hackerone.com",
        "Update checks fetch a public manifest from hackerone-app.vercel.app",
    ] {
        privacy = privacy.child(
            text(line)
                .font(ui.ty.caption())
                .color(ui.text2())
                .wrap(),
        );
    }
    content = content.child(card(ui, privacy));

    let built = col()
        .w_full()
        .gap(S2)
        .child(section_label(ui, "Built with"))
        .child(info_row(ui, "Framework", "Rune"))
        .child(info_row(ui, "Icons", "Lucide (ISC)"))
        .child(info_row(ui, "Display type", "Unbounded (SIL OFL)"))
        .child(info_row(ui, "Body type", "Onest (SIL OFL)"))
        .child(info_row(ui, "Mono type", "Martian Mono (SIL OFL)"))
        .child(
            button(ui, "Open source licenses", ButtonKind::Secondary, |s, tx| {
                s.sheet = Some(Sheet::About);
                tx.haptic(Haptic::Selection);
            }),
        );
    content = content.child(card(ui, built));

    let mut limits = col()
        .w_full()
        .gap(S2)
        .child(section_label(ui, "Limits"));
    for line in [
        "Read-only: no submissions, comments, or state changes",
        "Local notifications only; no remote push",
        "Android background checks run about every 15 min",
        "Desktop polls only while the app is open",
        "Attachments open in your browser",
        "App lock is Android-only in the pinned Rune revision",
        "iOS builds require macOS and Xcode",
    ] {
        limits = limits.child(
            text(line)
                .font(ui.ty.caption())
                .color(ui.text2())
                .wrap(),
        );
    }
    content = content.child(card(ui, limits));

    let mut main = col().w_full().h_full().child(top);
    if let Some(b) = status_banners(s, ui) {
        main = main.child(b);
    }
    main.child(scroll_body(ui, s, content, insets, insets.bottom + S6))
}
