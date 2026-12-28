use rune::{Color, Cx, El, el};

use crate::dither;
use crate::screens;
use crate::state::{Screen, State};
use crate::theme::{MOTION, Palette, Ui};
use crate::ui::{Insets, enter_transition, screen_root};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let [top, right, bottom, left] = cx.safe_area();
    let insets = Insets { top, right, bottom, left, keyboard: cx.keyboard_inset() };
    let mut ui = Ui::new(
        s.is_dark(cx.system_dark()),
        cx.system_text_scale(),
        cx.is_reduced_motion() || s.settings.reduce_motion,
        cx.system_increased_contrast(),
        cx.touch_controls(),
        s.settings.font == "system",
    );
    ui.compact = s.settings.compact;
    let void_screen = s.booting
        || s.privacy_cover
        || s.locked
        || matches!(s.screen, Screen::Onboarding(_));
    if void_screen {
        ui.p = Palette::dark();
    }
    let (width, height) = cx.window_size();

    let content = if s.booting {
        screens::overlays::splash(s, &ui, width, height)
    } else if s.privacy_cover || s.locked {
        screens::overlays::privacy_cover(s, &ui)
    } else {
        match &s.screen {
            Screen::Onboarding(step) => screen_root(
                &ui,
                format!(
                    "onboarding-{}",
                    match step {
                        crate::state::OnboardingStep::Welcome => "welcome",
                        crate::state::OnboardingStep::Connect => "connect",
                        crate::state::OnboardingStep::Permissions => "permissions",
                    }
                ),
                screens::onboarding::onboarding(s, &ui, insets, *step, width, height),
            ),
            Screen::Connect => screen_root(&ui, "connect", screens::connect::connect(s, &ui, insets)),
            Screen::Home => screen_root(&ui, "home", screens::home::home(s, &ui, insets)),
            Screen::Inbox => screen_root(&ui, "inbox", screens::inbox::inbox(s, &ui, insets)),
            Screen::Report(id) => screen_root(
                &ui,
                format!("report-{id}"),
                screens::report::report(s, &ui, insets, id),
            ),
            Screen::Notifications => screen_root(
                &ui,
                "notifications",
                screens::notifications::notifications(s, &ui, insets),
            ),
            Screen::Programs => screen_root(&ui, "programs", screens::programs::programs(s, &ui, insets)),
            Screen::Program(handle) => screen_root(
                &ui,
                format!("program-{handle}"),
                screens::program::program(s, &ui, insets, handle),
            ),
            Screen::Earnings => screen_root(
                &ui,
                "earnings",
                screens::account::earnings(s, &ui, insets),
            ),
            Screen::Profile => screen_root(&ui, "profile", screens::account::profile(s, &ui, insets)),
            Screen::Settings => screen_root(&ui, "settings", screens::account::settings(s, &ui, insets)),
            Screen::Search => screen_root(&ui, "search", screens::discover::search(s, &ui, insets)),
            Screen::Invitations => screen_root(
                &ui,
                "invitations",
                screens::discover::invitations(s, &ui, insets),
            ),
            Screen::Hacktivity => screen_root(
                &ui,
                "hacktivity",
                screens::discover::hacktivity(s, &ui, insets),
            ),
            Screen::HacktivityDetail(id) => screen_root(
                &ui,
                format!("hacktivity-{id}"),
                screens::discover::hacktivity_detail(s, &ui, insets, id),
            ),
            Screen::Intents => screen_root(&ui, "intents", screens::discover::intents(s, &ui, insets)),
            Screen::About => screen_root(&ui, "about", screens::account::about(s, &ui, insets)),
        }
    };

    let mut root = el().w_full().h_full().fill(ui.p.bg);
    if void_screen {
        root = root.child(dither::background(1.0, 0.0, Color::WHITE));
    } else {
        root = root.child(dither::background(0.55, 0.45, ui.p.text));
        root = root.child(
            el()
                .key("dither-fade")
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .linear_gradient(
                    180.0,
                    [
                        (0.0, ui.p.bg.alpha(0.55)),
                        (0.35, ui.p.bg.alpha(0.15)),
                        (0.65, ui.p.bg.alpha(0.15)),
                        (1.0, ui.p.bg.alpha(0.65)),
                    ],
                )
                .a11y_hidden(),
        );
    }
    let mut content = el()
        .key(format!("screen-wrap-{}", s.nav_epoch))
        .w_full()
        .h_full()
        .child(content);
    if !ui.reduced_motion {
        content = content.motion(MOTION).transition(enter_transition());
    }
    root = root.child(content);

    if !s.booting && !s.privacy_cover && !s.locked {
        if let Some(toast) = screens::overlays::toast_overlay(s, &ui, insets) {
            root = root.child(toast);
        }
        if let Some(sheet) = screens::sheets::sheet_overlay(s, &ui, insets, height) {
            root = root.child(sheet);
        }
    }

    root
}
