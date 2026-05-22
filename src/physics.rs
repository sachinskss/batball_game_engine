/// Deterministic physics engine with fixed timestep
use crate::ecs::components::*;
use crate::ecs::systems::{CollisionSide, CollisionSystem, MovementSystem};

pub struct Physics {
    pub dt: f32,           // Fixed timestep
    pub gravity: f32,      // Gravity acceleration
    pub max_velocity: f32, // Velocity ceiling for stability
    pub damping: f32,      // Velocity damping factor
}

impl Physics {
    pub fn new(fps: u32) -> Self {
        Self {
            dt: 1.0 / fps as f32,
            gravity: 0.0, // No gravity for breakout-style physics
            max_velocity: 30.0,
            damping: 1.0, // No damping for constant speed
        }
    }

    /// Update ball position with velocity
    pub fn update_ball(&self, transform: &mut Transform, velocity: &mut Velocity) {
        // Apply gravity
        velocity.vy += self.gravity * self.dt;

        // Clamp velocity
        MovementSystem::clamp_velocity(velocity, self.max_velocity);

        // Integrate position with clamping to keep ball in bounds for rendering
        MovementSystem::integrate_position(transform, velocity, self.dt, true);
    }

    /// Update ball position with custom clamping
    pub fn update_ball_custom(&self, transform: &mut Transform, velocity: &mut Velocity, clamp: bool) {
        // Apply gravity
        velocity.vy += self.gravity * self.dt;

        // Clamp velocity
        MovementSystem::clamp_velocity(velocity, self.max_velocity);

        // Integrate position with optional clamping
        MovementSystem::integrate_position(transform, velocity, self.dt, clamp);
    }

    /// Update paddle position with input-based movement
    pub fn update_paddle(&self, transform: &mut Transform, input_vx: f32) {
        let paddle_velocity = Velocity::new(input_vx, 0.0);
        MovementSystem::integrate_position(transform, &paddle_velocity, self.dt, true);
    }

    /// Check collision and resolve ball physics
    pub fn resolve_ball_collision(
        ball_transform: &mut Transform,
        other_transform: &Transform,
        ball_velocity: &mut Velocity,
        paddle_vx: Option<f32>,
    ) -> Option<CollisionSide> {
        if CollisionSystem::check_collision(ball_transform, other_transform) {
            let side = CollisionSystem::get_collision_side(ball_transform, other_transform);
            CollisionSystem::reflect_velocity(ball_transform, other_transform, ball_velocity, side, paddle_vx);
            Some(side)
        } else {
            None
        }
    }

    /// Return physics timestep
    pub fn timestep(&self) -> f32 {
        self.dt
    }
}

impl Default for Physics {
    fn default() -> Self {
        Self::new(120)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_physics_creation() {
        let physics = Physics::new(120);
        assert!((physics.dt - 1.0 / 120.0).abs() < 0.0001);
    }

    #[test]
    fn test_velocity_clamping() {
        let physics = Physics::new(120);
        let mut vel = Velocity::new(100.0, 100.0);
        MovementSystem::clamp_velocity(&mut vel, physics.max_velocity);
        assert!(vel.vx.abs() <= physics.max_velocity);
        assert!(vel.vy.abs() <= physics.max_velocity);
    }
}
