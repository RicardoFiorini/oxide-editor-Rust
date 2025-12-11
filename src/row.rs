// src/row.rs
use std::cmp;

#[derive(Default, Clone)]
pub struct Row {
    content: String,
}

impl From<&str> for Row {
    fn from(slice: &str) -> Self {
        Self {
            content: String::from(slice),
        }
    }
}

impl Row {
    pub fn render(&self, start: usize, end: usize) -> &str {
        let end = cmp::min(end, self.content.len());
        let start = cmp::min(start, end);
        &self.content[start..end]
    }

    pub fn len(&self) -> usize {
        self.content.len()
    }
    
    // NOVO: Insere um caractere em uma posição.
    pub fn insert(&mut self, at: usize, c: char) {
        if at >= self.len() {
            self.content.push(c);
        } else {
            self.content.insert(at, c);
        }
    }
    
    // NOVO: Apaga um caractere em uma posição.
    pub fn delete(&mut self, at: usize) {
        if at < self.len() {
            self.content.remove(at);
        }
    }
    
    // NOVO: Adiciona o conteúdo de outra linha a esta.
    pub fn append(&mut self, other: &Self) {
        self.content.push_str(&other.content);
    }
    
    // NOVO: Divide a linha em uma posição, retornando a nova linha.
    pub fn split(&mut self, at: usize) -> Self {
        if at >= self.content.len() {
            return Self::default();
        }
        let new_row_content = self.content.split_off(at);
        Self {
            content: new_row_content,
        }
    }
}