//! The browser's own save dialog, and the file the user chose in it.
//!
//! A chosen file is kept for one document, never for a name alone: two open documents can have the same name, and
//! Save must not write one over the other's file. Nothing is kept after the page closes.

use std::cell::RefCell;
use std::path::Path;

use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, future_to_promise};

/// How a save ended.
pub enum Saved {
    /// The file is written and closed; if it replaced another document's file, give that document's key.
    File { name: String, displaced: Option<String> },
    /// The user closed the dialog without choosing a file: nothing is written.
    Cancelled,
    /// The file could not be written, with the browser's reason.
    Failed(String),
    /// This browser shows no save dialog here: nothing is written, and these are the bytes.
    NoDialog(Vec<u8>),
}

struct Owner {
    document: String,
    /// The name for ordinary Save, if this handle can still be reused without asking.
    reusable_name: Option<String>,
}

struct Write {
    document: String,
    finished: Promise,
}

/// Track a physical file independently of its owner's most recent save or the name on its tab.
struct File {
    handle: JsValue,
    owner: Option<Owner>,
    writes: Vec<Write>,
}

thread_local! {
    static FILES: RefCell<Vec<File>> = const { RefCell::new(Vec::new()) };
    // Reserve a save's place before an asynchronous picker or identity check can reorder it.
    // This only queues registration; writes to unrelated files can still run independently.
    static REGISTERED: RefCell<Promise> = RefCell::new(Promise::resolve(&JsValue::UNDEFINED));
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
    let kept = same_file.then(|| FILES.with_borrow(|files| {
        files.iter().find(|file| file.can_reuse(document, name)).map(|file| file.handle.clone())
    })).flatten();
    let dialog = if kept.is_none() {
        match open_dialog(name, kind) {
            Ok(chosen) => Some(chosen),
            Err(()) => return done(Saved::NoDialog(bytes)),
        }
    } else { None };
    let (document, name) = (document.to_owned(), name.to_owned());
    let before = REGISTERED.with_borrow(Promise::clone);
    // Attach to the picker now, including its rejection handler; order only the registration.
    let dialog = dialog.map(JsFuture::from);
    let registered = future_to_promise(async move {
        let _ = JsFuture::from(before).await;
        let reuse = dialog.is_none();
        let handle = match dialog {
            Some(chosen) => match chosen.await {
                Ok(handle) => handle,
                Err(error) => {
                    // A frame, for example, may not be allowed to show the dialog.
                    done(if text(&error, "name").as_deref() == Some("AbortError") { Saved::Cancelled } else { Saved::NoDialog(bytes) });
                    return Ok(JsValue::UNDEFINED);
                }
            },
            None => kept.expect("a save without a picker has its handle"),
        };
        let chosen = text(&handle, "name").unwrap_or_else(|| name.clone());
        let others = FILES.with_borrow(|files| files.iter().filter(|file| file.handle != handle)
            .filter(|file| file.owner.is_some() || !file.writes.is_empty()).map(|file| file.handle.clone()).collect::<Vec<_>>());
        let mut compared = Vec::new();
        for other in others {
            let same = call(&other, "isSameEntry", Some(&handle)).await.ok().and_then(|answer| answer.as_bool());
            compared.push((other, same));
        }
        enqueue(document, name, chosen, handle, reuse, &compared, bytes, done);
        Ok(JsValue::UNDEFINED)
    });
    REGISTERED.with_borrow_mut(|last| *last = registered);
}

impl File {
    fn owns(&self, document: &str, name: &str) -> bool {
        self.owner.as_ref().is_some_and(|owner| owner.document == document && owner.reusable_name.as_deref() == Some(name))
    }

    fn can_reuse(&self, document: &str, name: &str) -> bool {
        self.owns(document, name) && self.writes.iter().all(|write| write.document == document)
    }
}

enum Finish {
    Written(Option<String>),
    Failed,
    Skipped,
}

fn enqueue(document: String, name: String, chosen: String, handle: JsValue, reuse: bool, compared: &[(JsValue, Option<bool>)], bytes: Vec<u8>, done: impl FnOnce(Saved) + 'static) {
    let registered = FILES.with_borrow_mut(|files| {
        files.retain(|file| file.owner.is_some() || !file.writes.is_empty());
        let relation = |file: &File| {
            if file.handle == handle { Some(true) } else { compared.iter().find(|(key, _)| *key == file.handle).and_then(|(_, same)| *same) }
        };
        // Without file identity we can't safely order writes or tell which saved document they replace.
        if files.iter().any(|file| relation(file).is_none()) {
            return Err((done, Saved::Failed(tr!("The browser could not verify which file was chosen.").into())));
        }
        let at = files.iter().position(|file| relation(file) == Some(true));
        // A different document may have chosen this file since we read the retained handle.
        if reuse && !at.is_some_and(|i| files[i].can_reuse(&document, &name)) {
            return Err((done, Saved::Cancelled));
        }
        let prior = Array::new();
        for (i, file) in files.iter().enumerate() {
            // Keep writes to the same file and successive saves of a document in order.
            for write in &file.writes {
                if at == Some(i) || write.document == document {
                    prior.push(&write.finished);
                }
            }
        }
        let at = at.unwrap_or_else(|| {
            files.push(File { handle: handle.clone(), owner: None, writes: Vec::new() });
            files.len() - 1
        });
        let key = files[at].handle.clone();
        let writer = document.clone();
        let finished = future_to_promise(async move {
            let _ = JsFuture::from(Promise::all(&prior)).await;
            // A queued Save As may have moved this document since the ordinary Save was registered.
            // The old file is the copy the user wanted to preserve: never silently write over it.
            let result = if reuse && !FILES.with_borrow(|files| files.iter().any(|file| file.handle == key && file.owns(&document, &name))) {
                finish(&key, document, Finish::Skipped);
                Saved::Failed(tr!("The document's file changed. Please save again.").into())
            } else {
                match write_file(&handle, &bytes).await {
                    Ok(()) => {
                        let reusable = extension(&chosen) == extension(&name);
                        let displaced = finish(&key, document, Finish::Written(reusable.then(|| chosen.clone())));
                        Saved::File { name: if reusable { chosen } else { name }, displaced }
                    }
                    Err(error) => {
                        finish(&key, document, Finish::Failed);
                        Saved::Failed(reason(&error))
                    }
                }
            };
            done(result);
            Ok(JsValue::UNDEFINED)
        });
        files[at].writes.push(Write { document: writer, finished });
        Ok(())
    });
    if let Err((done, result)) = registered {
        done(result);
    }
}

fn finish(handle: &JsValue, document: String, result: Finish) -> Option<String> {
    FILES.with_borrow_mut(|files| {
        let at = files.iter().position(|file| &file.handle == handle).expect("the pending write keeps its file tracked");
        files[at].writes.remove(0);
        let Finish::Written(reusable_name) = result else {
            if matches!(result, Finish::Failed)
                && let Some(owner) = &mut files[at].owner
                && owner.document == document
            {
                // A move, deletion or refusal makes the next Save ask for the file again.
                owner.reusable_name = None;
            }
            return None;
        };
        for (i, file) in files.iter_mut().enumerate() {
            if i != at && file.owner.as_ref().is_some_and(|owner| owner.document == document) {
                file.owner = None;
            }
        }
        let previous = files[at].owner.replace(Owner { document: document.clone(), reusable_name });
        previous.filter(|owner| owner.document != document).map(|owner| owner.document)
    })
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
