pub mod i18n;
pub mod pdf;
pub mod pdf_without_bold;
pub mod state;
pub mod tabs;
pub mod view;

use dioxus::prelude::*;
use state::{use_app_state, persist};

pub fn app() -> Element {
    let state = use_app_state();

    // Auto-save every signal change to localStorage.
    // Reading each signal inside the effect subscribes to it,
    // so the effect re-runs whenever any of them changes.
    use_effect(move || {
        persist(&state);
    });

    // Restore scroll position after reload (one-shot)
    use_effect(|| {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.session_storage() {
                if let Ok(Some(val)) = storage.get_item("filter_scroll_y") {
                    let _ = storage.remove_item("filter_scroll_y");
                    if let Ok(scroll_top) = val.parse::<f64>() {
                        if let Some(el) = window.document()
                            .and_then(|d| d.get_element_by_id("main-scroll-container"))
                        {
                            el.set_scroll_top(scroll_top as i32);
                        }
                    }
                }
            }
        }
    });

    rsx! { link { rel: "stylesheet", href: "main.css" } {view::render_app(state)} }
}
