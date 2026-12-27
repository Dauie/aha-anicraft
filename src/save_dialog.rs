//! The browser's own save dialog, and the file the user chose in it.
//!
//! A chosen file is kept for one document, never for a name alone: two open documents can have the same name, and
//! Save must not write one over the other's file. Nothing is kept after the page closes.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, future_to_promise, spawn_local};

/// How a save ended.
pub enum Saved {
    /// The file with this name is written and closed.
    File(String),
    /// The user closed the dialog without choosing a file: nothing is written.
    Cancelled,
    /// The file could not be written, with the browser's reason.
    Failed(String),
    /// This browser shows no save dialog here: nothing is written, and these are the bytes.
    NoDialog(Vec<u8>),
}

/// A file the user chose.
struct Kept {
    handle: JsValue,
    name: String,
    /// Ends with the last write to the file. Each write waits for the one before, so an older save never ends up on
    /// top of a newer one.
    last: Promise,
}

thread_local! {
    /// The file of each document that was saved through the dialog.
    static KEPT: RefCell<HashMap<String, Kept>> = RefCell::new(HashMap::new());
}

/// Whether this browser has a save dialog.
pub fn available() -> bool {
    picker().is_some()
}

/// Saves `bytes` as `document`, a key of its own for every open document. With `same_file` they go into the file chosen
/// for it earlier, when that file has this `name`; otherwise the dialog opens and suggests `name`. `kind` names the
/// file type in the dialog. `done` hears how it ended. Call it soon after the user's click or key: the browser opens
/// the dialog only then.
pub fn save(document: &str, name: &str, kind: &str, same_file: bool, bytes: Vec<u8>, done: impl FnOnce(Saved) + 'static) {
    let kept = KEPT.with_borrow(|files| files.get(document).is_some_and(|kept| kept.name == name));
    if same_file && kept {
        write(document, bytes, done);
        return;
    }
    let chosen = match open_dialog(name, kind) {
        Ok(chosen) => chosen,
        Err(()) => return done(Saved::NoDialog(bytes)),
    };
    let (document, name) = (document.to_owned(), name.to_owned());
    spawn_local(async move {
        match JsFuture::from(chosen).await {
            Ok(handle) => {
                let chosen = text(&handle, "name").unwrap_or_else(|| name.clone());
                let last = take_over(&document, &handle).await;
                KEPT.with_borrow_mut(|files| files.insert(document.clone(), Kept { handle, name: chosen.clone(), last }));
                if extension(&chosen) == extension(&name) {
                    write(&document, bytes, done);
                } else {
                    // The bytes are of the type that was suggested. The next Save asks again: it must not take the
                    // chosen ending for the document's type.
                    write(&document, bytes, move |saved| done(if let Saved::File(_) = saved { Saved::File(name) } else { saved }));
                    KEPT.with_borrow_mut(|files| files.remove(&document));
                }
            }
            Err(error) if text(&error, "name").as_deref() == Some("AbortError") => done(Saved::Cancelled),
            // The page may not show the dialog, in a frame for example.
            Err(_) => done(Saved::NoDialog(bytes)),
        }
    });
}

/// Takes the file `handle` from every other document that has it: the user chose to replace it, so their next Save must
/// ask again and not write over it. Answers a promise that ends with the writes already on their way to it.
async fn take_over(document: &str, handle: &JsValue) -> Promise {
    let (mut compared, writes) = (Vec::new(), Array::new());
    loop {
        let other = KEPT.with_borrow(|files| {
            let mut others = files.iter().filter(|(key, _)| key.as_str() != document);
            others.find(|(_, kept)| !compared.contains(&kept.handle)).map(|(key, kept)| (key.clone(), kept.handle.clone()))
        });
        let Some((key, other)) = other else { break };
        // A file that can't be compared counts as the same: asking once too often loses nothing.
        let same = call(&other, "isSameEntry", Some(handle)).await.ok().and_then(|answer| answer.as_bool()).unwrap_or(true);
        KEPT.with_borrow_mut(|files| {
            if same && files.get(&key).is_some_and(|kept| kept.handle == other)
                && let Some(kept) = files.remove(&key)
            {
                writes.push(&kept.last);
            }
        });
        compared.push(other);
    }
    if let Some(own) = KEPT.with_borrow(|files| files.get(document).map(|kept| kept.last.clone())) {
        writes.push(&own);
    }
    Promise::all(&writes)
}

/// Writes `bytes` into the file kept for `document`, after the writes already on their way.
fn write(document: &str, bytes: Vec<u8>, done: impl FnOnce(Saved) + 'static) {
    let document = document.to_owned();
    KEPT.with_borrow_mut(|files| {
        let Some(kept) = files.get_mut(&document) else { return done(Saved::Failed(tr!("no file was chosen").into())) };
        let (handle, name, before) = (kept.handle.clone(), kept.name.clone(), kept.last.clone());
        kept.last = future_to_promise(async move {
            // It ends well whatever became of the write itself.
            let _ = JsFuture::from(before).await;
            done(match write_file(&handle, &bytes).await {
                Ok(()) => Saved::File(name),
                Err(error) => {
                    // Moved, deleted or refused: the next Save asks for a file again.
                    KEPT.with_borrow_mut(|files| {
                        if files.get(&document).is_some_and(|kept| kept.handle == handle) {
                            files.remove(&document);
                        }
                    });
                    Saved::Failed(reason(&error))
                }
            });
            Ok(JsValue::UNDEFINED)
        });
    });
}

/// The file has the new contents only once it is closed; until then it keeps the old ones.
async fn write_file(handle: &JsValue, bytes: &[u8]) -> Result<(), JsValue> {
    let stream = call(handle, "createWritable", None).await?;
    call(&stream, "write", Some(&Uint8Array::from(bytes))).await?;
    call(&stream, "close", None).await?;
    Ok(())
}

/// Calls `target.method(argument)` and waits for the promise it answers.
async fn call(target: &JsValue, method: &str, argument: Option<&JsValue>) -> Result<JsValue, JsValue> {
    let function: Function = Reflect::get(target, &method.into())?.dyn_into()?;
    let answer = match argument {
        Some(argument) => function.call1(target, argument)?,
        None => function.call0(target)?,
    };
    JsFuture::from(Promise::resolve(&answer)).await
}

fn picker() -> Option<Function> {
    let window = web_sys::window()?;
    Reflect::get(&window, &"showSaveFilePicker".into()).ok()?.dyn_into().ok()
}

fn open_dialog(name: &str, kind: &str) -> Result<Promise, ()> {
    let open = || -> Result<Promise, JsValue> {
        let window = web_sys::window().ok_or(JsValue::UNDEFINED)?;
        let picker = picker().ok_or(JsValue::UNDEFINED)?;
        let options = Object::new();
        Reflect::set(&options, &"suggestedName".into(), &name.into())?;
        if let Some(extension) = extension(name) {
            let accept = Object::new();
            Reflect::set(&accept, &"application/octet-stream".into(), &Array::of1(&format!(".{extension}").into()))?;
            let file_type = Object::new();
            Reflect::set(&file_type, &"description".into(), &kind.into())?;
            Reflect::set(&file_type, &"accept".into(), &accept)?;
            Reflect::set(&options, &"types".into(), &Array::of1(&file_type))?;
        }
        picker.call1(&window, &options)?.dyn_into()
    };
    open().map_err(|_| ())
}

fn extension(name: &str) -> Option<String> {
    Some(Path::new(name).extension()?.to_str()?.to_ascii_lowercase())
}

fn text(value: &JsValue, key: &str) -> Option<String> {
    Reflect::get(value, &key.into()).ok()?.as_string()
}

fn reason(error: &JsValue) -> String {
    text(error, "message").filter(|message| !message.is_empty()).unwrap_or_else(|| format!("{error:?}"))
}
