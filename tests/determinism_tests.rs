/// Deterministic physics tests to ensure replay consistency
#[cfg(test)]
mod tests {
    use batball_game_engine::ecs::components::*;
    use batball_game_engine::ecs::systems::MovementSystem;
    use batball_game_engine::physics::Physics;

    #[test]
    fn test_physics_determinism_velocity() {
        // Same initial conditions should produce same results
        let mut vel1 = Velocity::new(10.5, -8.3);
        let mut vel2 = Velocity::new(10.5, -8.3);

        let physics = Physics::new(120);
        let dt = physics.timestep();

        // Simulate 100 ticks
        for _ in 0..100 {
            MovementSystem::clamp_velocity(&mut vel1, physics.max_velocity);
            MovementSystem::clamp_velocity(&mut vel2, physics.max_velocity);
        }

        assert_eq!(vel1.vx, vel2.vx);
        assert_eq!(vel1.vy, vel2.vy);
    }

    #[test]
    fn test_physics_determinism_position() {
        let mut pos1 = Transform::new(40.0, 12.0, 1.0, 1.0);
        let mut pos2 = Transform::new(40.0, 12.0, 1.0, 1.0);

        let vel = Velocity::new(5.5, -3.2);
        let physics = Physics::new(120);

        // Simulate 50 frames
        for _ in 0..50 {
            MovementSystem::integrate_position(&mut pos1, &vel, physics.timestep(), false);
            MovementSystem::integrate_position(&mut pos2, &vel, physics.timestep(), false);
        }

        assert!((pos1.position.x - pos2.position.x).abs() < 0.0001);
        assert!((pos1.position.y - pos2.position.y).abs() < 0.0001);
    }

    #[test]
    fn test_fixed_timestep_consistency() {
        let physics_60fps = Physics::new(60);
        let physics_120fps = Physics::new(120);

        assert!((physics_60fps.timestep() - 1.0 / 60.0).abs() < 0.0001);
        assert!((physics_120fps.timestep() - 1.0 / 120.0).abs() < 0.0001);
        assert!(physics_120fps.timestep() < physics_60fps.timestep());
    }

    #[test]
    fn test_velocity_damping_consistency() {
        let physics = Physics::new(120);
        let mut vel = Velocity::new(20.0, 20.0);

        // Apply damping multiple times
        for _ in 0..10 {
            vel.vx *= physics.damping;
            vel.vy *= physics.damping;
        }

        // Should decay consistently
        let expected_vx = 20.0 * physics.damping.powi(10);
        assert!((vel.vx - expected_vx).abs() < 0.0001);
    }

    #[test]
    fn test_collision_determinism() {
        let rect1 = Transform::new(5.0, 5.0, 10.0, 10.0);
        let rect2 = Transform::new(8.0, 8.0, 10.0, 10.0);

        // Multiple checks should be identical
        for _ in 0..100 {
            let collision = batball_game_engine::ecs::systems::CollisionSystem::check_collision(&rect1, &rect2);
            assert!(collision);
        }
    }
}
