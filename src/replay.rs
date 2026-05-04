/// Replay system for deterministic game state saving and loading
use crate::ecs::components::{InputFrame, InputAction, GameSnapshot};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

/// Complete replay session with all inputs
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReplaySession {
    pub frames: Vec<InputFrame>,
    pub snapshots: Vec<GameSnapshot>,
    pub duration_ticks: u64,
}

impl ReplaySession {
    pub fn new() -> Self {
        Self {
            frames: Vec::with_capacity(7200), // ~60 seconds at 120fps
            snapshots: Vec::with_capacity(60),
            duration_ticks: 0,
        }
    }

    /// Record input frame
    pub fn record_input(&mut self, tick: u64, action: InputAction) {
        self.frames.push(InputFrame { tick, action });
    }

    /// Record game snapshot for validation
    pub fn record_snapshot(&mut self, snapshot: GameSnapshot) {
        self.snapshots.push(snapshot);
    }

    /// Save replay to binary file
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let bytes = bincode::serialize(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;

        let mut file = File::create(path)?;
        file.write_all(&bytes)?;
        Ok(())
    }

    /// Load replay from binary file
    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;

        bincode::deserialize(&bytes)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))
    }

    /// Get input at frame index
    pub fn get_input_at(&self, tick: u64) -> Option<InputAction> {
        self.frames
            .binary_search_by_key(&tick, |f| f.tick)
            .ok()
            .map(|idx| self.frames[idx].action)
    }

    /// Estimate file size (rough)
    pub fn estimated_size_bytes(&self) -> usize {
        self.frames.len() * 16 + self.snapshots.len() * 32
    }
}

impl Default for ReplaySession {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_replay_recording() {
        let mut replay = ReplaySession::new();
        replay.record_input(0, InputAction::MoveLeft);
        replay.record_input(1, InputAction::MoveRight);

        assert_eq!(replay.frames.len(), 2);
        assert_eq!(replay.get_input_at(0), Some(InputAction::MoveLeft));
    }

    #[test]
    fn test_replay_size_estimation() {
        let mut replay = ReplaySession::new();
        for i in 0..100 {
            replay.record_input(i, InputAction::None);
        }
        let size = replay.estimated_size_bytes();
        assert!(size > 0);
    }
}
