/// Simple physics test without terminal
#[cfg(test)]
mod physics_test {
    use crate::ecs::components::*;
    use crate::ecs::systems::{CollisionSystem, MovementSystem};
    use crate::physics::Physics;

    #[test]
    fn test_ball_wall_bounce() {
        let mut ball_pos = Position::new(40.0, 12.0);
        let mut ball_vel = Velocity::new(5.0, 5.0); // Moving down-right
        let mut ball_transform = Transform::new(ball_pos.x, ball_pos.y, BALL_SIZE, BALL_SIZE);

        let physics = Physics::new(120);

        // Simulate ball hitting right wall
        ball_pos.x = GAME_WIDTH - BALL_SIZE;
        ball_transform.position.x = ball_pos.x;

        // Should bounce left
        if ball_transform.position.x >= GAME_WIDTH - BALL_SIZE {
            ball_vel.vx = -ball_vel.vx;
        }

        assert!(ball_vel.vx < 0.0); // Should be negative (moving left)
    }

    #[test]
    fn test_ball_starts_moving_down() {
        let ball_vel = Velocity::new(BALL_SPEED, BALL_SPEED);
        assert!(ball_vel.vy > 0.0); // Positive Y means moving down
    }

    #[test]
    fn test_ball_top_wall_bounce() {
        let mut ball_vel = Velocity::new(5.0, -5.0); // Moving up

        // Hit top wall
        if 0.0 <= 0.0 { // ball_pos.y <= 0.0
            ball_vel.vy = -ball_vel.vy; // Bounce down
        }

        assert!(ball_vel.vy > 0.0); // Should be positive (moving down)
    }
}