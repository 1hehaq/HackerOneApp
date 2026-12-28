use rune::{El, Haptic, HapticOutcome, ScrollSpec, Tx, col, el, row, text};

use crate::state::{
    HacktivitySort, InboxSort, ProgramSort, ProgramTab, Sheet, State, TestNotificationKind, ToastKind,
};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, action_row, button, link_button, section_label, setting_row, sheet_transition,
};

const RUNE_LICENSE: &str = include_str!("../../assets/licenses/RUNE-LICENSE.txt");
const LUCIDE_LICENSE: &str = include_str!("../../assets/icons/LICENSE-LUCIDE.txt");
const HIGHLIGHTS_LICENSE: &str = include_str!("../../assets/licenses/HIGHLIGHTS-LICENSE.txt");
const OFL_UNBOUNDED: &str = include_str!("../../assets/fonts/OFL-Unbounded.txt");
const OFL_ONEST: &str = include_str!("../../assets/fonts/OFL-Onest.txt");
const OFL_MARTIAN: &str = include_str!("../../assets/fonts/OFL-MartianMono.txt");

fn option_row(
    ui: &Ui,
    label: &str,
    selected: bool,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    action_row(
        ui,
        label,
        if selected { ui.accent_text() } else { ui.text2() },
        selected.then(|| text("Selected").font(ui.ty.caption()).color(ui.accent_text())),
        handler,
    )
    .role("option")
    .checked(selected)
    .a11y_selected(selected)
}

fn sheet_header(ui: &Ui, title: &str) -> El {
    row()
        .w_full()
        .center_y()
        .justify_between()
        .gap(S3)
        .child(
            text(title)
                .font(ui.ty.section())
                .color(ui.p.text)
                .grow(1.0)
                .min_w(0.0)
                .wrap(),
        )
        .child(link_button(ui, "Close", |s, tx| {
            s.sheet = None;
            tx.haptic(Haptic::Selection);
        }))
}

fn paragraph(ui: &Ui, body: &str) -> El {
    text(body)
        .font(ui.ty.body_small())
        .color(ui.text2())
        .wrap()
}

fn numbered_step(ui: &Ui, n: &str, body: &str) -> El {
    row()
        .w_full()
        .gap(S3)
        .items_start()
        .child(
            el()
                .size(24.0, 24.0)
                .radius(R_MD)
                .fill(ui.p.surface2)
                .center()
                .child(text(n).font(ui.ty.mono_small()).color(ui.accent_text())),
        )
        .child(
            text(body)
                .font(ui.ty.caption())
                .color(ui.text2())
                .grow(1.0)
                .min_w(0.0)
                .wrap(),
        )
}

pub fn sheet_overlay(s: &State, ui: &Ui, insets: Insets, height: f32) -> Option<El> {
    let sheet = s.sheet.as_ref()?;
    let (title, body): (String, El) = match sheet {
        Sheet::Sort => {
            let title = "Sort reports".to_string();
            let body = col()
                .w_full()
                .gap(S2)
                .child(option_row(ui, InboxSort::Recent.label(), s.inbox_sort == InboxSort::Recent, |s, tx| {
                    s.inbox_sort = InboxSort::Recent;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, InboxSort::Newest.label(), s.inbox_sort == InboxSort::Newest, |s, tx| {
                    s.inbox_sort = InboxSort::Newest;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, InboxSort::Oldest.label(), s.inbox_sort == InboxSort::Oldest, |s, tx| {
                    s.inbox_sort = InboxSort::Oldest;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, InboxSort::Bounty.label(), s.inbox_sort == InboxSort::Bounty, |s, tx| {
                    s.inbox_sort = InboxSort::Bounty;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, InboxSort::Severity.label(), s.inbox_sort == InboxSort::Severity, |s, tx| {
                    s.inbox_sort = InboxSort::Severity;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, InboxSort::Status.label(), s.inbox_sort == InboxSort::Status, |s, tx| {
                    s.inbox_sort = InboxSort::Status;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, InboxSort::Title.label(), s.inbox_sort == InboxSort::Title, |s, tx| {
                    s.inbox_sort = InboxSort::Title;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }));
            (title, body)
        }
        Sheet::ProgramSort => {
            let title = "Sort programs".to_string();
            let body = col()
                .w_full()
                .gap(S2)
                .child(option_row(ui, ProgramSort::Name.label(), s.program_sort == ProgramSort::Name, |s, tx| {
                    s.program_sort = ProgramSort::Name;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, ProgramSort::Newest.label(), s.program_sort == ProgramSort::Newest, |s, tx| {
                    s.program_sort = ProgramSort::Newest;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, ProgramSort::Reports.label(), s.program_sort == ProgramSort::Reports, |s, tx| {
                    s.program_sort = ProgramSort::Reports;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, ProgramSort::Earned.label(), s.program_sort == ProgramSort::Earned, |s, tx| {
                    s.program_sort = ProgramSort::Earned;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, ProgramSort::Bookmarked.label(), s.program_sort == ProgramSort::Bookmarked, |s, tx| {
                    s.program_sort = ProgramSort::Bookmarked;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, ProgramSort::Gateway.label(), s.program_sort == ProgramSort::Gateway, |s, tx| {
                    s.program_sort = ProgramSort::Gateway;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }));
            (title, body)
        }
        Sheet::HacktivitySort => {
            let title = "Sort hacktivity".to_string();
            let body = col()
                .w_full()
                .gap(S2)
                .child(option_row(ui, HacktivitySort::Newest.label(), s.hacktivity_sort == HacktivitySort::Newest, |s, tx| {
                    s.hacktivity_sort = HacktivitySort::Newest;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, HacktivitySort::Oldest.label(), s.hacktivity_sort == HacktivitySort::Oldest, |s, tx| {
                    s.hacktivity_sort = HacktivitySort::Oldest;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, HacktivitySort::HighestBounty.label(), s.hacktivity_sort == HacktivitySort::HighestBounty, |s, tx| {
                    s.hacktivity_sort = HacktivitySort::HighestBounty;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, HacktivitySort::LowestBounty.label(), s.hacktivity_sort == HacktivitySort::LowestBounty, |s, tx| {
                    s.hacktivity_sort = HacktivitySort::LowestBounty;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, HacktivitySort::Severity.label(), s.hacktivity_sort == HacktivitySort::Severity, |s, tx| {
                    s.hacktivity_sort = HacktivitySort::Severity;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, HacktivitySort::Votes.label(), s.hacktivity_sort == HacktivitySort::Votes, |s, tx| {
                    s.hacktivity_sort = HacktivitySort::Votes;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, HacktivitySort::Title.label(), s.hacktivity_sort == HacktivitySort::Title, |s, tx| {
                    s.hacktivity_sort = HacktivitySort::Title;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(ui, HacktivitySort::Program.label(), s.hacktivity_sort == HacktivitySort::Program, |s, tx| {
                    s.hacktivity_sort = HacktivitySort::Program;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }));
            (title, body)
        }
        Sheet::ReportActions(id) => {
            let title = format!("Report #{id}");
            let id_copy = id.clone();
            let id_link = id.clone();
            let id_open = id.clone();
            let id_refresh = id.clone();
            let body = col()
                .w_full()
                .gap(S2)
                .child(action_row(ui, "Copy report ID", ui.accent_text(), None, move |s, tx| {
                    s.copy_text(tx, &id_copy, "Report ID");
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(action_row(ui, "Copy report link", ui.accent_text(), None, move |s, tx| {
                    s.copy_text(tx, &format!("https://hackerone.com/reports/{id_link}"), "Report link");
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(action_row(ui, "Open on HackerOne", ui.accent_text(), None, move |s, tx| {
                    s.open_external(tx, &format!("https://hackerone.com/reports/{id_open}"));
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(action_row(ui, "Refresh report", ui.text2(), None, move |s, tx| {
                    s.reload_report(&id_refresh);
                    s.sheet = None;
                    s.toast("Refreshing report…", ToastKind::Info);
                    tx.haptic(Haptic::Selection);
                }));
            (title, body)
        }
        Sheet::ProgramActions(handle) => {
            let title = format!("@{handle}");
            let h_copy = handle.clone();
            let h_open = handle.clone();
            let h_scope = handle.clone();
            let h_refresh = handle.clone();
            let body = col()
                .w_full()
                .gap(S2)
                .child(action_row(ui, "Copy program handle", ui.accent_text(), None, move |s, tx| {
                    s.copy_text(tx, &h_copy, "Program handle");
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(action_row(ui, "Open on HackerOne", ui.accent_text(), None, move |s, tx| {
                    s.open_external(tx, &format!("https://hackerone.com/{h_open}"));
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(action_row(ui, "Open scope", ui.accent_text(), None, move |s, tx| {
                    s.open_program_tab(&h_scope, ProgramTab::Scope);
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(action_row(ui, "Refresh program", ui.text2(), None, move |s, tx| {
                    s.reload_program(&h_refresh);
                    s.sheet = None;
                    s.toast("Refreshing program…", ToastKind::Info);
                    tx.haptic(Haptic::Selection);
                }));
            (title, body)
        }
        Sheet::TokenHelp => {
            let title = "API token".to_string();
            let body = col()
                .w_full()
                .gap(S3)
                .child(numbered_step(ui, "1", "HackerOne → Settings → API Token."))
                .child(numbered_step(ui, "2", "Create a token and copy it."))
                .child(numbered_step(ui, "3", "Paste it here."))
                .child(paragraph(ui, "Stored on this device only."))
                .child(
                    button(ui, "Got it", ButtonKind::Primary, |s, tx| {
                        s.sheet = None;
                        tx.haptic(Haptic::Selection);
                    })
                    .w_full(),
                );
            (title, body)
        }
        Sheet::DisconnectConfirm => {
            let title = "Disconnect?".to_string();
            let body = col()
                .w_full()
                .gap(S3)
                .child(paragraph(ui, "Removes your token and local cache."))
                .child(
                    row()
                        .w_full()
                        .gap(S2)
                        .child(
                            button(ui, "Cancel", ButtonKind::Secondary, |s, tx| {
                                s.sheet = None;
                                tx.haptic(Haptic::Selection);
                            })
                            .grow(1.0),
                        )
                        .child(
                            button(ui, "Disconnect", ButtonKind::Danger, |s, tx| {
                                s.disconnect();
                                s.sheet = None;
                                tx.haptic(Haptic::Notify(HapticOutcome::Success));
                            })
                            .grow(1.0),
                        ),
                );
            (title, body)
        }
        Sheet::NotificationHelp => {
            let title = "Notifications".to_string();
            let body = col()
                .w_full()
                .gap(S3)
                .child(paragraph(
                    ui,
                    "Checks for new activity while open, and in the background about every 15 minutes. No remote push with API tokens.",
                ))
                .child(paragraph(ui, "Content follows HackerOne's notification tier."))
                .child(
                    button(ui, "Got it", ButtonKind::Primary, |s, tx| {
                        s.sheet = None;
                        tx.haptic(Haptic::Selection);
                    })
                    .w_full(),
                );
            (title, body)
        }
        Sheet::TestNotifications => {
            let title = "Test burner".to_string();
            let mut body = col()
                .w_full()
                .gap(S2)
                .child(
                    button(ui, "Send all", ButtonKind::Primary, |s, tx| {
                        s.post_all_test_notifications();
                        tx.haptic(Haptic::Selection);
                    })
                    .w_full(),
                )
                .child(paragraph(
                    ui,
                    "Posts local notifications with realistic program content and the H1 mark. Tap a type to preview it.",
                ));
            for kind in TestNotificationKind::ALL {
                body = body.child(setting_row(
                    ui,
                    kind.label(),
                    Some(kind.description()),
                    text("Send").font(ui.ty.caption_medium()).color(ui.accent_text()),
                    move |s, tx| {
                        s.post_test_notification_kind(kind);
                        tx.haptic(Haptic::Selection);
                    },
                ));
            }
            (title, body)
        }
        Sheet::AttachmentWarning(url) => {
            let title = "Open attachment?".to_string();
            let url_open = url.clone();
            let body = col()
                .w_full()
                .gap(S3)
                .child(paragraph(ui, "This file can run code. Open in browser?"))
                .child(
                    row()
                        .w_full()
                        .gap(S2)
                        .child(
                            button(ui, "Cancel", ButtonKind::Secondary, |s, tx| {
                                s.sheet = None;
                                tx.haptic(Haptic::Selection);
                            })
                            .grow(1.0),
                        )
                        .child(
                            button(ui, "Open", ButtonKind::Danger, move |s, tx| {
                                s.open_external(tx, &url_open);
                                s.sheet = None;
                                tx.haptic(Haptic::Selection);
                            })
                            .grow(1.0),
                        ),
                );
            (title, body)
        }
        Sheet::UpdateAvailable => {
            let current = crate::update::current_version();
            let info = s.available_update().cloned();
            let title = match &info {
                Some(info) => format!("Update available · v{}", info.version),
                None => "Update available".to_string(),
            };
            let body = if let Some(info) = info {
                let version = info.version.clone();
                let notes = info.notes.clone();
                let published = info.published_at.clone();
                let mut content = col()
                    .w_full()
                    .gap(S3)
                    .child(
                        text(format!("Version v{version} is available"))
                            .font(ui.ty.card_title())
                            .color(ui.p.text)
                            .wrap(),
                    )
                    .child(
                        text(format!("You're on v{current}"))
                            .font(ui.ty.caption())
                            .color(ui.text2()),
                    );
                if let Some(date) = published {
                    content = content.child(
                        text(format!("Published {date}"))
                            .font(ui.ty.caption())
                            .color(ui.text3()),
                    );
                }
                if notes.trim().is_empty() {
                    content = content.child(paragraph(ui, "See the release page for details."));
                } else {
                    content = content.child(
                        col()
                            .w_full()
                            .padding(S3)
                            .radius(R_MD)
                            .fill(ui.p.surface2)
                            .child(
                                text(notes)
                                    .font(ui.ty.body_small())
                                    .color(ui.text2())
                                    .wrap()
                                    .selectable(true),
                            ),
                    );
                }
                content.child(
                    row()
                        .w_full()
                        .gap(S2)
                        .child(
                            button(ui, "Later", ButtonKind::Secondary, |s, tx| {
                                s.sheet = None;
                                s.update_prompted = true;
                                tx.haptic(Haptic::Selection);
                            })
                            .grow(1.0),
                        )
                        .child(
                            button(ui, "Update", ButtonKind::Primary, |s, tx| {
                                if let Some(url) = s.update_target_url() {
                                    s.open_external(tx, &url);
                                }
                                s.sheet = None;
                                s.update_prompted = true;
                                tx.haptic(Haptic::Selection);
                            })
                            .grow(1.0),
                        ),
                )
            } else {
                col()
                    .w_full()
                    .gap(S3)
                    .child(paragraph(ui, "You're on the latest version."))
                    .child(
                        button(ui, "Close", ButtonKind::Primary, |s, tx| {
                            s.sheet = None;
                            tx.haptic(Haptic::Selection);
                        })
                        .w_full(),
                    )
            };
            (title, body)
        }
        Sheet::About => {
            let title = "Licenses".to_string();
            let license_block = |label: &str, text_body: &str| {
                col()
                    .w_full()
                    .gap(S2)
                    .child(section_label(ui, label))
                    .child(
                        text(text_body.to_string())
                            .font(ui.ty.mono_small())
                            .color(ui.text2())
                            .wrap()
                            .selectable(true),
                    )
            };
            let body = col()
                .w_full()
                .gap(S4)
                .child(license_block("Rune Framework · MIT", RUNE_LICENSE))
                .child(license_block("Rune Highlights · MIT AND Apache-2.0", HIGHLIGHTS_LICENSE))
                .child(license_block("Lucide icons · ISC", LUCIDE_LICENSE))
                .child(license_block("Unbounded · SIL OFL 1.1", OFL_UNBOUNDED))
                .child(license_block("Onest · SIL OFL 1.1", OFL_ONEST))
                .child(license_block("Martian Mono · SIL OFL 1.1", OFL_MARTIAN))
                .child(
                    button(ui, "Close", ButtonKind::Secondary, |s, tx| {
                        s.sheet = None;
                        tx.haptic(Haptic::Selection);
                    })
                    .w_full(),
                );
            (title, body)
        }
    };

    let available = (height - insets.top - insets.bottom - S6).max(240.0);
    let max_h = (available * 0.92).min(height * 0.9);
    let mut panel = col()
        .w_full()
        .max_w(520.0)
        .max_h(max_h)
        .fill(ui.p.surface)
        .radius(R_XL)
        .border(BORDER, ui.p.border_strong)
        .shadow(8.0, 32.0, ui.p.shadow)
        .clip_rounded(R_XL)
        .padding(S5)
        .gap(S4)
        .role("dialog")
        .label(title.clone())
        .a11y_modal()
        .modal(true, |s: &mut State| {
            s.sheet = None;
        })
        .child(sheet_header(ui, &title))
        .child(
            col()
                .w_full()
                .max_h((max_h - 120.0).max(120.0))
                .scroll(ScrollSpec { stick_bottom: false })
                .child(body),
        );
    if !ui.reduced_motion {
        panel = panel.transition(sheet_transition());
    }

    Some(
        col()
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .fill(ui.p.scrim)
            .justify_end()
            .items_center()
            .pb(insets.bottom.max(insets.keyboard) + S3)
            .pl(insets.left + S3)
            .pr(insets.right + S3)
            .child(panel),
    )
}
