/// Integration tests for game engine
#[cfg(test)]
mod tests {
    use batball_game_engine::ecs::components::*;
    use batball_game_engine::ecs::systems::{CollisionSystem, MovementSystem};
    use batball_game_engine::physics::Physics;
    use batball_game_engine::replay::ReplaySession;

    #[test]
    fn test_paddle_movement() {
        let mut transform = Transform::new(40.0, 22.0, PADDLE_WIDTH, PADDLE_HEIGHT);
        let velocity = Velocity::new(20.0, 0.0);

        let physics = Physics::new(120);
        MovementSystem::integrate_position(&mut transform, &velocity, physics.dt, true);

        assert!(transform.position.x > 40.0);
        assert_eq!(transform.position.y, 22.0); // No vertical movement
    }

    #[test]
    fn test_ball_reflection_top() {
        let mut ball_transform = Transform::new(10.0, 10.0, 1.0, 1.0);
        let collision = CollisionSystem::get_collision_side(
            &ball_transform,
            &Transform::new(10.0, 5.0, 10.0, 1.0),
        );
        let mut ball_vel = Velocity::new(5.0, -5.0);

        CollisionSystem::reflect_velocity(
            &mut ball_transform,
            &Transform::new(10.0, 5.0, 10.0, 1.0),
            &mut ball_vel,
            collision,
            None,
        );

        // Should reflect vy
        assert!(ball_vel.vy > 0.0);
        assert_eq!(ball_vel.vx, 5.0);
    }

    #[test]
    fn test_boundary_clamping() {
        let mut transform = Transform::new(75.0, 22.0, PADDLE_WIDTH, PADDLE_HEIGHT);
        let velocity = Velocity::new(50.0, 0.0); // Excessive velocity

        let physics = Physics::new(120);
        MovementSystem::integrate_position(&mut transform, &velocity, physics.dt, true);

        // Should clamp to game boundary
        assert!(transform.position.x + PADDLE_WIDTH <= GAME_WIDTH);
    }

    #[test]
    fn test_replay_recording() {
        let mut replay = ReplaySession::new();

        replay.record_input(0, InputAction::MoveLeft);
        replay.record_input(1, InputAction::MoveRight);
        replay.record_input(2, InputAction::None);

        assert_eq!(replay.frames.len(), 3);
        assert_eq!(replay.get_input_at(0), Some(InputAction::MoveLeft));
        assert_eq!(replay.get_input_at(1), Some(InputAction::MoveRight));
    }

    #[test]
    fn test_brick_state_tracking() {
        let brick_intact = BrickState::Intact;
        let brick_destroyed = BrickState::Destroyed;

        assert_ne!(brick_intact, brick_destroyed);
        assert_eq!(brick_intact, BrickState::Intact);
    }
}
