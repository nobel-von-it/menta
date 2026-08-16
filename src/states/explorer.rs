use crossterm::event::{Event, KeyCode};

use crate::{
    states::Interactable,
    widgets::{StatefulWidget, select_one::SelectOneWidget},
};

#[derive(Debug, Clone)]
pub struct ExplorerState<T: ToString + Clone> {
    selector: SelectOneWidget<T>,
    selected: Option<T>,
}

impl<T: ToString + Clone> ExplorerState<T> {
    pub fn selector(&self) -> &SelectOneWidget<T> {
        &self.selector
    }
}

impl Default for ExplorerState<String> {
    fn default() -> Self {
        ExplorerState {
            selector: SelectOneWidget::new(vec!["a".to_string(), "b".to_string()]),
            selected: None,
        }
    }
}

impl<T: ToString + Clone> StatefulWidget for ExplorerState<T> {
    type State = SelectOneWidget<T>;
    fn state_mut(&mut self) -> &mut Self::State {
        &mut self.selector
    }
}

impl<T: ToString + Clone> Interactable for ExplorerState<T> {
    fn interact(&mut self, event: Event) {
        if let Event::Key(key) = event {
            match key.code {
                KeyCode::Up => {
                    self.selector.up();
                }
                KeyCode::Down => {
                    self.selector.down();
                }
                KeyCode::Enter => {
                    println!("selected: {}", self.selector.selected().to_string());
                    self.selected = Some(self.selector.selected().clone());
                }
                _ => {}
            }
        }
    }
}
