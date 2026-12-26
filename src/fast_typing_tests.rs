//! Keys that arrive together in one slow frame do what they do when each has a frame of its own.

use crate::app::App;
use anicraft_engine::doc::sample::demo;
use egui::accesskit::Node;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, pos2, vec2};

struct Window {
    ctx: egui::Context,
    app: App,
    nodes: Vec<Node>,
}

impl Window {
    fn open() -> Self {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let app = App::with_context(&ctx, anicraft_engine::Session::new(demo()), Some(std::path::PathBuf::from("unused.png")));
        let mut window = Self { ctx, app, nodes: Vec::new() };
        window.rest(4);
        window
    }

    /// One frame, its input through the app's own hook as in the real window.
    fn frame(&mut self, events: Vec<Event>) {
        let mut raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1600.0, 1400.0))), events, ..Default::default() };
        eframe::App::raw_input_hook(&mut self.app, &self.ctx, &mut raw);
        let mut out = self.ctx.run_ui(raw, |ui| self.app.frame(ui));
        out.textures_delta.clear();
        if let Some(update) = out.platform_output.accesskit_update {
            self.nodes = update.nodes.into_iter().map(|(_, node)| node).collect();
        }
    }

    fn rest(&mut self, frames: usize) {
        for _ in 0..frames {
            self.frame(Vec::new());
        }
    }

    fn click(&mut self, name: &str) {
        let bounds = self.nodes.iter().find(|n| n.label() == Some(name)).and_then(Node::bounds).expect("the field is drawn");
        let at = pos2(((bounds.x0 + bounds.x1) / 2.0) as f32, ((bounds.y0 + bounds.y1) / 2.0) as f32);
        for pressed in [true, false] {
            let button = Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
            self.frame(vec![Event::PointerMoved(at), button]);
        }
        self.rest(2);
    }

    fn stage(&self) -> (u32, u32) {
        (self.app.s.doc.stage.width, self.app.s.doc.stage.height)
    }
}

fn key(key: Key) -> Vec<Event> {
    [true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }).to_vec()
}

fn letters(text: &str) -> Vec<Event> {
    text.chars().map(|letter| Event::Text(letter.to_string())).collect()
}

/// The stage's size after typing 800, Tab, 600, Enter into its two fields, and after each Undo back to the start.
fn sizes(at_once: bool) -> Vec<(u32, u32)> {
    let mut window = Window::open();
    let start = window.stage();
    window.click("Stage width");
    assert!(window.ctx.text_edit_focused(), "the width is open for typing");
    let strokes = [letters("800"), key(Key::Tab), letters("600"), key(Key::Enter)];
    if at_once {
        window.frame(strokes.concat());
        window.rest(12);
    } else {
        for stroke in strokes {
            window.frame(stroke);
            window.rest(4);
        }
    }
    let mut sizes = vec![window.stage()];
    while window.stage() != start && sizes.len() < 10 {
        window.app.run("edit.undo", serde_json::json!({}));
        window.rest(1);
        sizes.push(window.stage());
    }
    assert_eq!(sizes.last(), Some(&start), "Undo gives the first size back: {sizes:?}");
    sizes
}

#[test]
fn two_sizes_typed_at_once_go_into_their_own_fields() {
    let paused = sizes(false);
    assert_eq!(paused[0], (800, 600));
    assert_eq!(sizes(true), paused, "the same sizes and the same steps of Undo");
}
