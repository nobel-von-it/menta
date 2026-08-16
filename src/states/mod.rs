pub mod explorer;
pub mod file_editor;
pub mod root;

pub trait Interactable {
    fn interact(&mut self, event: crossterm::event::Event);
}
