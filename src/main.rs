// src/main.rs
mod document;
mod editor;
mod row;
mod terminal;

// Exporta a struct Position para ser usada por outros módulos
pub use editor::Position;

use editor::Editor;

fn main() {
    if let Err(e) = Editor::new().and_then(|mut editor| editor.run()) {
        eprintln!("\x1b[2J\x1b[H\r\nOxide editor crashed: {}\r\n", e);
    }
}