/// Game entity components for ECS system
use serde::{Deserialize, Serialize};

/// Position component (x, y in game space)
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

impl Position {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// Velocity component (vx, vy per frame)
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Velocity {
    pub vx: f32,
    pub vy: f32,
}

impl Velocity {
    pub fn new(vx: f32, vy: f32) -> Self {
        Self { vx, vy }
    }

    pub fn zero() -> Self {
        Self { vx: 0.0, vy: 0.0 }
    }
}

/// Size component (width, height)
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

impl Size {
    pub fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }
}

/// Entity type tag
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityType {
    Paddle,
    Ball,
    Brick,
    Wall,
}

/// Brick state for destruction
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BrickState {
    Intact,
    Destroyed,
}

/// Transform combines position and size for AABB operations
#[derive(Clone, Copy, Debug)]
pub struct Transform {
    pub position: Position,
    pub size: Size,
}

impl Transform {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            position: Position { x, y },
            size: Size { width, height },
        }
    }

    /// Get AABB bounds: (min_x, min_y, max_x, max_y)
    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        (
            self.position.x,
            self.position.y,
            self.position.x + self.size.width,
            self.position.y + self.size.height,
        )
    }
}

/// Input action for deterministic replay
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum InputAction {
    None,
    MoveLeft,
    MoveRight,
    Quit,
    Start,
    TryAgain,
}

/// Game state
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Menu,
    Playing,
    GameOver,
}

/// Timestamped input frame for replay
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct InputFrame {
    pub tick: u64,
    pub action: InputAction,
}

/// Snapshot for replay functionality
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameSnapshot {
    pub tick: u64,
    pub score: u32,
    pub level: u32,
    pub game_over: bool,
}

// Game constants for deterministic physics
pub const GAME_WIDTH: f32 = 80.0;
pub const GAME_HEIGHT: f32 = 24.0;
pub const PADDLE_WIDTH: f32 = 10.0;
pub const PADDLE_HEIGHT: f32 = 1.0;
pub const BALL_SIZE: f32 = 1.0;
pub const BRICK_WIDTH: f32 = 8.0;
pub const BRICK_HEIGHT: f32 = 1.0;

pub const BALL_SPEED: f32 = 8.0;
pub const PADDLE_SPEED: f32 = 20.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transform_bounds() {
        let t = Transform::new(10.0, 10.0, 20.0, 20.0);
        assert_eq!(t.bounds(), (10.0, 10.0, 30.0, 30.0));
    }
}
