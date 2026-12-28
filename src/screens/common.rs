use rune::{Color, El, Haptic, Tx, col, el, row, text};

use crate::models::*;
use crate::state::State;
use crate::theme::*;
use crate::ui::{avatar, banner, banner_with, card_tap, link_button, spinner, status_pill, tag_pill};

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

pub fn report_card(ui: &Ui, s: &State, r: &ReportSummary) -> El {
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

    let body = col()
        .w_full()
        .gap(S2)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(S2)
                .child(report_program_logo(ui, s, r, 24.0))
                .child(
                    text(r.program_label_ref())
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

pub fn image_logo(ui: &Ui, s: &State, url: Option<String>, initials_text: &str, size: f32) -> El {
    if let Some(url) = url {
        if let Some(img) = s.logo_image(&url) {
            return el()
                .size(size, size)
                .radius(R_MD)
                .clip_rounded(R_MD)
                .fill(ui.p.surface3)
                .child(el().size(size, size).pixels(img.pixels()));
        }
        let request_url = url.clone();
        return el()
            .size(size, size)
            .radius(R_MD)
            .clip_rounded(R_MD)
            .fill(ui.p.surface3)
            .center()
            .on_visible(move |s: &mut State, visible: bool, _tx: &mut Tx| {
                if visible {
                    s.request_logo(&request_url);
                }
            })
            .child(text(initials_text).font(ui.ty.caption_medium()).color(ui.p.text));
    }
    avatar(ui, initials_text, size)
}

pub fn user_avatar(ui: &Ui, s: &State, url: Option<String>, initials_text: &str, size: f32) -> El {
    image_logo(ui, s, url, initials_text, size)
}

pub fn program_logo(ui: &Ui, s: &State, p: &ProgramSummary, size: f32) -> El {
    image_logo(ui, s, p.logo_url(), &p.initials(), size)
}

pub fn report_program_logo(ui: &Ui, s: &State, r: &ReportSummary, size: f32) -> El {
    let url = r.program_logo_url().or_else(|| {
        r.program_handle
            .as_deref()
            .and_then(|h| s.program_by_handle(h))
            .and_then(|p| p.logo_url())
    });
    image_logo(ui, s, url, &initials(r.program_label_ref()), size)
}

pub fn hacktivity_program_logo(ui: &Ui, s: &State, h: &HacktivityItem, size: f32) -> El {
    let url = h.program_logo_url().or_else(|| {
        h.program_handle
            .as_deref()
            .and_then(|handle| s.program_by_handle(handle))
            .and_then(|p| p.logo_url())
    });
    image_logo(ui, s, url, &initials(h.program_label_ref()), size)
}

pub fn hacktivity_reporter_avatar(ui: &Ui, s: &State, h: &HacktivityItem, size: f32) -> El {
    let name = h.reporter_name.clone().unwrap_or_else(|| "HackerOne".to_string());
    image_logo(ui, s, h.reporter_avatar_url(), &initials(&name), size)
}

pub fn program_card(ui: &Ui, s: &State, p: &ProgramSummary) -> El {
    let handle = p.handle.clone();
    let mut tags = row().w_full().gap(S2).flex_wrap().center_y();
    let mut has_tags = false;
    if !p.is_open() {
        tags = tags.child(status_pill(ui, "Paused", ui.p.warning));
        has_tags = true;
    }
    for tag in p.tags().into_iter().take(3) {
        tags = tags.child(tag_pill(ui, tag));
        has_tags = true;
    }
    if p.bookmarked {
        tags = tags.child(status_pill(ui, "Bookmarked", ui.accent_text()));
        has_tags = true;
    }

    let mut meta_parts: Vec<String> = Vec::new();
    if let Some(n) = p.number_of_reports_for_user {
        meta_parts.push(format!("{n} report{}", if n == 1 { "" } else { "s" }));
    }
    if let Some(n) = p.number_of_valid_reports_for_user {
        meta_parts.push(format!("{n} valid"));
    }
    if let Some(amount) = p.bounty_earned_for_user {
        meta_parts.push(format_money(amount, p.currency.as_deref().unwrap_or("USD")));
    }

    let mut body = col()
        .w_full()
        .gap(S3)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(S3)
                .child(program_logo(ui, s, p, 36.0))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(2.0)
                        .child(
                            text(p.display_name_ref())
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
                ),
        );
    if has_tags {
        body = body.child(tags);
    }
    if !meta_parts.is_empty() {
        body = body.child(
            text(meta_parts.join(" · "))
                .font(ui.ty.caption())
                .color(ui.text2())
                .truncate(),
        );
    }

    card_tap(
        ui,
        format!("Open program {}: {}", p.handle, p.display_name_ref()),
        move |s, tx| {
            s.open_program(&handle);
            tx.haptic(Haptic::Selection);
        },
        body,
    )
    .key(format!("card-open-program-{}", p.handle))
}

pub fn notification_row(ui: &Ui, s: &State, n: &Notification, unread: bool) -> El {
    let id = n.id.clone();
    let route = n.route();
    let title = n.title();
    let mut row_el = row()
        .w_full()
        .min_h(64.0)
        .px(S4)
        .py(S3)
        .gap(S3)
        .items_start()
        .fill(if unread { ui.p.surface2 } else { Color::TRANSPARENT })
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
        });
    if let Some(program_name) = &n.program_name {
        if let Some(p) = s.program_by_name(program_name) {
            row_el = row_el.child(program_logo(ui, s, p, 32.0));
        }
    }
    row_el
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
                .radius(R_MD)
                .fill(if unread { ui.p.accent } else { Color::TRANSPARENT }),
        )
}

pub fn status_banners(s: &State, ui: &Ui) -> Option<El> {
    let mut items: Vec<El> = Vec::new();
    if !s.online {
        items.push(banner(
            ui,
            if s.last_sync.is_some() {
                "Offline · showing cached data"
            } else {
                "Offline"
            },
            ui.p.warning,
            None,
        ));
    }
    if s.auth_expired {
        items.push(banner(
            ui,
            "API token not accepted",
            ui.danger_text(),
            Some(link_button(ui, "Reconnect", |s, tx| {
                s.open_connect();
                tx.haptic(Haptic::Selection);
            })),
        ));
    } else if let Some(err) = &s.sync_error {
        let message = if s.last_sync.is_some() {
            format!("Couldn't refresh · {}", err.title())
        } else {
            format!("Couldn't sync · {}", err.title())
        };
        items.push(banner(
            ui,
            &message,
            ui.p.warning,
            Some(link_button(ui, "Retry", |s, tx| {
                s.start_sync();
                tx.haptic(Haptic::Selection);
            })),
        ));
    }
    if let Some(info) = s.available_update() {
        if !s.update_banner_dismissed {
            let message = format!(
                "Update available · v{} · You have v{}",
                info.version,
                crate::update::current_version()
            );
            let action = row()
                .gap(S2)
                .center_y()
                .child(link_button(ui, "Update", |s, tx| {
                    s.open_update_sheet();
                    tx.haptic(Haptic::Selection);
                }))
                .child(link_button(ui, "Dismiss", |s, tx| {
                    s.dismiss_update_banner();
                    tx.haptic(Haptic::Selection);
                }));
            items.push(banner(ui, &message, ui.p.accent, Some(action)));
        }
    }
    if s.syncing && s.last_sync.is_none() {
        items.push(banner_with(
            ui,
            spinner(ui, 16.0, ui.p.accent),
            "Syncing…",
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
    label: &str,
    value: &str,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    card_tap(
        ui,
        format!("{label}: {value}"),
        handler,
        col()
            .w_full()
            .gap(S1)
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
    )
    .key(format!("card-quick-{}", crate::ui::slug(label)))
}
