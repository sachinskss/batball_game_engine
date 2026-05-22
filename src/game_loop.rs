/// Main game loop coordinator with async frame pacing
use crate::ecs::components::*;
use crate::ecs::systems::CollisionSide;
use crate::input::InputSystem;
use crate::physics::Physics;
use crate::render::RenderSystem;
use crate::replay::ReplaySession;
use std::io;
use std::time::Instant;

pub struct GameEngine {
    pub score: u32,
    pub level: u32,
    pub game_over: bool,
    pub tick: u64,
    pub lives: u32,
    pub state: GameState,

    // Game entities
    paddle_pos: Position,
    ball_pos: Position,
    ball_vel: Velocity,
    bricks: Vec<(Position, BrickState)>,
    #[allow(dead_code)]
    walls: Vec<Position>,

    // Systems
    physics: Physics,
    render: RenderSystem,
    input: InputSystem,
    replay: Option<ReplaySession>,

    // Frame timing
    render_fps: u32,
    physics_fps: u32,
    last_render: Instant,
    last_physics: Instant,
}

impl GameEngine {
    /// Create new game engine with 60fps render and 120fps physics
    pub fn new() -> io::Result<Self> {
        let render = RenderSystem::new(GAME_WIDTH as usize, GAME_HEIGHT as usize)?;

        Ok(Self {
            score: 0,
            level: 1,
            game_over: false,
            tick: 0,
            lives: 3,
            state: GameState::Menu,

            paddle_pos: Position::new(GAME_WIDTH / 2.0 - PADDLE_WIDTH / 2.0, GAME_HEIGHT - 2.0),
            ball_pos: Position::new(GAME_WIDTH / 2.0, GAME_HEIGHT / 2.0),
            ball_vel: Velocity::new(0.0, BALL_SPEED), // Start moving straight down
            bricks: Self::create_brick_layout(),
            walls: Self::create_walls(),

            physics: Physics::new(120),
            render,
            input: InputSystem::new(),
            replay: Some(ReplaySession::new()),

            render_fps: 60,
            physics_fps: 120,
            last_render: Instant::now(),
            last_physics: Instant::now(),
        })
    }

    /// Initialize brick layout for level
    fn create_brick_layout() -> Vec<(Position, BrickState)> {
        let mut bricks = Vec::with_capacity(20);
        for row in 0..4 {
            for col in 0..5 {
                let x = 5.0 + col as f32 * (BRICK_WIDTH + 2.0);
                let y = 2.0 + row as f32 * (BRICK_HEIGHT + 1.0);
                bricks.push((Position::new(x, y), BrickState::Intact));
            }
        }
        bricks
    }

    /// Create game boundaries
    fn create_walls() -> Vec<Position> {
        vec![
            Position::new(0.0, 0.0),                   // Top wall
            Position::new(0.0, 0.0),                   // Left wall
            Position::new(GAME_WIDTH - 1.0, 0.0),      // Right wall
            Position::new(0.0, GAME_HEIGHT - 1.0),     // Bottom wall
        ]
    }

    /// Run single physics tick
    fn update_physics(&mut self) {
        // Handle input
        let _ = self.input.poll_input();
        let action = self.input.get_last_action();

        match self.state {
            GameState::Menu => {
                if action == InputAction::Start {
                    self.state = GameState::Playing;
                    self.reset_ball();
                }
            }
            GameState::Playing => {
                self.handle_playing_input(action);
                self.update_ball_physics();
                self.check_collisions();
                self.check_game_conditions();
            }
            GameState::GameOver => {
                if action == InputAction::Start { // Reuse Start for TryAgain
                    self.reset_game();
                }
            }
        }

        // Record for replay
        if let Some(ref mut replay) = self.replay {
            replay.record_input(self.tick, action);
        }

        self.tick += 1;
    }

    fn handle_playing_input(&mut self, action: InputAction) {
        match action {
            InputAction::MoveLeft => {
                let mut paddle_transform = Transform::new(
                    self.paddle_pos.x,
                    self.paddle_pos.y,
                    PADDLE_WIDTH,
                    PADDLE_HEIGHT,
                );
                self.physics.update_paddle(&mut paddle_transform, -PADDLE_SPEED);
                self.paddle_pos = paddle_transform.position;
            }
            InputAction::MoveRight => {
                let mut paddle_transform = Transform::new(
                    self.paddle_pos.x,
                    self.paddle_pos.y,
                    PADDLE_WIDTH,
                    PADDLE_HEIGHT,
                );
                self.physics.update_paddle(&mut paddle_transform, PADDLE_SPEED);
                self.paddle_pos = paddle_transform.position;
            }
            InputAction::Quit => self.game_over = true,
            _ => {}
        }
    }

    fn update_ball_physics(&mut self) {
        let mut ball_transform = Transform::new(
            self.ball_pos.x,
            self.ball_pos.y,
            BALL_SIZE,
            BALL_SIZE,
        );

        // Don't clamp ball position if it's falling off the bottom
        let should_clamp = !(self.ball_pos.y >= GAME_HEIGHT - BALL_SIZE && self.ball_vel.vy > 0.0);
        self.physics.update_ball_custom(&mut ball_transform, &mut self.ball_vel, should_clamp);
        self.ball_pos = ball_transform.position;
    }

    fn check_collisions(&mut self) {
        let mut ball_transform = Transform::new(
            self.ball_pos.x,
            self.ball_pos.y,
            BALL_SIZE,
            BALL_SIZE,
        );

        // Check ball collisions with paddle
        let paddle_transform = Transform::new(
            self.paddle_pos.x,
            self.paddle_pos.y,
            PADDLE_WIDTH,
            PADDLE_HEIGHT,
        );

        if let Some(side) = Physics::resolve_ball_collision(
            &mut ball_transform,
            &paddle_transform,
            &mut self.ball_vel,
            Some(0.0),
        ) {
            if side == CollisionSide::Top {
                // Calculate angle based on hit position
                let paddle_center = self.paddle_pos.x + PADDLE_WIDTH / 2.0;
                let ball_center = ball_transform.position.x + BALL_SIZE / 2.0;
                let hit_offset = (ball_center - paddle_center) / (PADDLE_WIDTH / 2.0);
                self.ball_vel.vx = hit_offset * BALL_SPEED;
                self.ball_vel.vy = -BALL_SPEED; // Ensure upward bounce

                // Normalize velocity to maintain constant speed
                let speed = (self.ball_vel.vx * self.ball_vel.vx + self.ball_vel.vy * self.ball_vel.vy).sqrt();
                if speed > 0.0 {
                    self.ball_vel.vx = self.ball_vel.vx / speed * BALL_SPEED;
                    self.ball_vel.vy = self.ball_vel.vy / speed * BALL_SPEED;
                }
            }
        }

        // Check brick collisions
        for (brick_pos, state) in self.bricks.iter_mut() {
            if *state == BrickState::Destroyed {
                continue;
            }
            let brick_transform = Transform::new(brick_pos.x, brick_pos.y, BRICK_WIDTH, BRICK_HEIGHT);

            if let Some(_collision) =
                Physics::resolve_ball_collision(&mut ball_transform, &brick_transform, &mut self.ball_vel, None)
            {
                *state = BrickState::Destroyed;
                self.score += 10;
            }
        }

        // Sync position from collision system
        self.ball_pos = ball_transform.position;

        // Check wall collisions - now using corrected position from entity collisions
        // Top wall (y = 0)
        if self.ball_pos.y <= 0.0 {
            self.ball_vel.vy = self.ball_vel.vy.abs(); // Ensure moving down
            self.ball_pos.y = 0.0;
        }

        // Left wall (x = 0)
        if self.ball_pos.x <= 0.0 {
            self.ball_vel.vx = self.ball_vel.vx.abs(); // Ensure moving right
            self.ball_pos.x = 0.0;
        }

        // Right wall (x = GAME_WIDTH - BALL_SIZE)
        if self.ball_pos.x >= GAME_WIDTH - BALL_SIZE {
            self.ball_vel.vx = -self.ball_vel.vx.abs(); // Ensure moving left
            self.ball_pos.x = GAME_WIDTH - BALL_SIZE;
        }
    }

    fn check_game_conditions(&mut self) {
        // Check ball fell off (gone below the screen)
        if self.ball_pos.y > GAME_HEIGHT {
            self.lives = self.lives.saturating_sub(1);
            if self.lives == 0 {
                self.state = GameState::GameOver;
                self.game_over = true;
            } else {
                self.reset_ball();
            }
        }

        // Check win condition
        if self.bricks.iter().all(|(_, s)| *s == BrickState::Destroyed) {
            self.level += 1;
            self.bricks = Self::create_brick_layout();
        }
    }

    fn reset_ball(&mut self) {
        self.ball_pos = Position::new(GAME_WIDTH / 2.0, GAME_HEIGHT / 2.0);
        self.ball_vel = Velocity::new(0.5, BALL_SPEED); // Slight angle instead of straight down
        self.paddle_pos = Position::new(GAME_WIDTH / 2.0 - PADDLE_WIDTH / 2.0, GAME_HEIGHT - 2.0);
    }

    fn reset_game(&mut self) {
        self.score = 0;
        self.level = 1;
        self.lives = 3;
        self.state = GameState::Playing;
        self.game_over = false;
        self.bricks = Self::create_brick_layout();
        self.reset_ball();
    }

    /// Run single render frame
    fn render_frame(&mut self) -> io::Result<()> {
        self.render.clear();

        match self.state {
            GameState::Menu => {
                self.render.draw_text(GAME_WIDTH as usize / 2 - 10, GAME_HEIGHT as usize / 2 - 2, "BATBALL GAME");
                self.render.draw_text(GAME_WIDTH as usize / 2 - 15, GAME_HEIGHT as usize / 2, "Press ENTER or SPACE to Start");
                self.render.draw_text(GAME_WIDTH as usize / 2 - 10, GAME_HEIGHT as usize / 2 + 2, "Use A/D or Left/Right to move");
            }
            GameState::Playing => {
                // Draw paddle
                self.render.draw_rect(
                    self.paddle_pos,
                    Size::new(PADDLE_WIDTH, PADDLE_HEIGHT),
                    '█',
                );

                // Draw ball
                self.render
                    .draw_rect(self.ball_pos, Size::new(BALL_SIZE, BALL_SIZE), '●');

                // Draw bricks
                for (pos, state) in &self.bricks {
                    if *state == BrickState::Intact {
                        self.render
                            .draw_rect(*pos, Size::new(BRICK_WIDTH, BRICK_HEIGHT), '#');
                    }
                }

                // Draw walls
                if let [top, left, right, bottom] = &self.walls[..] {
                    self.render.draw_rect(*top, Size::new(GAME_WIDTH, 1.0), '=');
                    self.render.draw_rect(*left, Size::new(1.0, GAME_HEIGHT), '|');
                    self.render.draw_rect(*right, Size::new(1.0, GAME_HEIGHT), '|');
                    self.render.draw_rect(*bottom, Size::new(GAME_WIDTH, 1.0), '=');
                }

                // Draw UI
                let score_text = format!("Score: {} | Level: {} | Lives: {}", self.score, self.level, self.lives);
                self.render.draw_text(1, 1, &score_text);
            }
            GameState::GameOver => {
                let center_x = (GAME_WIDTH as usize) / 2;
                self.render.draw_text(center_x.saturating_sub(5), (GAME_HEIGHT as usize) / 2 - 2, "GAME OVER");
                let final_score = format!("Final Score: {} (Level {})", self.score, self.level);
                let score_x = center_x.saturating_sub(final_score.len() / 2);
                self.render.draw_text(score_x, (GAME_HEIGHT as usize) / 2, &final_score);
                self.render.draw_text(center_x.saturating_sub(15), (GAME_HEIGHT as usize) / 2 + 2, "Press ENTER or SPACE to Try Again");
            }
        }

        self.render.render()?;
        Ok(())
    }

    /// Main game loop (should be called regularly)
    pub fn update(&mut self) -> io::Result<bool> {
        let now = Instant::now();
        let physics_dt = 1.0 / self.physics_fps as f32;
        let render_dt = 1.0 / self.render_fps as f32;

        // Catch up on physics ticks
        while now.duration_since(self.last_physics).as_secs_f32() >= physics_dt {
            self.update_physics();
            self.last_physics += std::time::Duration::from_secs_f64(physics_dt as f64);
        }

        // Render if it's time
        if now.duration_since(self.last_render).as_secs_f32() >= render_dt {
            self.render_frame()?;
            self.last_render = now;
        }

        Ok(!self.game_over)
    }

    /// Enable replay recording
    pub fn enable_replay(&mut self) {
        self.replay = Some(ReplaySession::new());
    }

    /// Disable replay and return session
    pub fn take_replay(&mut self) -> Option<ReplaySession> {
        self.replay.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        // Skip test in CI (terminal mode not available)
        if std::env::var("CI").is_ok() {
            return;
        }
    }
}
