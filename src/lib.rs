/// Bat-and-ball game engine for terminal with deterministic physics and zero-allocation hot paths
pub mod ecs;
pub mod game_loop;
pub mod input;
pub mod network;
pub mod physics;
pub mod render;
pub mod replay;

pub use ecs::components;
pub use game_loop::GameEngine;
pub use physics::Physics;
pub use render::RenderSystem;
