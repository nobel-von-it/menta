mod states;
mod widgets;

use crossterm::event::{Event, KeyCode};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::Text,
    widgets::{Block, Borders, List, ListItem, Paragraph, Widget},
};

use crate::{
    states::{
        Interactable, explorer::ExplorerState, file_editor::FileEditorState, root::RootState,
    },
    widgets::{StatefulWidget, select_one::SelectOneWidget, simple_input::SimpleInputWidget},
};

#[derive(Debug, Clone)]
enum AppState {
    Root(RootState),
    Explorer(ExplorerState<String>),
    FileEditor(FileEditorState),
}

impl Default for AppState {
    fn default() -> Self {
        AppState::Root(RootState::default())
    }
}

#[derive(Default, Debug, Clone)]
struct App {
    state: AppState,

    // TODO: add a way to exit the app
    exit: bool,
}

impl App {
    fn new() -> App {
        App {
            state: AppState::Root(RootState::default()),
            exit: false,
        }
    }

    fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        loop {
            terminal.draw(|frame| self.draw(frame))?;
            if self.exit {
                break Ok(());
            }
            let event = crossterm::event::read()?;
            if let Event::Key(key) = event {
                match key.code {
                    KeyCode::Esc => {
                        self.exit = true;
                        continue;
                    }
                    KeyCode::Tab => match self.state {
                        AppState::Root(_) => {
                            self.state = AppState::Explorer(ExplorerState::default());
                        }
                        AppState::Explorer(_) => {
                            self.state = AppState::FileEditor(FileEditorState::default());
                        }
                        AppState::FileEditor(_) => {
                            self.state = AppState::Root(RootState::default());
                        }
                    },
                    _ => {}
                }
            }
            match &mut self.state {
                AppState::Root(state) => state.interact(event),
                AppState::Explorer(state) => state.interact(event),
                AppState::FileEditor(state) => state.interact(event),
            };
        }
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        match &self.state {
            AppState::Root(state) => state.input().render(area, buf),
            AppState::Explorer(state) => state.selector().render(area, buf),
            AppState::FileEditor(state) => state.multiline_input().render(area, buf),
        }
    }
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let mut app = App::new();
    ratatui::run(|terminal| app.run(terminal))?;
    Ok(())
}

fn render(frame: &mut Frame) {
    frame.render_widget("hello world", frame.area());
}
