//! Saving in the browser: a document counts as saved once its file is written, not when its bytes are handed over.
//!
//! The save command writes to memory and marks the document saved. Here that is taken back until the browser says how
//! the save ended: the user may close the dialog, or the disk may be full.

use crate::app::App;
use crate::platform;
use anicraft_engine::{SavePoint, StateId};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// How the browser's part of a save ended.
pub enum Outcome {
    /// The file is written. If it replaced another document's file, that document is no longer saved.
    File { name: String, suggested_name: Option<String>, displaced: Option<u64> },
    /// The browser took the file as a download with this name. It never says whether the download was finished.
    Downloaded(String),
    /// The user closed the save dialog.
    Cancelled,
    /// The file could not be written, and why.
    Failed(String),
}

/// A save on its way.
struct Save {
    ticket: u64,
    /// The document ([`anicraft_engine::Session::origin`]) and its state in the file.
    document: u64,
    state: StateId,
    name: String,
}

/// The saves on their way.
#[derive(Default)]
pub struct Saves {
    last_ticket: u64,
    open: Vec<Save>,
    /// A basename safe to suggest when the actual file's extension did not match.
    suggestions: HashMap<u64, String>,
}

impl Saves {
    /// Whether any document has an unfinished save.
    pub fn pending(&self) -> bool {
        !self.open.is_empty()
    }

    pub fn pending_for(&self, document: u64) -> bool {
        self.open.iter().any(|save| save.document == document)
    }

    pub fn suggestion(&self, document: u64) -> Option<&str> {
        self.suggestions.get(&document).map(String::as_str)
    }

    pub fn forget(&mut self, document: u64) {
        self.suggestions.remove(&document);
    }
}

/// Hands the document that a save command (`id`) just wrote to the browser. `before` is where its saving stood when
/// the command started.
pub fn start(app: &mut App, id: &str, before: SavePoint, path: &Path, bytes: Vec<u8>) {
    let name = crate::recent::display_name(path);
    // Save goes into the document's own file; Save As and a first save ask for one.
    let same_file = id == "file.save" && before.path().is_some_and(|own| own == path);
    let (document, state) = (app.s.origin, app.s.state);
    app.s.return_to(before);
    app.saves.last_ticket += 1;
    let ticket = app.saves.last_ticket;
    app.saves.open.push(Save { ticket, document, state, name: name.clone() });
    platform::set_unsaved(true);
    app.status_ok(tr!("Saving {name}…", name = name));
    platform::save_file(ticket, document, &name, same_file, bytes);
}

/// Per frame: takes in how saves ended.
pub fn tick(app: &mut App) {
    while let Some((ticket, outcome)) = platform::saved_file() {
        settle(app, ticket, outcome);
    }
}

/// Save `ticket` ended.
pub fn settle(app: &mut App, ticket: u64, outcome: Outcome) {
    let Some(at) = app.saves.open.iter().position(|save| save.ticket == ticket) else { return };
    let save = app.saves.open.remove(at);
    match outcome {
        Outcome::File { name, suggested_name, displaced } => {
            if let Some(document) = displaced
                && let Some(s) = crate::tabs::session_of(app, document)
            {
                s.mark_unsaved();
            }
            let path = PathBuf::from(&name);
            if let Some(s) = crate::tabs::session_of(app, save.document) {
                s.saved_to(path.clone(), save.state);
                if let Some(suggestion) = suggested_name {
                    app.saves.suggestions.insert(save.document, suggestion);
                } else {
                    app.saves.forget(save.document);
                }
            }
            app.s.recent.add(&path);
            if app.s.origin == save.document {
                crate::recent::capture(app, &path);
            }
            app.status_ok(tr!("Saved {path}", path = name));
        }
        // Keep the download name for the next gesture, without counting it as a confirmed save.
        Outcome::Downloaded(name) => {
            app.saves.forget(save.document);
            if let Some(s) = crate::tabs::session_of(app, save.document) {
                s.path = Some(PathBuf::from(&name));
                s.imported = None;
            }
            app.status_ok(tr!("Download of {name} started. Your browser doesn't say if it finished, so closing still asks.", name = name));
        }
        Outcome::Cancelled => app.status_err(tr!("{name} was not saved.", name = save.name)),
        Outcome::Failed(e) => app.status_err(tr!("Could not save {name}: {e}", name = save.name, e = e)),
    }
}
