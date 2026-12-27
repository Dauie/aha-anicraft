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
    settle(&mut app, 1, Outcome::File("walk.anicraft".into()));
    app.perform("file.save_as", json!({"path": "copy.anicraft"})).expect("the save starts");
    settle(&mut app, 2, Outcome::Failed("the disk is full".into()));
    assert_eq!(file(&app).as_deref(), Some("walk.anicraft"));
    assert!(!app.s.is_dirty(), "its own file still has everything");
}

#[test]
fn a_written_file_is_the_documents_file_under_the_name_the_user_chose() {
    let mut app = changed();
    save(&mut app, "walk.anicraft");
    settle(&mut app, 1, Outcome::File("run.anicraft".into()));
    assert!(!app.s.is_dirty());
    assert_eq!(file(&app).as_deref(), Some("run.anicraft"));
}

#[test]
fn what_is_drawn_while_the_dialog_is_open_stays_unsaved() {
    let mut app = changed();
    save(&mut app, "walk.anicraft");
    draw(&mut app);
    settle(&mut app, 1, Outcome::File("walk.anicraft".into()));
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
    settle(&mut app, 1, Outcome::File("walk.anicraft".into()));
    assert!(app.s.is_dirty(), "the new document is not the one that was saved");
    assert_eq!(file(&app), None);
    let saved = crate::tabs::session_of(&mut app, first).expect("the first document is still open");
    assert!(!saved.is_dirty());
}

#[test]
fn save_in_the_close_question_waits_for_the_file() {
    let mut app = changed();
    save(&mut app, "walk.anicraft");
    settle(&mut app, 1, Outcome::File("walk.anicraft".into()));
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
    settle(&mut app, 3, Outcome::File("walk.anicraft".into()));
    crate::tabs::tick(&mut app, &ctx);
    assert_ne!(app.s.origin, document, "written, so it closes");
}
