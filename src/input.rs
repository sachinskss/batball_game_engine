/// Input system using crossterm for deterministic keyboard handling
use crate::ecs::components::InputAction;
use crossterm::event::{self, Event, KeyCode, KeyEvent};
use std::io;
use std::time::Duration;

pub struct InputSystem {
    last_action: InputAction,
}

impl InputSystem {
    pub fn new() -> Self {
        Self {
            last_action: InputAction::None,
        }
    }

    /// Poll for keyboard input (non-blocking, ~1ms timeout)
    pub fn poll_input(&mut self) -> io::Result<InputAction> {
        if event::poll(Duration::from_millis(1))? {
            if let Event::Key(key) = event::read()? {
                self.last_action = Self::key_to_action(key);
            } else {
                self.last_action = InputAction::None;
            }
        }
        Ok(self.last_action)
    }

    /// Convert keyboard event to action
    fn key_to_action(key: KeyEvent) -> InputAction {
        match key.code {
            KeyCode::Left | KeyCode::Char('a') => InputAction::MoveLeft,
            KeyCode::Right | KeyCode::Char('d') => InputAction::MoveRight,
            KeyCode::Esc | KeyCode::Char('q') => InputAction::Quit,
            KeyCode::Enter | KeyCode::Char(' ') => InputAction::Start, // Start or TryAgain depending on state
            _ => InputAction::None,
        }
    }

    /// Get last polled action
    pub fn get_last_action(&self) -> InputAction {
        self.last_action
    }

    /// Reset action to None
    pub fn reset(&mut self) {
        self.last_action = InputAction::None;
    }
}

impl Default for InputSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_initialization() {
        let input = InputSystem::new();
        assert_eq!(input.get_last_action(), InputAction::None);
    }
}
