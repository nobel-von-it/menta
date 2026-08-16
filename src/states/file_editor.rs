use crossterm::event::{Event, KeyCode};

use crate::{
    states::Interactable,
    widgets::{StatefulWidget, multiline_input::MultilineInputWidget, select_one::SelectOneWidget},
};

#[derive(Debug, Clone, Default)]
pub struct FileEditorState {
    multiline_input: MultilineInputWidget,
}

impl FileEditorState {
    pub fn multiline_input(&self) -> &MultilineInputWidget {
        &self.multiline_input
    }
}

impl StatefulWidget for FileEditorState {
    type State = MultilineInputWidget;
    fn state_mut(&mut self) -> &mut Self::State {
        &mut self.multiline_input
    }
}

impl Interactable for FileEditorState {
    fn interact(&mut self, event: Event) {
        if let Event::Key(key) = event {
            match key.code {
                KeyCode::Up => {
                    self.multiline_input.up();
                }
                KeyCode::Down => {
                    self.multiline_input.down();
                }
                KeyCode::Left => {
                    self.multiline_input.left();
                }
                KeyCode::Right => {
                    self.multiline_input.right();
                }
                KeyCode::Backspace => {
                    self.multiline_input.pop();
                }
                KeyCode::Char(c) => {
                    self.multiline_input.push(c);
                }
                KeyCode::Enter => {
                    self.multiline_input.newline();
                }
                _ => {}
            }
        }
    }
}
