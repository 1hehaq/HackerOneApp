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

pub use app::{State, start};

rune::android_main!(app::start);
