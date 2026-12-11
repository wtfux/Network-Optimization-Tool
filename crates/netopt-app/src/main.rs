// Hide the extra Windows console window in release builds while keeping stdout logs in debug runs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod assets;
mod components;
mod shell;
mod state;
mod theme;
mod views;

use crate::actions::bind_default_keys;
use crate::assets::EmbeddedAssets;
use crate::shell::NetOptShell;
use crate::state::AppStore;
use crate::theme::{AppTheme, BackdropMaterial, CatppuccinFlavor};
use gpui::{
    App, Bounds, SharedString, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size,
};
use gpui_platform::application;
use netopt_win::WindowsBackend;
use std::sync::Arc;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    application()
        .with_assets(EmbeddedAssets)
        .run(|cx: &mut App| {
            let backdrop = BackdropMaterial::Mica;
            cx.set_global(AppTheme::build(CatppuccinFlavor::Mocha, backdrop));
            bind_default_keys(cx);

            let backend = Arc::new(WindowsBackend::new());
            let store = cx.new(|_| AppStore::new(backend));

            let bounds = Bounds::centered(None, size(px(1260.0), px(940.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(900.0), px(620.0))),
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("NOT — Network Optimization Tool")),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                window_background: backdrop.to_gpui(),
                ..Default::default()
            };

            cx.open_window(options, move |window, cx| {
                cx.new(|cx| NetOptShell::new(store.clone(), window, cx))
            })
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
