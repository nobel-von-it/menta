use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::Text,
    widgets::{Block, Borders, List, ListItem, Widget},
};

#[derive(Default, Debug, Clone)]
pub struct SelectOneWidget<T: ToString> {
    items: Vec<T>,
    selected: usize,
}

impl<T: ToString> SelectOneWidget<T> {
    pub fn new(items: Vec<T>) -> SelectOneWidget<T> {
        SelectOneWidget { items, selected: 0 }
    }

    pub fn up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }
    pub fn down(&mut self) {
        if self.selected < self.items.len() - 1 {
            self.selected += 1;
        }
    }
    pub fn goto(&mut self, index: usize) {
        self.selected = index;
    }

    pub fn selected(&self) -> &T {
        &self.items[self.selected]
    }
}
impl<T: ToString> Widget for &SelectOneWidget<T> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let items: Vec<_> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let text = if self.selected == i {
                    Text::styled(
                        item.to_string(),
                        Style::default().fg(ratatui::style::Color::LightYellow),
                    )
                } else {
                    Text::raw(item.to_string())
                };
                ListItem::new(text)
            })
            .collect();
        List::new(items)
            .block(Block::default().borders(Borders::ALL).title("Select One"))
            .style(Style::default().fg(ratatui::style::Color::White))
            .highlight_style(Style::default().fg(ratatui::style::Color::LightYellow))
            .highlight_symbol(">> ")
            .render(area, buf);
    }
}
