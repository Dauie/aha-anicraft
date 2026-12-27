//! A document saved in the browser counts as saved only once its file is written.

use crate::app::App;
use crate::browser_save::{Outcome, settle};
use anicraft_engine::Session;
use anicraft_engine::doc::Document;
use serde_json::json;

/// The editor as in a browser, with a changed document that has no file yet.
fn changed() -> App {
    anicraft_engine::vfs::use_memory();
    let mut app = App::with_context(&egui::Context::default(), Session::new(Document::default()), Some(std::path::PathBuf::from("unused.png")));
    app.in_browser = true;
    draw(&mut app);
    app
}

fn draw(app: &mut App) {
    app.run("draw.rect", json!({"x": 10, "y": 10, "w": 50, "h": 40})).expect("the rectangle is drawn");
    assert!(app.s.is_dirty());
}

fn save(app: &mut App, name: &str) {
    app.perform("file.save", json!({"path": name})).expect("the save starts");
}

fn file(app: &App) -> Option<String> {
    app.s.path.as_ref().map(|path| path.display().to_string())
}

fn written(app: &mut App, ticket: u64, name: &str) {
    settle(app, ticket, Outcome::File { name: name.into(), suggested_name: None, displaced: None });
}

#[test]
fn saving_the_document_does_not_send_a_stale_swatch_export() {
    let mut app = changed();
    app.run("swatch.export", json!({"path": "z.json"})).expect("the swatches are exported");
    save(&mut app, "nested/../animation.anicraft");
    assert!(app.saves.pending());
    assert!(app.s.is_dirty(), "writing to memory alone isn't a save");
    settle(&mut app, 1, Outcome::Cancelled);
    let status = &app.status.as_ref().expect("a cancelled save reports its name").text;
    assert!(status.contains("animation.anicraft") && !status.contains("z.json"), "{status}");
}

#[test]
fn closing_waits_when_undo_makes_a_document_clean_during_a_save() {
    let mut app = changed();
    save(&mut app, "walk.anicraft");
    written(&mut app, 1, "walk.anicraft");
    draw(&mut app);
    save(&mut app, "walk.anicraft");
    app.run("edit.undo", json!({})).expect("undo to the previous save");
    assert!(!app.s.is_dirty());
    let (ctx, document) = (egui::Context::default(), app.s.origin);
    crate::tabs::close_active(&mut app);
    crate::tabs::tick(&mut app, &ctx);
    assert_eq!(app.s.origin, document, "the pending write may replace the saved version");
    assert!(crate::tabs::asked_about(&app).is_empty(), "wait for the pending write before asking");
    assert!(crate::tabs::any_dirty(&app), "the browser must warn before leaving");
    written(&mut app, 2, "walk.anicraft");
    crate::tabs::tick(&mut app, &ctx);
    assert_eq!(app.s.origin, document);
    assert!(app.s.is_dirty());
    assert_eq!(crate::tabs::asked_about(&app), ["walk.anicraft"], "the file now contains the other version");
}

#[test]
fn quitting_waits_for_a_save_even_after_undo_to_the_previous_save() {
    let mut app = changed();
    save(&mut app, "walk.anicraft");
    written(&mut app, 1, "walk.anicraft");
    draw(&mut app);
    save(&mut app, "walk.anicraft");
    app.run("edit.undo", json!({})).expect("undo to the previous save");
    assert!(!app.s.is_dirty());
    let ctx = egui::Context::default();
    crate::tabs::quit(&mut app);
    crate::tabs::tick(&mut app, &ctx);
    assert!(!app.allow_close, "a pending write also holds the window open");
    settle(&mut app, 2, Outcome::Cancelled);
    crate::tabs::tick(&mut app, &ctx);
    assert!(app.allow_close, "a cancelled write leaves the previous save alone");
}

#[test]
fn a_cancelled_save_leaves_the_document_unsaved_and_without_a_file() {
    let mut app = changed();
    save(&mut app, "walk.anicraft");
    assert!(app.s.is_dirty(), "nothing is written yet");
    assert_eq!(file(&app), None);
    settle(&mut app, 1, Outcome::Cancelled);
    assert!(crate::tabs::any_dirty(&app), "leaving the page asks");
    assert_eq!(file(&app), None);
    assert!(app.s.recent.entries().is_empty(), "a file that does not exist is not offered");
}

#[test]
fn a_failed_save_as_keeps_the_file_the_document_has() {
    let mut app = changed();
    save(&mut app, "walk.anicraft");
    written(&mut app, 1, "walk.anicraft");
    app.perform("file.save_as", json!({"path": "copy.anicraft"})).expect("the save starts");
    settle(&mut app, 2, Outcome::Failed("the disk is full".into()));
    assert_eq!(file(&app).as_deref(), Some("walk.anicraft"));
    assert!(!app.s.is_dirty(), "its own file still has everything");
}

#[test]
fn a_written_file_is_the_documents_file_under_the_name_the_user_chose() {
    let mut app = changed();
    save(&mut app, "walk.anicraft");
    written(&mut app, 1, "run.anicraft");
    assert!(!app.s.is_dirty());
    assert_eq!(file(&app).as_deref(), Some("run.anicraft"));
}

#[test]
fn the_actual_file_name_is_not_the_safe_next_picker_suggestion() {
    let mut app = changed();
    save(&mut app, "walk.anicraft");
    settle(&mut app, 1, Outcome::File { name: "chosen.bin".into(), suggested_name: Some("walk.anicraft".into()), displaced: None });
    assert_eq!(file(&app).as_deref(), Some("chosen.bin"));
    assert_eq!(app.save_suggestion(), "walk.anicraft");
    assert!(!app.s.is_dirty());
    draw(&mut app);
    app.perform("file.save", json!({})).expect("Save uses the safe suggestion for the new picker");
    settle(&mut app, 2, Outcome::Cancelled);
    assert!(app.status.as_ref().unwrap().text.contains("walk.anicraft"));
    assert_eq!(file(&app).as_deref(), Some("chosen.bin"));
    assert!(app.s.is_dirty());
}

#[test]
fn closing_another_tab_does_not_forget_a_documents_safe_picker_name() {
    let mut app = changed();
    // The first document's origin can match the second tab's ID. These counters are independent.
    let first = app.tabs.active_id() + 1;
    app.s.origin = first;
    save(&mut app, "walk.anicraft");
    settle(&mut app, 1, Outcome::File { name: "chosen.bin".into(), suggested_name: Some("walk.anicraft".into()), displaced: None });
    app.perform("file.new", json!({})).unwrap();
    assert_eq!(app.tabs.active_id(), first);
    assert_ne!(app.s.origin, first);
    crate::tabs::close_active(&mut app);
    crate::tabs::tick(&mut app, &egui::Context::default());
    assert_eq!(app.s.origin, first);
    assert_eq!(app.save_suggestion(), "walk.anicraft");
}

#[test]
fn new_keeps_the_startup_tab_with_a_pending_save_after_undo_to_clean() {
    let mut app = changed();
    let first = app.s.origin;
    save(&mut app, "walk.anicraft");
    app.run("edit.undo", json!({})).unwrap();
    assert!(!app.s.is_dirty() && app.s.path.is_none() && app.s.history_len() == 0);
    assert_eq!(app.s.info()["history"]["redo"], 1);
    app.perform("file.new", json!({})).unwrap();
    assert_ne!(app.s.origin, first);
    written(&mut app, 1, "walk.anicraft");
    let previous = crate::tabs::session_of(&mut app, first).expect("the undone live version is still open");
    assert!(previous.is_dirty());
    assert_eq!(previous.info()["history"]["redo"], 1);
}

#[test]
fn what_is_drawn_while_the_dialog_is_open_stays_unsaved() {
    let mut app = changed();
    save(&mut app, "walk.anicraft");
    draw(&mut app);
    written(&mut app, 1, "walk.anicraft");
    assert!(app.s.is_dirty());
    app.run("edit.undo", json!({}));
    assert!(!app.s.is_dirty(), "undone, it is what the file has");
}

#[test]
fn a_download_does_not_count_as_saved() {
    let mut app = changed();
    save(&mut app, "walk.anicraft");
    settle(&mut app, 1, Outcome::Downloaded("walk.anicraft".into()));
    assert!(crate::tabs::any_dirty(&app));
    assert_eq!(file(&app).as_deref(), Some("walk.anicraft"), "the next Save does not ask for the name again");
}

#[test]
fn a_save_belongs_to_its_document_whatever_tab_is_shown_when_it_ends() {
    let mut app = changed();
    let first = app.s.origin;
    save(&mut app, "walk.anicraft");
    app.perform("file.new", json!({}));
    assert_ne!(app.s.origin, first, "another document is shown");
    draw(&mut app);
    written(&mut app, 1, "walk.anicraft");
    assert!(app.s.is_dirty(), "the new document is not the one that was saved");
    assert_eq!(file(&app), None);
    let saved = crate::tabs::session_of(&mut app, first).expect("the first document is still open");
    assert!(!saved.is_dirty());
}

#[test]
fn replacing_a_file_makes_its_previous_document_unsaved() {
    let mut app = changed();
    let first = app.s.origin;
    save(&mut app, "walk.anicraft");
    written(&mut app, 1, "walk.anicraft");
    app.perform("file.new", json!({}));
    let second = app.s.origin;
    assert_ne!(second, first);
    draw(&mut app);
    save(&mut app, "walk.anicraft");
    settle(&mut app, 2, Outcome::Failed("disk full".into()));
    assert!(!crate::tabs::session_of(&mut app, first).unwrap().is_dirty(), "failed replacement changes nothing");
    save(&mut app, "walk.anicraft");
    let info = crate::tabs::infos(&app).into_iter().find(|tab| !tab.active).unwrap();
    let ctx = egui::Context::default();
    crate::tabs::close(&mut app, vec![info.id]);
    crate::tabs::tick(&mut app, &ctx);
    assert!(crate::tabs::session_of(&mut app, first).is_some(), "do not drop a clean tab while another save could replace its file");
    assert!(crate::tabs::asked_about(&app).is_empty(), "don't prompt until the pending replacement has an outcome");
    settle(&mut app, 3, Outcome::File { name: "walk.anicraft".into(), suggested_name: None, displaced: Some(first) });
    assert!(!app.s.is_dirty(), "the second document is now in the file");
    assert!(crate::tabs::session_of(&mut app, first).unwrap().is_dirty());
    crate::tabs::tick(&mut app, &ctx);
    assert_eq!(app.s.origin, first, "its tab was shown, not closed");
    assert_eq!(crate::tabs::asked_about(&app), ["walk.anicraft"]);
}

#[test]
fn save_in_the_close_question_waits_for_the_file() {
    let mut app = changed();
    save(&mut app, "walk.anicraft");
    written(&mut app, 1, "walk.anicraft");
    draw(&mut app);
    let (ctx, document) = (egui::Context::default(), app.s.origin);
    let close = |app: &mut App| {
        crate::tabs::close_active(app);
        crate::tabs::tick(app, &ctx);
        crate::tabs::answer(app, crate::tabs::Answer::Save);
        crate::tabs::tick(app, &ctx);
        assert_eq!(app.s.origin, document, "open until the file is written");
    };
    close(&mut app);
    settle(&mut app, 2, Outcome::Cancelled);
    crate::tabs::tick(&mut app, &ctx);
    assert_eq!(app.s.origin, document, "a cancelled save closes nothing");
    assert!(app.s.is_dirty() && app.tabs.closing.is_none());
    close(&mut app);
    written(&mut app, 3, "walk.anicraft");
    crate::tabs::tick(&mut app, &ctx);
    assert_ne!(app.s.origin, document, "written, so it closes");
}
