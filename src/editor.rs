// src/editor.rs
use crate::document::Document;
use crate::terminal::Terminal;
use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::env;
use std::path::PathBuf;
use term_size;

// Mova a struct Position para cá, para ser usada por Document também
#[derive(Default, Clone, Copy, Debug)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

pub struct Editor {
    should_quit: bool,
    terminal: Terminal,
    cursor_position: Position,
    document: Document,
    offset: Position,
    screen_size: Position,
    status_message: String,
}

impl Editor {
    pub fn new() -> Result<Self> {
        let (width, height) = term_size::dimensions().unwrap_or((80, 24));
        let args: Vec<String> = env::args().collect();
        let document = if let Some(filepath) = args.get(1) {
            Document::open(&PathBuf::from(filepath)).unwrap_or_default()
        } else {
            Document::default()
        };

        Ok(Self {
            should_quit: false,
            terminal: Terminal::new()?,
            cursor_position: Position::default(),
            document,
            offset: Position::default(),
            screen_size: Position { x: width, y: height.saturating_sub(2) },
            status_message: "HELP: Ctrl-S = save | Ctrl-Q = quit".to_string(),
        })
    }

    pub fn run(&mut self) -> Result<()> {
        while !self.should_quit {
            self.refresh_screen()?;
            if let Some(key_event) = self.terminal.read_key()? {
                self.process_keypress(key_event)?;
            }
        }
        Ok(())
    }

    fn refresh_screen(&mut self) -> Result<()> {
        self.terminal.draw(|frame| {
            frame.clear();
            self.draw_rows(frame);
            self.draw_status_bar(frame);
            self.draw_message_bar(frame);
            frame.move_cursor(
                (self.cursor_position.x.saturating_sub(self.offset.x)) as u16,
                (self.cursor_position.y.saturating_sub(self.offset.y)) as u16,
            );
        })
    }
    
    fn process_keypress(&mut self, event: KeyEvent) -> Result<()> {
        match event.code {
            KeyCode::Char('q') if event.modifiers == KeyModifiers::CONTROL => {
                if self.document.is_dirty() {
                    self.status_message = "WARNING! File has unsaved changes. Press Ctrl-Q again to quit.".to_string();
                    // Lógica para forçar a saída na segunda vez pode ser adicionada aqui
                } else {
                    self.should_quit = true;
                }
            }
            KeyCode::Char('s') if event.modifiers == KeyModifiers::CONTROL => {
                if self.document.save().is_ok() {
                    self.status_message = "File saved successfully.".to_string();
                } else {
                    self.status_message = "Error writing file!".to_string();
                }
            }
            KeyCode::Char(c) => {
                self.document.insert(&self.cursor_position, c);
                self.move_cursor(KeyCode::Right); // Move o cursor para frente
            }
            KeyCode::Enter => {
                self.document.insert_newline(&self.cursor_position);
                self.cursor_position.x = 0;
                self.cursor_position.y += 1;
            }
            KeyCode::Backspace => {
                if self.cursor_position.x > 0 {
                    self.move_cursor(KeyCode::Left);
                    self.document.delete(&self.cursor_position);
                } else if self.cursor_position.y > 0 {
                    // Mover cursor para o final da linha anterior antes de juntar
                    let prev_line_len = self.document.row(self.cursor_position.y - 1).map_or(0, |r| r.len());
                    self.document.delete(&self.cursor_position);
                    self.cursor_position.y -= 1;
                    self.cursor_position.x = prev_line_len;
                }
            }
            KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right => {
                self.move_cursor(event.code);
            }
            _ => (),
        }
        self.scroll();
        Ok(())
    }
    
    fn move_cursor(&mut self, key_code: KeyCode) {
        let Position { mut x, mut y } = self.cursor_position;
        let height = self.document.num_rows();
        let width = self.document.row(y).map_or(0, |r| r.len());

        match key_code {
            KeyCode::Up => y = y.saturating_sub(1),
            KeyCode::Down => {
                if y.saturating_add(1) < height {
                    y = y.saturating_add(1);
                }
            }
            KeyCode::Left => x = x.saturating_sub(1),
            KeyCode::Right => {
                if x < width {
                    x = x.saturating_add(1);
                }
            }
            _ => (),
        }
        // Garante que o cursor não passe do fim da linha ao mover verticalmente
        let new_width = self.document.row(y).map_or(0, |r| r.len());
        if x > new_width {
            x = new_width;
        }

        self.cursor_position = Position { x, y };
    }

    fn draw_rows(&self, frame: &mut crate::terminal::Frame) {
        for row_idx in 0..self.screen_size.y {
            let file_row_idx = self.offset.y.saturating_add(row_idx);
            if let Some(row) = self.document.row(file_row_idx) {
                frame.move_cursor(0, row_idx as u16);
                frame.print(row.render(self.offset.x, self.offset.x + self.screen_size.x));
            } else {
                frame.move_cursor(0, row_idx as u16);
                frame.print("~");
            }
        }
    }
    
    fn draw_status_bar(&self, frame: &mut crate::terminal::Frame) {
        let filename = self.document.filename.as_ref().map_or("[No Name]", |p| p.to_str().unwrap());
        let modified_indicator = if self.document.is_dirty() { " (modified)" } else { "" };
        let status = format!("{}{} - {} lines", filename, modified_indicator, self.document.num_rows());
        let pos_indicator = format!("{}:{}", self.cursor_position.y + 1, self.cursor_position.x + 1);
        
        frame.move_cursor(0, self.screen_size.y as u16);
        frame.print(&status);
        
        let pos_x_offset = self.screen_size.x.saturating_sub(pos_indicator.len());
        frame.move_cursor(pos_x_offset as u16, self.screen_size.y as u16);
        frame.print(&pos_indicator);
    }
    
    fn draw_message_bar(&self, frame: &mut crate::terminal::Frame) {
        frame.move_cursor(0, (self.screen_size.y + 1) as u16);
        frame.print(&self.status_message);
    }

    fn scroll(&mut self) {
        let Position { x, y } = self.cursor_position;
        let Position { x: width, y: height } = self.screen_size;
        let offset = &mut self.offset;

        if y < offset.y {
            offset.y = y;
        } else if y >= offset.y.saturating_add(height) {
            offset.y = y.saturating_sub(height).saturating_add(1);
        }
        if x < offset.x {
            offset.x = x;
        } else if x >= offset.x.saturating_add(width) {
            offset.x = x.saturating_sub(width).saturating_add(1);
        }
    }
}