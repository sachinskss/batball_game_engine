/// System implementations for game logic
use super::components::*;

/// Enum for collision detection results
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollisionSide {
    Top,
    Bottom,
    Left,
    Right,
}

pub struct MovementSystem;

impl MovementSystem {
    /// Update entity velocity with clamping
    pub fn clamp_velocity(velocity: &mut Velocity, max_vel: f32) {
        if velocity.vx.abs() > max_vel {
            velocity.vx = velocity.vx.signum() * max_vel;
        }
        if velocity.vy.abs() > max_vel {
            velocity.vy = velocity.vy.signum() * max_vel;
        }
    }

    /// Update position based on velocity with optional boundary clamping
    pub fn integrate_position(transform: &mut Transform, velocity: &Velocity, dt: f32, clamp: bool) {
        let new_x = transform.position.x + velocity.vx * dt;
        let new_y = transform.position.y + velocity.vy * dt;

        if clamp {
            transform.position.x = new_x.max(0.0).min(GAME_WIDTH - transform.size.width);
            transform.position.y = new_y.max(0.0).min(GAME_HEIGHT - transform.size.height);
        } else {
            transform.position.x = new_x;
            transform.position.y = new_y;
        }
    }
}

pub struct CollisionSystem;

impl CollisionSystem {
    /// Check AABB collision between two entities
    pub fn check_collision(a: &Transform, b: &Transform) -> bool {
        let (a_min_x, a_min_y, a_max_x, a_max_y) = a.bounds();
        let (b_min_x, b_min_y, b_max_x, b_max_y) = b.bounds();

        !(a_max_x <= b_min_x || a_min_x >= b_max_x || a_max_y <= b_min_y || a_min_y >= b_max_y)
    }

    /// Determine which side of object b collides with object a
    pub fn get_collision_side(a: &Transform, b: &Transform) -> CollisionSide {
        let (a_min_x, a_min_y, a_max_x, a_max_y) = a.bounds();
        let (b_min_x, b_min_y, b_max_x, b_max_y) = b.bounds();

        // Calculate overlap in each direction
        let overlap_left = a_max_x - b_min_x;
        let overlap_right = b_max_x - a_min_x;
        let overlap_top = a_max_y - b_min_y;
        let overlap_bottom = b_max_y - a_min_y;

        // Find minimum overlap
        let min_overlap = overlap_left.min(overlap_right).min(overlap_top).min(overlap_bottom);

        if (min_overlap - overlap_top).abs() < f32::EPSILON {
            CollisionSide::Top
        } else if (min_overlap - overlap_bottom).abs() < f32::EPSILON {
            CollisionSide::Bottom
        } else if (min_overlap - overlap_left).abs() < f32::EPSILON {
            CollisionSide::Left
        } else {
            CollisionSide::Right
        }
    }

    /// Resolve ball collision with reflection and position correction
    pub fn reflect_velocity(
        ball_transform: &mut Transform,
        other_transform: &Transform,
        velocity: &mut Velocity,
        side: CollisionSide,
        paddle_vx: Option<f32>,
    ) {
        // First, correct position to prevent penetration
        match side {
            CollisionSide::Top => {
                ball_transform.position.y = other_transform.position.y - ball_transform.size.height;
            }
            CollisionSide::Bottom => {
                ball_transform.position.y = other_transform.position.y + other_transform.size.height;
            }
            CollisionSide::Left => {
                ball_transform.position.x = other_transform.position.x - ball_transform.size.width;
            }
            CollisionSide::Right => {
                ball_transform.position.x = other_transform.position.x + other_transform.size.width;
            }
        }

        // Then reflect velocity
        match side {
            CollisionSide::Top | CollisionSide::Bottom => {
                velocity.vy = -velocity.vy;
            }
            CollisionSide::Left | CollisionSide::Right => {
                velocity.vx = -velocity.vx;
            }
        }

        // Transfer paddle momentum
        if let Some(pvx) = paddle_vx {
            if side == CollisionSide::Top {
                velocity.vx += pvx * 0.5;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aabb_collision() {
        let rect1 = Transform::new(0.0, 0.0, 10.0, 10.0);
        let rect2 = Transform::new(5.0, 5.0, 10.0, 10.0);
        assert!(CollisionSystem::check_collision(&rect1, &rect2));
    }

    #[test]
    fn test_no_collision() {
        let rect1 = Transform::new(0.0, 0.0, 10.0, 10.0);
        let rect2 = Transform::new(20.0, 20.0, 10.0, 10.0);
        assert!(!CollisionSystem::check_collision(&rect1, &rect2));
    }
}
