// src/document.rs
use crate::row::Row;
use crate::Position; // Importaremos a struct Position
use anyhow::{Context, Result};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

#[derive(Default)]
pub struct Document {
    rows: Vec<Row>,
    pub filename: Option<PathBuf>,
    dirty: bool,
}

impl Document {
    pub fn open(path: &PathBuf) -> Result<Self> {
        let contents = fs::read_to_string(path).context("Could not open file")?;
        let mut rows = Vec::new();
        for line in contents.lines() {
            rows.push(Row::from(line));
        }
        Ok(Self {
            rows,
            filename: Some(path.to_path_buf()),
            dirty: false,
        })
    }

    pub fn row(&self, index: usize) -> Option<&Row> {
        self.rows.get(index)
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
    
    pub fn num_rows(&self) -> usize {
        self.rows.len()
    }
    
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
    
    // Insere uma nova linha (Enter)
    pub fn insert_newline(&mut self, at: &Position) {
        if at.y > self.num_rows() { return; }
        if at.y == self.num_rows() {
            self.rows.push(Row::default());
            self.dirty = true;
            return;
        }
        let current_row = &mut self.rows[at.y];
        let new_row = current_row.split(at.x);
        self.rows.insert(at.y + 1, new_row);
        self.dirty = true;
    }
    
    // Insere um caractere
    pub fn insert(&mut self, at: &Position, c: char) {
        if at.y > self.num_rows() { return; }
        if at.y == self.num_rows() {
            let mut row = Row::default();
            row.insert(0, c);
            self.rows.push(row);
        } else {
            self.rows[at.y].insert(at.x, c);
        }
        self.dirty = true;
    }

    // Apaga um caractere (Backspace)
    pub fn delete(&mut self, at: &Position) {
        if at.y >= self.num_rows() { return; }

        if at.x == 0 && at.y > 0 {
            // Se no início da linha, junta com a anterior
            let prev_row_len = self.rows[at.y - 1].len();
            let current_row = self.rows.remove(at.y);
            self.rows[at.y - 1].append(&current_row);
            // O cursor se moverá para a posição (prev_row_len, at.y - 1) no editor
        } else {
            self.rows[at.y].delete(at.x.saturating_sub(1));
        }
        self.dirty = true;
    }
    
    // Lógica de salvamento
    pub fn save(&mut self) -> Result<()> {
        if let Some(filename) = &self.filename {
            let mut file = fs::File::create(filename)?;
            for row in &self.rows {
                file.write_all(row.render(0, row.len()).as_bytes())?;
                file.write_all(b"\n")?;
            }
            self.dirty = false;
        }
        Ok(())
    }
}