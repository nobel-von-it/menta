use ratatui::{
    text::Text,
    widgets::{List, ListItem, Widget},
};

type Pos = (usize, usize);

#[derive(Default, Debug, Clone)]
pub struct MultilineInputWidget {
    lines: Vec<Vec<char>>,
    cursor: Pos,
}

impl MultilineInputWidget {
    pub fn new(s: &str) -> MultilineInputWidget {
        let lines: Vec<Vec<char>> = s.lines().map(|s| s.chars().collect()).collect();
        MultilineInputWidget {
            cursor: (0, 0),
            lines,
        }
    }

    pub fn push(&mut self, c: char) {
        let (row, col) = self.cursor;
        if self.lines.is_empty() {
            self.lines.push(vec![c]);
            self.cursor.1 += 1;
            return;
        }
        self.lines[row].insert(col, c);
        self.cursor.1 += 1;
    }
    pub fn pop(&mut self) {
        let (row, col) = self.cursor;
        if col > 0 {
            self.lines[row].remove(col - 1);
            self.cursor.1 -= 1;
        } else if row > 0 {
            let ch = self.lines[row].remove(0);
            self.lines[row - 1].push(ch);
            self.cursor.0 -= 1;
            self.cursor.1 = self.lines[row - 1].len();
        }
    }

    pub fn left(&mut self) {
        let (row, col) = self.cursor;
        if col > 0 {
            self.cursor.1 -= 1;
        }
    }
    pub fn right(&mut self) {
        let (row, col) = self.cursor;
        if col < self.lines[row].len() {
            self.cursor.1 += 1;
        }
    }
    pub fn up(&mut self) {
        let (row, col) = self.cursor;
        if row > 0 {
            self.cursor.0 -= 1;
            self.cursor.1 = if self.cursor.1 > self.lines[row - 1].len() {
                self.lines[row - 1].len()
            } else {
                self.cursor.1
            };
        } else if row == 0 {
            self.cursor.0 = 0;
            self.cursor.1 = 0;
        }
    }
    pub fn down(&mut self) {
        let (row, col) = self.cursor;
        if row < self.lines.len() - 1 {
            self.cursor.0 += 1;
            self.cursor.1 = if self.cursor.1 > self.lines[row].len() {
                self.lines[row].len()
            } else {
                self.cursor.1
            };
        } else if row == self.lines.len() - 1 {
            self.cursor.0 = self.lines.len() - 1;
            self.cursor.1 = self.lines[row].len();
        }
    }

    pub fn newline(&mut self) {
        let (row, col) = self.cursor;
        self.lines.insert(row + 1, vec![]);
        self.cursor.0 += 1;
        self.cursor.1 = 0;
    }
}

impl Widget for &MultilineInputWidget {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let (row, col) = self.cursor;
        List::from_iter(self.lines.iter().enumerate().map(|(i, line)| {
            let line = if i == row {
                let mut tmp = line.clone();
                tmp.insert(col, '|');
                tmp.iter().collect::<String>()
            } else {
                line.iter().collect::<String>()
            };
            ListItem::new(Text::from(line))
        }))
        .render(area, buf);
    }
}
