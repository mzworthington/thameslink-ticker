use crate::display::DisplayState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayMailbox {
    latest: DisplayState,
}

impl DisplayMailbox {
    #[must_use]
    pub const fn new(initial: DisplayState) -> Self {
        Self { latest: initial }
    }

    pub fn publish(&mut self, state: DisplayState) {
        self.latest = state;
    }

    #[must_use]
    pub fn latest(&self) -> DisplayState {
        self.latest.clone()
    }
}
