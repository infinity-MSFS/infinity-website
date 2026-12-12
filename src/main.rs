mod api;
mod app;
mod auth;
mod background;
mod brand;
mod components;
mod docs;
mod manual;
mod nav;
mod pages;
mod platform;
mod state;
mod store;

fn main() {
    // Built for this machine instead of the browser, it makes the manuals the
    // aircraft show. See `scripts/publish-manual.ps1`.
    #[cfg(not(target_arch = "wasm32"))]
    if let [_, id, date, out] = &std::env::args().collect::<Vec<_>>()[..] {
        if let Err(e) = manual::export(id, date, out.as_ref()) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }

    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
