use ratatui::{buffer::Buffer, layout::Rect, style::Style, text::Text, widgets::Widget};

#[derive(Default, Debug, Clone)]
pub struct SimpleInputWidget {
    chars: Vec<char>,
    cursor: usize,
}

impl SimpleInputWidget {
    pub fn new(s: &str) -> SimpleInputWidget {
        let chars: Vec<char> = s.chars().collect();
        SimpleInputWidget {
            cursor: chars.len(),
            chars,
        }
    }

    pub fn push(&mut self, c: char) {
        self.chars.insert(self.cursor, c);
        self.cursor += 1;
    }
    pub fn pop(&mut self) {
        if self.cursor > 0 {
            self.chars.remove(self.cursor - 1);
            self.cursor -= 1;
        }
    }
    pub fn clear(&mut self) {
        self.chars.clear();
        self.cursor = 0;
    }

    pub fn left(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }
    pub fn right(&mut self) {
        if self.cursor < self.chars.len() {
            self.cursor += 1;
        }
    }
}

impl Widget for &SimpleInputWidget {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        let mut chars = self.chars.clone();
        chars.insert(self.cursor, '|');
        let str = String::from_iter(chars);
        Text::styled(str, Style::default().fg(ratatui::style::Color::LightYellow))
            .render(area, buf);
    }
}
