//! Keys that arrive together in one slow frame do what they do when each has a frame of its own.

use crate::app::App;
use anicraft_engine::doc::sample::demo;
use egui::accesskit::Node;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, pos2, vec2};

struct Window {
    ctx: egui::Context,
    app: App,
    nodes: Vec<Node>,
    delivered_keys: Vec<Key>,
}

impl Window {
    fn open() -> Self {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let app = App::with_context(&ctx, anicraft_engine::Session::new(demo()), Some(std::path::PathBuf::from("unused.png")));
        let mut window = Self { ctx, app, nodes: Vec::new(), delivered_keys: Vec::new() };
        window.rest(4);
        window
    }

    /// One frame, its input through the app's own hook as in the real window.
    fn frame(&mut self, events: Vec<Event>) {
        let mut raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1600.0, 1400.0))), events, ..Default::default() };
        eframe::App::raw_input_hook(&mut self.app, &self.ctx, &mut raw);
        self.delivered_keys = raw.events.iter().filter_map(|e| match e {
            Event::Key { key, pressed: true, .. } => Some(*key),
            _ => None,
        }).collect();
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

    fn point_in(&self, name: &str, across: f64) -> Pos2 {
        let bounds = self.nodes.iter().find(|n| n.label() == Some(name)).and_then(Node::bounds).expect("the field is drawn");
        pos2((bounds.x0 + (bounds.x1 - bounds.x0) * across) as f32, ((bounds.y0 + bounds.y1) / 2.0) as f32)
    }

    fn click(&mut self, name: &str) {
        let at = self.point_in(name, 0.5);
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

fn click_batch(at: Pos2) -> Vec<Event> {
    let button = |pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    vec![Event::PointerMoved(at), button(true), button(false)]
}

#[test]
fn tab_and_return_after_focusing_a_stage_field_need_no_idle_frame() {
    for action in [Key::Tab, Key::Enter] {
        let mut window = Window::open();
        let before = window.stage();
        window.frame(click_batch(window.point_in("Stage width", 0.5)));
        // Neither click nor focus is injected into memory, and no idle frame helps the key along.
        window.frame(key(action));
        assert_eq!(window.delivered_keys, [action], "standalone {action:?} reaches the real stage controls immediately");
        assert_eq!(window.stage(), before, "moving or committing focus must not edit the dimensions");
    }
}

#[test]
fn end_after_click_reaches_the_stage_editor_in_the_same_native_batch() {
    let mut window = Window::open();
    let at = window.point_in("Stage width", 0.15);
    window.click("Stage width");
    let field = window.ctx.memory(|m| m.focused()).expect("the width has text focus");
    window.frame([click_batch(at), key(Key::End)].concat());
    assert_eq!(window.delivered_keys, [Key::End], "the app hook leaves End in the clicked frame");

    // egui's TextEdit handles the key before the pointer in that batch, so the click
    // may set the caret again. With the same field focused, test the widget separately.
    assert_eq!(window.ctx.memory(|m| m.focused()), Some(field));
    let caret = |window: &Window| {
        egui::text_edit::TextEditState::load(&window.ctx, field).and_then(|state| state.cursor.char_range()).expect("width caret").primary.index.0
    };
    window.frame(key(Key::Home));
    assert_eq!(caret(&window), 0);
    window.frame(key(Key::End));
    assert_eq!(window.delivered_keys, [Key::End]);
    assert_eq!(caret(&window), window.stage().0.to_string().len(), "End goes to the end of the width");
}
