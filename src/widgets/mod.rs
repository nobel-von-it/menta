pub mod multiline_input;
pub mod select_one;
pub mod simple_input;

pub trait StatefulWidget {
    type State;
    fn state_mut(&mut self) -> &mut Self::State;
}
