use rune::{El, Haptic, Tx, col, el, icon, row, text};

use crate::icons;
use crate::models::*;
use crate::state::State;
use crate::theme::*;
use crate::ui::{
    avatar, banner, card_tap, icon_badge, link_button, status_pill, tag_pill,
};

pub fn report_state_pill(ui: &Ui, state: &str) -> El {
    status_pill(ui, &state_label(state), ui.p.state_color(state))
}

pub fn severity_pill(ui: &Ui, rating: Option<&str>) -> Option<El> {
    let r = rating?;
    if r.trim().is_empty() || r.eq_ignore_ascii_case("none") || r.eq_ignore_ascii_case("no_rating") {
        return None;
    }
    Some(status_pill(ui, &severity_label(r), ui.p.severity(r)))
}

pub fn bounty_pill(ui: &Ui, amount: f64, currency: Option<&str>) -> El {
    status_pill(ui, &format_money(amount, currency.unwrap_or("USD")), ui.p.mint)
}

pub fn meta_item(ui: &Ui, ic: &'static rune::Icon, label: &str) -> El {
    row()
        .gap(4.0)
        .center_y()
        .child(icon(ic, 13.0).color(ui.text3()))
        .child(text(label).font(ui.ty.caption()).color(ui.text2()).truncate())
}

pub fn report_card(ui: &Ui, r: &ReportSummary) -> El {
    let id = r.id.clone();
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
    if !r.cve_ids.is_empty() {
        pills = pills.child(tag_pill(ui, &r.cve_ids[0]));
    }

    let mut body = col()
        .w_full()
        .gap(S2)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(S2)
                .child(
                    text(r.program_label())
                        .font(ui.ty.caption_medium())
                        .color(ui.text2())
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .child(
                    text(relative_time(r.activity_at()))
                        .font(ui.ty.caption())
                        .color(ui.text3()),
                ),
        )
        .child(
            text(r.title.clone())
                .font(ui.ty.card_title())
                .color(ui.p.text)
                .wrap()
                .max_lines(2),
        )
        .child(pills);

    if let Some(weakness) = &r.weakness_name {
        if !weakness.trim().is_empty() {
            body = body.child(
                text(weakness.clone())
                    .font(ui.ty.caption())
                    .color(ui.text2())
                    .truncate(),
            );
        }
    }

    body = body.child(
        row()
            .w_full()
            .center_y()
            .gap(S2)
            .child(
                text(format!("#{}", r.id))
                    .font(ui.ty.mono_small())
                    .color(ui.text3())
                    .grow(1.0)
                    .min_w(0.0)
                    .truncate(),
            )
            .child(icon(&icons::CHEVRON_RIGHT, 14.0).color(ui.text3())),
    );

    card_tap(
        ui,
        format!("Open report {}: {}", r.id, r.title),
        move |s, tx| {
            s.open_report(&id);
            tx.haptic(Haptic::Selection);
        },
        body,
    )
    .key(format!("card-open-report-{}", r.id))
}

pub fn program_card(ui: &Ui, p: &ProgramSummary) -> El {
    let handle = p.handle.clone();
    let mut tags = row().w_full().gap(S2).flex_wrap().center_y();
    if !p.is_open() {
        tags = tags.child(status_pill(ui, "Paused", ui.p.warning));
    }
    for tag in p.tags().into_iter().take(4) {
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
            &icons::WALLET,
            &format_money(amount, p.currency.as_deref().unwrap_or("USD")),
        ));
    }

    let body = col()
        .w_full()
        .gap(S3)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(S3)
                .child(avatar(ui, &p.initials(), 40.0))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(p.display_name())
                                .font(ui.ty.card_title())
                                .color(ui.p.text)
                                .wrap()
                                .max_lines(2),
                        )
                        .child(
                            text(format!("@{}", p.handle))
                                .font(ui.ty.mono_small())
                                .color(ui.text3())
                                .truncate(),
                        ),
                )
                .child(icon(&icons::CHEVRON_RIGHT, 16.0).color(ui.text3())),
        )
        .child(tags)
        .child(meta);

    card_tap(
        ui,
        format!("Open program {}: {}", p.handle, p.display_name()),
        move |s, tx| {
            s.open_program(&handle);
            tx.haptic(Haptic::Selection);
        },
        body,
    )
    .key(format!("card-open-program-{}", p.handle))
}

fn notification_visual(ui: &Ui, n: &Notification) -> (&'static rune::Icon, rune::Color) {
    let t = n.notification_type.to_ascii_lowercase();
    if t.contains("comment") {
        (&icons::MESSAGE_SQUARE, ui.accent_text())
    } else if t.contains("bounty") {
        (&icons::CIRCLE_DOLLAR_SIGN, ui.p.mint)
    } else if t.contains("invitation") {
        (&icons::MAIL, ui.p.pink)
    } else if t.contains("state") || t.contains("triaged") || t.contains("resolved") {
        (&icons::ACTIVITY, ui.p.warning)
    } else if t.contains("report") {
        (&icons::FILE_TEXT, ui.p.info)
    } else {
        (&icons::BELL, ui.text2())
    }
}

pub fn notification_row(ui: &Ui, n: &Notification, unread: bool) -> El {
    let id = n.id.clone();
    let route = n.route();
    let (ic, color) = notification_visual(ui, n);
    let title = n.title();
    row()
        .w_full()
        .min_h(64.0)
        .px(S4)
        .py(S3)
        .gap(S3)
        .items_start()
        .fill(if unread { ui.p.surface2 } else { rune::Color::TRANSPARENT })
        .hover_fill(ui.p.surface3)
        .press_fill(ui.p.surface3)
        .focusable(true)
        .role("button")
        .label(format!("{title}: {}", n.body()))
        .key(format!("notif-{}", n.id))
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.mark_notification_read(&id);
            s.handle_notification_click(&route, &id);
            tx.haptic(Haptic::Selection);
        })
        .child(icon_badge(ui, ic, color, ui.p.surface3))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .gap(S2)
                        .child(
                            text(title)
                                .font(ui.ty.card_title())
                                .color(ui.p.text)
                                .grow(1.0)
                                .min_w(0.0)
                                .truncate(),
                        )
                        .child(
                            text(relative_time(n.created_at.as_deref()))
                                .font(ui.ty.caption())
                                .color(ui.text3()),
                        ),
                )
                .child(
                    text(n.body())
                        .font(ui.ty.caption())
                        .color(ui.text2())
                        .wrap()
                        .max_lines(2),
                )
                .child(
                    row()
                        .gap(S2)
                        .center_y()
                        .child(text(n.display_type_label()).font(ui.ty.label()).color(ui.text3()))
                        .children(n.display_program().map(|p| {
                            text(p)
                                .font(ui.ty.caption())
                                .color(ui.text3())
                                .truncate()
                        })),
                ),
        )
        .child(
            el()
                .size(8.0, 8.0)
                .radius(R_PILL)
                .fill(if unread { ui.p.accent } else { rune::Color::TRANSPARENT }),
        )
}

pub fn status_banners(s: &State, ui: &Ui) -> Option<El> {
    let mut items: Vec<El> = Vec::new();
    if !s.online {
        items.push(banner(
            ui,
            &icons::WIFI_OFF,
            if s.last_sync.is_some() {
                "You're offline. Showing cached data."
            } else {
                "You're offline. Connect to sync with HackerOne."
            },
            ui.p.warning,
            None,
        ));
    }
    if s.auth_expired {
        items.push(banner(
            ui,
            &icons::SHIELD_ALERT,
            "Your API token was not accepted.",
            ui.danger_text(),
            Some(link_button(ui, "Reconnect", |s, tx| {
                s.open_connect();
                tx.haptic(Haptic::Selection);
            })),
        ));
    } else if let Some(err) = &s.sync_error {
        let message = if s.last_sync.is_some() {
            format!("Couldn't refresh: {}", err.title())
        } else {
            format!("Couldn't sync: {}", err.title())
        };
        items.push(banner(
            ui,
            &icons::CIRCLE_ALERT,
            &message,
            ui.p.warning,
            Some(link_button(ui, "Retry", |s, tx| {
                s.start_sync();
                tx.haptic(Haptic::Selection);
            })),
        ));
    }
    if s.syncing && s.last_sync.is_none() {
        items.push(banner(
            ui,
            &icons::LOADER_CIRCLE,
            "Syncing with HackerOne…",
            ui.p.accent,
            None,
        ));
    }
    if items.is_empty() {
        None
    } else {
        Some(col().key("status-banners").w_full().children(items))
    }
}

pub fn quick_tile(
    ui: &Ui,
    ic: &'static rune::Icon,
    label: &str,
    value: &str,
    color: rune::Color,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    card_tap(
        ui,
        format!("{label}: {value}"),
        handler,
        row()
            .w_full()
            .center_y()
            .gap(S3)
            .child(icon_badge(ui, ic, color, ui.p.surface2))
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(1.0)
                    .child(
                        text(value)
                            .font(ui.ty.card_title())
                            .color(ui.p.text)
                            .w_full()
                            .wrap()
                            .max_lines(2),
                    )
                    .child(
                        text(label)
                            .font(ui.ty.caption())
                            .color(ui.text2())
                            .w_full()
                            .wrap()
                            .max_lines(2),
                    ),
            ),
    )
    .key(format!("card-quick-{}", crate::ui::slug(label)))
}
