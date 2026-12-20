#![recursion_limit = "256"]
//! Auth context + route guards + theme/density persistence host.

pub mod app;
pub mod server;
pub mod models;
pub mod entities;
pub mod i18n;
pub mod api;
pub mod layout;
mod theme_prefs;
pub mod components;
pub mod pages;
#[cfg(feature = "ssr")]
pub mod grpc;
#[cfg(feature = "ssr")]
pub mod security;
#[cfg(feature = "ssr")]
pub mod tls;

#[cfg(feature = "ssr")]
pub mod proto {
    tonic::include_proto!("aura.control.v1");
}

#[cfg(feature = "ssr")]
pub mod anima_proto {
    tonic::include_proto!("anima.v1");
}

pub use app::{shell, App};

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    _ = console_log::init_with_level(log::Level::Debug);

    std::panic::set_hook(Box::new(|info| {
        orbital::hide_boot_loader();
        console_error_panic_hook::hook(info);
    }));

    leptos::mount::hydrate_body(App);
    orbital::hide_boot_loader();
}
