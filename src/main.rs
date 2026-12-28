#![forbid(unsafe_code)]

mod api;
mod dither;
mod app;
mod icons;
mod markdown;
mod models;
mod screens;
mod state;
mod storage;
mod theme;
mod ui;
mod update;
mod view;

fn main() {
    app::start();
}
