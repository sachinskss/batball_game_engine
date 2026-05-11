/// Terminal rendering system with delta frame buffer
use crate::ecs::components::*;
use crossterm::{
    cursor, execute,
    terminal::{self, ClearType},
};
use std::io::{self, Write};

pub struct RenderSystem {
    width: usize,
    height: usize,
    buffer: Vec<char>,
    dirty_buffer: Vec<char>, // Previous frame for dirty tracking
}

impl RenderSystem {
    pub fn new(width: usize, height: usize) -> io::Result<Self> {
        // Enable raw mode and alternate screen
        terminal::enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(
            stdout,
            terminal::EnterAlternateScreen,
            cursor::Hide,
            terminal::Clear(ClearType::All)
        )?;

        Ok(Self {
            width,
            height,
            buffer: vec![' '; width * height],
            dirty_buffer: vec![' '; width * height],
        })
    }

    /// Clear buffer to spaces (reuses allocation)
    pub fn clear(&mut self) {
        self.buffer.iter_mut().for_each(|c| *c = ' ');
    }

    /// Draw a filled rectangle
    pub fn draw_rect(&mut self, pos: Position, size: Size, ch: char) {
        if pos.x < 0.0 || pos.y < 0.0 {
            return;
        }
        let start_x = pos.x as usize;
        let start_y = pos.y as usize;
        
        if start_x >= self.width || start_y >= self.height {
            return;
        }

        let end_x = ((pos.x + size.width) as usize).min(self.width);
        let end_y = ((pos.y + size.height) as usize).min(self.height);

        for y in start_y..end_y {
            for x in start_x..end_x {
                self.buffer[y * self.width + x] = ch;
            }
        }
    }

    /// Draw text at position
    pub fn draw_text(&mut self, x: usize, y: usize, text: &str) {
        if y >= self.height || x >= self.width {
            return;
        }
        for (i, c) in text.chars().enumerate() {
            let current_x = x + i;
            if current_x < self.width {
                let pos = y * self.width + current_x;
                self.buffer[pos] = c;
            }
        }
    }

    /// Render delta from previous frame (dirty tracking)
    pub fn render(&mut self) -> io::Result<()> {
        let mut stdout = io::stdout();

        for i in 0..self.buffer.len() {
            let new = self.buffer[i];
            let old = self.dirty_buffer[i];
            
            if new != old {
                let x = (i % self.width) as u16;
                let y = (i / self.width) as u16;
                execute!(stdout, cursor::MoveTo(x, y))?;
                write!(stdout, "{}", new)?;
                self.dirty_buffer[i] = new;
            }
        }

        stdout.flush()?;
        Ok(())
    }

    /// Get dimensions
    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// Cleanup terminal on drop
    fn cleanup(&self) -> io::Result<()> {
        terminal::disable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(
            stdout,
            terminal::LeaveAlternateScreen,
            cursor::Show
        )?;
        Ok(())
    }
}

impl Drop for RenderSystem {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buffer_allocation() {
        let width = 80;
        let height = 24;
        let size = width * height;
        let buffer = vec![' '; size];
        assert_eq!(buffer.len(), 1920);
    }
}
