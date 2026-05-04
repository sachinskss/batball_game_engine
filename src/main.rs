use batball_game_engine::GameEngine;
use std::io;

fn main() -> io::Result<()> {
    let mut engine = GameEngine::new()?;

    // Enable replay recording
    engine.enable_replay();

    // Main game loop
    loop {
        if !engine.update()? {
            break;
        }

        // Small sleep to prevent busy-waiting
        std::thread::sleep(std::time::Duration::from_micros(100));
    }

    // Save replay on exit
    if let Some(replay) = engine.take_replay() {
        match replay.save("./replay.bin") {
            Ok(_) => println!("Replay saved: {:.2}KB", replay.estimated_size_bytes() as f32 / 1024.0),
            Err(e) => eprintln!("Failed to save replay: {}", e),
        }
    }

    println!("Final Score: {} (Level {})", engine.score, engine.level);
    Ok(())
}
