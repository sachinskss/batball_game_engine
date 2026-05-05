/// Physics performance benchmark with criterion
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use batball_game_engine::ecs::components::*;
use batball_game_engine::ecs::systems::{CollisionSystem, MovementSystem};

fn bench_position_integration(c: &mut Criterion) {
    c.bench_function("integrate_position_1000", |b| {
        let mut transform = black_box(Transform::new(40.0, 12.0, 1.0, 1.0));
        let velocity = black_box(Velocity::new(5.5, -3.2));
        let dt = black_box(1.0 / 120.0);

        b.iter(|| {
            for _ in 0..1000 {
                MovementSystem::integrate_position(&mut transform, &velocity, dt, false);
            }
        });
    });
}

fn bench_aabb_collision(c: &mut Criterion) {
    c.bench_function("aabb_collision_check_1000", |b| {
        let rect1 = black_box(Transform::new(5.0, 5.0, 10.0, 10.0));
        let rect2 = black_box(Transform::new(8.0, 8.0, 10.0, 10.0));

        b.iter(|| {
            for _ in 0..1000 {
                CollisionSystem::check_collision(&rect1, &rect2);
            }
        });
    });
}

fn bench_collision_side_detection(c: &mut Criterion) {
    c.bench_function("collision_side_detection_100", |b| {
        let rect1 = black_box(Transform::new(5.0, 5.0, 10.0, 10.0));
        let rect2 = black_box(Transform::new(8.0, 8.0, 10.0, 10.0));

        b.iter(|| {
            for _ in 0..100 {
                CollisionSystem::get_collision_side(&rect1, &rect2);
            }
        });
    });
}

fn bench_velocity_clamping(c: &mut Criterion) {
    c.bench_function("velocity_clamping_1000", |b| {
        let mut vel = black_box(Velocity::new(100.0, 100.0));
        let max_vel = black_box(30.0);

        b.iter(|| {
            for _ in 0..1000 {
                MovementSystem::clamp_velocity(&mut vel, max_vel);
            }
        });
    });
}

criterion_group!(
    benches,
    bench_position_integration,
    bench_aabb_collision,
    bench_collision_side_detection,
    bench_velocity_clamping
);
criterion_main!(benches);
