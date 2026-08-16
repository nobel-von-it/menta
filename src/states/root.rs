use crossterm::event::{Event, KeyCode};

use crate::{
    states::Interactable,
    widgets::{StatefulWidget, simple_input::SimpleInputWidget},
};

#[derive(Default, Debug, Clone)]
pub struct RootState {
    input: SimpleInputWidget,
}

impl RootState {
    pub fn input(&self) -> &SimpleInputWidget {
        &self.input
    }
}

impl StatefulWidget for RootState {
    type State = SimpleInputWidget;
    fn state_mut(&mut self) -> &mut Self::State {
        &mut self.input
    }
}

impl Interactable for RootState {
    fn interact(&mut self, event: Event) {
        if let Event::Key(key) = event {
            match key.code {
                KeyCode::Char(c) => {
                    self.input.push(c);
                }
                KeyCode::Left => {
                    self.input.left();
                }
                KeyCode::Right => {
                    self.input.right();
                }
                KeyCode::Backspace => {
                    self.input.pop();
                }
                _ => {}
            }
        }
    }
}
