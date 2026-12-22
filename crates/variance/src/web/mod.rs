//! Variance in a web page (WebAssembly): starting the application on the page's canvas, and
//! the browser's stand-ins for what the desktop asks of the system (file dialogs, clipboard,
//! microphone).

pub mod arboard;
pub mod audio;
pub mod files;
pub mod rfd;

use wasm_bindgen::JsCast as _;

/// Id of the `<canvas>` of `index.html` that the application draws on.
const CANVAS_ID: &str = "variance_canvas";

/// Starts the application on the page's canvas. The address's query takes the options of the
/// command line: `?demo` opens the demonstration project at once (a first look without data of
/// one's own), `?demo&sheet=Name&theme=dark&lang=fr` a sheet of it in the dark theme, in French.
pub fn start() {
    eframe::WebLogger::init(log::LevelFilter::Warn).ok();
    wasm_bindgen_futures::spawn_local(async {
        let Some(window) = web_sys::window() else { return };
        let Some(document) = window.document() else { return };
        let Some(canvas) = document
            .get_element_by_id(CANVAS_ID)
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        else {
            return;
        };
        let search = window.location().search().unwrap_or_default();
        let opts = crate::options(query_args(&search).into_iter());
        let result = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(move |cc| {
                    files::install(&cc.egui_ctx);
                    let prefs = crate::startup_preferences(&opts);
                    let mut app = crate::app::App::new(&cc.egui_ctx, prefs, None);
                    crate::apply_startup_options(&cc.egui_ctx, &mut app, &opts);
                    Ok(Box::new(app))
                }),
            )
            .await;
        // The page shows its loading panel until the application runs; on failure, the reason.
        match result {
            Ok(()) => {
                if let Some(panel) = document.get_element_by_id("loading") {
                    panel.remove();
                }
            }
            Err(e) => {
                if let Some(status) = document.get_element_by_id("loading-status") {
                    // The page has set its language; the interface has not.
                    let french = document
                        .document_element()
                        .and_then(|e| e.get_attribute("lang"))
                        .is_some_and(|lang| lang == "fr");
                    let failed = if french {
                        "Variance n’a pas pu démarrer dans ce navigateur : "
                    } else {
                        "Variance could not start in this browser: "
                    };
                    status.set_text_content(Some(&format!("{failed}{e:?}")));
                }
            }
        }
    });
}

/// The address's query (`?demo&sheet=Name`) as command-line arguments (`--demo --sheet Name`).
fn query_args(search: &str) -> Vec<String> {
    let mut args = Vec::new();
    for pair in search.trim_start_matches('?').split('&').filter(|p| !p.is_empty()) {
        let (key, value) = pair.split_once('=').map_or((pair, None), |(k, v)| (k, Some(v)));
        args.push(format!("--{key}"));
        if let Some(v) = value {
            let v = v.replace('+', " ");
            args.push(js_sys::decode_uri_component(&v).map_or(v, String::from));
        }
    }
    args
}
