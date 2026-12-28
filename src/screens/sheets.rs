use rune::{El, Haptic, HapticOutcome, ScrollSpec, Tx, col, el, icon, row, text};

use crate::icons;
use crate::state::{InboxSort, ProgramTab, Sheet, State, ToastKind};
use crate::theme::*;
use crate::ui::{
    ButtonKind, Insets, action_row, button, icon_button, section_label, sheet_transition,
};

const RUNE_LICENSE: &str = include_str!("../../assets/licenses/RUNE-LICENSE.txt");
const LUCIDE_LICENSE: &str = include_str!("../../assets/icons/LICENSE-LUCIDE.txt");
const OFL_UNBOUNDED: &str = include_str!("../../assets/fonts/OFL-Unbounded.txt");
const OFL_ONEST: &str = include_str!("../../assets/fonts/OFL-Onest.txt");
const OFL_MARTIAN: &str = include_str!("../../assets/fonts/OFL-MartianMono.txt");

fn option_row(
    ui: &Ui,
    ic: &'static rune::Icon,
    label: &str,
    selected: bool,
    handler: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    action_row(
        ui,
        ic,
        label,
        if selected { ui.accent_text() } else { ui.text2() },
        selected.then(|| icon(&icons::CHECK, 16.0).color(ui.accent_text())),
        handler,
    )
    .role("option")
    .checked(selected)
    .a11y_selected(selected)
}

fn close_button(ui: &Ui) -> El {
    icon_button(ui, &icons::X, "Close", |s, tx| {
        s.sheet = None;
        tx.haptic(Haptic::Selection);
    })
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
        .child(close_button(ui))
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
                .radius(R_PILL)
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
                .child(option_row(ui, &icons::CLOCK, "Recent activity", s.inbox_sort == InboxSort::Recent, |s, tx| {
                    s.inbox_sort = InboxSort::Recent;
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(option_row(
                    ui,
                    &icons::CALENDAR,
                    "Submitted date",
                    s.inbox_sort == InboxSort::Submitted,
                    |s, tx| {
                        s.inbox_sort = InboxSort::Submitted;
                        s.sheet = None;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(option_row(
                    ui,
                    &icons::DOLLAR_SIGN,
                    "Bounty amount",
                    s.inbox_sort == InboxSort::Bounty,
                    |s, tx| {
                        s.inbox_sort = InboxSort::Bounty;
                        s.sheet = None;
                        tx.haptic(Haptic::Selection);
                    },
                ));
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
                .child(action_row(ui, &icons::COPY, "Copy report ID", ui.accent_text(), None, move |s, tx| {
                    s.copy_text(tx, &id_copy, "Report ID");
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(action_row(ui, &icons::LINK, "Copy report link", ui.accent_text(), None, move |s, tx| {
                    s.copy_text(tx, &format!("https://hackerone.com/reports/{id_link}"), "Report link");
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(action_row(
                    ui,
                    &icons::EXTERNAL_LINK,
                    "Open on HackerOne",
                    ui.accent_text(),
                    None,
                    move |s, tx| {
                        s.open_external(tx, &format!("https://hackerone.com/reports/{id_open}"));
                        s.sheet = None;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(action_row(
                    ui,
                    &icons::REFRESH_CW,
                    "Refresh report",
                    ui.text2(),
                    None,
                    move |s, tx| {
                        s.reload_report(&id_refresh);
                        s.sheet = None;
                        s.toast("Refreshing report…", ToastKind::Info);
                        tx.haptic(Haptic::Selection);
                    },
                ));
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
                .child(action_row(ui, &icons::COPY, "Copy program handle", ui.accent_text(), None, move |s, tx| {
                    s.copy_text(tx, &h_copy, "Program handle");
                    s.sheet = None;
                    tx.haptic(Haptic::Selection);
                }))
                .child(action_row(
                    ui,
                    &icons::EXTERNAL_LINK,
                    "Open on HackerOne",
                    ui.accent_text(),
                    None,
                    move |s, tx| {
                        s.open_external(tx, &format!("https://hackerone.com/{h_open}"));
                        s.sheet = None;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(action_row(
                    ui,
                    &icons::TARGET,
                    "Open scope",
                    ui.accent_text(),
                    None,
                    move |s, tx| {
                        s.open_program_tab(&h_scope, ProgramTab::Scope);
                        s.sheet = None;
                        tx.haptic(Haptic::Selection);
                    },
                ))
                .child(action_row(
                    ui,
                    &icons::REFRESH_CW,
                    "Refresh program",
                    ui.text2(),
                    None,
                    move |s, tx| {
                        s.reload_program(&h_refresh);
                        s.sheet = None;
                        s.toast("Refreshing program…", ToastKind::Info);
                        tx.haptic(Haptic::Selection);
                    },
                ));
            (title, body)
        }
        Sheet::TokenHelp => {
            let title = "API token help".to_string();
            let body = col()
                .w_full()
                .gap(S3)
                .child(paragraph(
                    ui,
                    "This client authenticates directly to HackerOne with HTTP Basic auth: your username plus a personal API token.",
                ))
                .child(numbered_step(ui, "1", "Sign in to HackerOne and open Settings → API Token."))
                .child(numbered_step(ui, "2", "Create a new token and copy it immediately — HackerOne shows it once."))
                .child(numbered_step(ui, "3", "Paste the token here. Creating a new token revokes the previous one."))
                .child(paragraph(
                    ui,
                    "The token is stored in the operating system credential store and is never logged or sent anywhere except api.hackerone.com.",
                ))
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
                .child(paragraph(
                    ui,
                    "This removes your API token from the OS credential store and erases cached reports and notifications on this device.",
                ))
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
                    "This client checks for new activity while the app is open and posts local notifications on this device. HackerOne does not provide remote push for personal API tokens, so notifications do not arrive while the app is closed.",
                ))
                .child(paragraph(
                    ui,
                    "Notification content follows HackerOne's content tier. Minimal or no-content notifications only say that an update is available.",
                ))
                .child(
                    button(ui, "Got it", ButtonKind::Primary, |s, tx| {
                        s.sheet = None;
                        tx.haptic(Haptic::Selection);
                    })
                    .w_full(),
                );
            (title, body)
        }
        Sheet::AttachmentWarning(url) => {
            let title = "Open attachment?".to_string();
            let url_open = url.clone();
            let body = col()
                .w_full()
                .gap(S3)
                .child(paragraph(
                    ui,
                    "This file type can run code or render active content. Only open it if you trust the source. It will open in your browser.",
                ))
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
                            button(ui, "Open in browser", ButtonKind::Danger, move |s, tx| {
                                s.open_external(tx, &url_open);
                                s.sheet = None;
                                tx.haptic(Haptic::Selection);
                            })
                            .grow(1.0),
                        ),
                );
            (title, body)
        }
        Sheet::About => {
            let title = "Open source licenses".to_string();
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
                .child(paragraph(
                    ui,
                    "This client is built with open-source software and fonts. Full license texts are included below.",
                ))
                .child(license_block("Rune Framework · MIT", RUNE_LICENSE))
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
        .border(1.0, ui.p.border_strong)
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
