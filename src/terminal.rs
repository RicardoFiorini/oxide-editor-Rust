// src/terminal.rs
use anyhow::Result;
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent},
    style::Print,
    terminal::{self, Clear, ClearType},
    ExecutableCommand, QueueableCommand,
};
use std::io::{stdout, Write};
use std::time::Duration;

pub struct Terminal {
    stdout: std::io::Stdout,
}

impl Terminal {
    pub fn new() -> Result<Self> {
        terminal::enable_raw_mode()?;
        let mut stdout = stdout();
        stdout.execute(terminal::EnterAlternateScreen)?;
        Ok(Self { stdout })
    }

    pub fn read_key(&self) -> Result<Option<KeyEvent>> {
        if event::poll(Duration::from_millis(500))? {
            if let Event::Key(event) = event::read()? {
                return Ok(Some(event));
            }
        }
        Ok(None)
    }

    pub fn draw<F>(&mut self, render_fn: F) -> Result<()>
    where
        F: FnOnce(&mut Frame),
    {
        self.stdout.queue(cursor::Hide)?;
        self.stdout.queue(cursor::MoveTo(0, 0))?;
        
        let mut frame = Frame {
            stdout: &mut self.stdout,
        };
        render_fn(&mut frame);

        self.stdout.queue(cursor::Show)?;
        self.stdout.flush()?;
        Ok(())
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = self.stdout.execute(terminal::LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

pub struct Frame<'a> {
    stdout: &'a mut std::io::Stdout,
}

impl<'a> Frame<'a> {
    pub fn clear(&mut self) {
        self.stdout.queue(Clear(ClearType::All)).unwrap();
    }

    pub fn move_cursor(&mut self, x: u16, y: u16) {
        self.stdout.queue(cursor::MoveTo(x, y)).unwrap();
    }
    
    pub fn print(&mut self, text: &str) {
        self.stdout.queue(Print(text)).unwrap();
    }
}