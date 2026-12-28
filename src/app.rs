use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use rune::{App, AppSpec, ColorScheme, WindowHandle};

use crate::state;
use crate::view;

pub use crate::state::State;

pub fn start() {
    #[cfg(target_os = "android")]
    if let Some(dir) = rune::android::files_dir() {
        let raw = std::fs::read_to_string(dir.join("notification_icon_id"));
        if let Ok(raw) = raw {
            if let Ok(id) = raw.trim().parse::<i32>() {
                rune_notify::android::set_small_icon(id);
            }
        }
    }
    let _ = rune_notify::register(&rune_notify::Identity::new("dev.researcher.app", "HackerOne"));

    let (click_tx, click_rx) = mpsc::channel::<(String, String)>();
    let click_tx = Arc::new(Mutex::new(click_tx));
    rune_notify::on_click(move |click| {
        let route = click
            .get("route")
            .map(|s| s.to_string())
            .unwrap_or_else(|| "notifications".to_string());
        if let Ok(tx) = click_tx.lock() {
            let _ = tx.send((route, click.id.clone()));
        }
    });

    let spec = AppSpec::<State> {
        fonts: &[
            include_bytes!("../assets/fonts/Unbounded.ttf"),
            include_bytes!("../assets/fonts/Onest.ttf"),
            include_bytes!("../assets/fonts/MartianMono.ttf"),
        ],
        families: ("Onest", "Martian Mono"),
        setup: Some(state::setup),
        poll: Some(state::poll),
        on_key: Some(state::on_key),
        ..AppSpec::without_init("HackerOne", (390.0, 844.0), view::view)
    };

    let app = App::new(spec).color_scheme(ColorScheme::Dark);
    let handle = app.handle();
    let window_slot: Arc<Mutex<Option<WindowHandle>>> = Arc::new(Mutex::new(None));
    let window_for_ready = window_slot.clone();

    app.init(move || State::new(handle.clone(), window_slot.clone(), click_rx))
        .on_ready(move |w: &WindowHandle| {
            if let Ok(mut guard) = window_for_ready.lock() {
                *guard = Some(w.clone());
            }
        })
        .on_visibility(state::on_visibility)
        .on_focus(state::on_focus)
        .on_network_change(state::on_network_change)
        .on_open_url(state::on_open_url)
        .on_back_gesture(state::on_back_gesture)
        .exclude_from_capture(true)
        .run();
}
