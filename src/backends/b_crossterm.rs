use std::io::{ self, Write };
use crossterm::{ QueueableCommand, terminal, cursor };

use crate::Backend;
use crate::{ Size, Position };

/// CrossTerm Backend
pub struct CrosstermBackend {
    stdout: io::Stdout,
}

impl CrosstermBackend {
    pub fn new() -> Self {
        Self {
            stdout: io::stdout(),
        }
    }
}

impl Backend for CrosstermBackend {
    fn flush(&mut self) -> Result<(), io::Error> {
        self.stdout.flush()
    }

    fn terminal_size(&self) -> Result<Size, io::Error> {
        let raw = terminal::size()?;

        Ok(Size::new(raw.0, raw.1))
    }

    fn set_cursor_pos(&mut self, position: Position) -> Result<(), io::Error> {
        self.stdout.queue(cursor::MoveTo(position.col, position.row))?;

        Ok(())
    }

    fn alt_screen(&mut self, enable: bool) -> Result<(), io::Error> {
        match enable {
            true => self.stdout.queue(terminal::EnterAlternateScreen)?,
            false => self.stdout.queue(terminal::LeaveAlternateScreen)?,
        };

        Ok(())
    }

    fn raw_mode(&mut self, enable: bool) -> Result<(), io::Error> {
        match enable {
            true => terminal::enable_raw_mode()?,
            false => terminal::disable_raw_mode()?,
        };

        Ok(())
    }

    fn clear_all(&mut self) -> Result<(), io::Error> {
        self.stdout.queue(terminal::Clear(terminal::ClearType::All))?;

        Ok(())
    }

    fn clear_current_line(&mut self) -> Result<(), io::Error> {
        self.stdout.queue(terminal::Clear(terminal::ClearType::CurrentLine))?;

        Ok(())
    }

    fn show_cursor(&mut self, enable: bool) -> Result<(), io::Error> {
        match enable {
            true => self.stdout.queue(cursor::Show)?,
            false => self.stdout.queue(cursor::Hide)?,
        };

        Ok(())
    }

    fn print<S: AsRef<str>>(&mut self, content: S) -> Result<(), io::Error> {
        print!("{}", content.as_ref());

        Ok(())
    }
}
