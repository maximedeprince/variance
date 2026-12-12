//! Files of the user in the browser: choosing a file to open, and downloading what Variance
//! writes.
//!
//! A page gets the file chosen long after it asked for it, where a desktop dialog answers at
//! once. The request is therefore made twice: the first time the browser's dialog opens and
//! the answer is "none"; once the file has been read, the command that asked for it runs
//! again and gets it. A button of a dialog asks again by itself (`crate::app::file_arrived`).

use crate::app::App;
use crate::commands::Cmd;
use eframe::egui;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::time::Duration;
use variance_engine::io::fs;
use wasm_bindgen::prelude::Closure;
use wasm_bindgen::{JsCast as _, JsValue};

/// Delay between two downloads: some browsers drop the first of two simultaneous ones.
const BETWEEN_DOWNLOADS: Duration = Duration::from_millis(400);
/// Time left to the browser to read a download, in milliseconds.
const DOWNLOAD_KEPT: i32 = 60_000;

thread_local! {
    /// Context to wake up when a file arrives.
    static CTX: RefCell<Option<egui::Context>> = const { RefCell::new(None) };
    /// Whether the browser's dialog was opened since the command being run began.
    static ASKED: Cell<bool> = const { Cell::new(false) };
    /// Command waiting for the file chosen (none when the button of a dialog asked for it).
    static WAITING: RefCell<Option<Cmd>> = const { RefCell::new(None) };
    /// File read, not yet noticed by the application.
    static READ: RefCell<Option<Result<PathBuf, String>>> = const { RefCell::new(None) };
    /// File to give to the request being made again.
    static CHOSEN: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    /// Whether the file chosen is for the button of a dialog.
    static FOR_DIALOG: Cell<bool> = const { Cell::new(false) };
    /// Whether the project has changes that closing the page would lose.
    static UNSAVED: Cell<bool> = const { Cell::new(false) };
}

/// Prepares the page: wakes `ctx` up when a file arrives, and makes the browser ask before
/// closing a page with unsaved changes.
pub fn install(ctx: &egui::Context) {
    CTX.with_borrow_mut(|c| *c = Some(ctx.clone()));
    let ask = Closure::<dyn FnMut(web_sys::BeforeUnloadEvent)>::new(
        |event: web_sys::BeforeUnloadEvent| {
            if UNSAVED.get() {
                event.prevent_default();
                event.set_return_value("unsaved");
            }
        },
    );
    if let Some(window) = web_sys::window() {
        window.set_onbeforeunload(Some(ask.as_ref().unchecked_ref()));
    }
    ask.forget();
}

/// Notes that a command begins: the requests made from here on are its own.
pub fn command_begins() {
    ASKED.set(false);
}

/// Notes that `cmd` has run: if it asked for a file, it runs again when the file arrives.
pub fn command_ends(cmd: Cmd) {
    if ASKED.take() {
        WAITING.with_borrow_mut(|w| *w = Some(cmd));
    }
}

/// Whether a file asked for by the button of a dialog has arrived.
pub fn arrived_for_dialog() -> bool {
    FOR_DIALOG.get() && CHOSEN.with_borrow(Option::is_some)
}

/// The file chosen, if it has arrived; otherwise opens the browser's dialog.
pub fn choose(extensions: &[String]) -> Option<PathBuf> {
    if let Some(path) = CHOSEN.take() {
        return Some(path);
    }
    ASKED.set(true);
    WAITING.take();
    if let Err(e) = open_chooser(extensions) {
        log::error!("file dialog: {e:?}");
    }
    None
}

/// Beginning of a frame: hands over the file that has arrived since the last one.
pub fn receive(app: &mut App, ctx: &egui::Context) {
    let read = READ.take();
    if read.is_some() {
        // What the file opens shows in the next frame, without waiting for the mouse to move.
        ctx.request_repaint();
    }
    match read {
        Some(Ok(path)) => {
            CHOSEN.with_borrow_mut(|c| *c = Some(path));
            let waiting = WAITING.take();
            FOR_DIALOG.set(waiting.is_none());
            if let Some(cmd) = waiting {
                app.cmd(cmd);
            }
        }
        Some(Err(e)) => app.status(e),
        None => {}
    }
}

/// End of a frame: downloads a file written for the user, and forgets a file nobody took.
pub fn deliver(app: &App, ctx: &egui::Context) {
    CHOSEN.take();
    UNSAVED.set(app.session.dirty);
    let now = ctx.input(|i| i.time);
    let id = egui::Id::new("variance_last_download");
    let wait = ctx.data(|d| d.get_temp::<f64>(id)).map_or(0.0, |last| {
        (last + BETWEEN_DOWNLOADS.as_secs_f64() - now).clamp(0.0, BETWEEN_DOWNLOADS.as_secs_f64())
    });
    if wait == 0.0
        && let Some((name, contents)) = fs::take_written()
    {
        if let Err(e) = download(&name, &contents) {
            log::error!("download of {name}: {e:?}");
        }
        ctx.data_mut(|d| d.insert_temp(id, now));
        ctx.request_repaint_after(BETWEEN_DOWNLOADS);
    } else if wait > 0.0 {
        ctx.request_repaint_after(Duration::from_secs_f64(wait));
    }
}

/// The page.
fn document() -> Result<web_sys::Document, JsValue> {
    web_sys::window().and_then(|w| w.document()).ok_or_else(|| JsValue::from_str("no document"))
}

/// Opens the browser's dialog to choose a file with one of `extensions` (any when empty).
fn open_chooser(extensions: &[String]) -> Result<(), JsValue> {
    let document = document()?;
    let input: web_sys::HtmlInputElement = document.create_element("input")?.dyn_into()?;
    input.set_type("file");
    // Phones and tablets gray out every file whose extension they do not know (.var).
    let touch = web_sys::window().is_some_and(|w| w.navigator().max_touch_points() > 0);
    if !touch {
        let accept: Vec<String> = extensions.iter().map(|e| format!(".{e}")).collect();
        input.set_accept(&accept.join(","));
    }
    input.set_hidden(true);
    let chooser = input.clone();
    let changed = Closure::once_into_js(move || {
        let file = chooser.files().and_then(|f| f.get(0));
        chooser.remove();
        if let Some(file) = file {
            wasm_bindgen_futures::spawn_local(read(file));
        }
    });
    input.set_onchange(Some(changed.unchecked_ref()));
    // Safari ignores the inputs that are not in the page.
    if let Some(body) = document.body() {
        body.append_child(&input)?;
    }
    input.click();
    Ok(())
}

/// Reads the file chosen, then wakes the application up.
async fn read(file: web_sys::File) {
    let name = file.name();
    let result = match wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await {
        Ok(buffer) => {
            let path = PathBuf::from(&name);
            fs::insert(path.clone(), js_sys::Uint8Array::new(&buffer).to_vec());
            Ok(path)
        }
        Err(e) => Err(format!("{name}: {e:?}")),
    };
    READ.with_borrow_mut(|r| *r = Some(result));
    CTX.with_borrow(|c| {
        if let Some(ctx) = c {
            ctx.request_repaint();
        }
    });
}

/// Has the browser download `contents` as a file called `name`.
fn download(name: &str, contents: &[u8]) -> Result<(), JsValue> {
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(contents));
    let options = web_sys::BlobPropertyBag::new();
    // A neutral type: the browser saves the file instead of showing it.
    options.set_type("application/octet-stream");
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)?;
    let link: web_sys::HtmlAnchorElement = document()?.create_element("a")?.dyn_into()?;
    link.set_href(&url);
    link.set_download(name);
    link.click();
    let release = Closure::once_into_js(move || web_sys::Url::revoke_object_url(&url));
    if let Some(window) = web_sys::window() {
        window.set_timeout_with_callback_and_timeout_and_arguments_0(
            release.unchecked_ref(),
            DOWNLOAD_KEPT,
        )?;
    }
    Ok(())
}
