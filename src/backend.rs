use std::io;

use crate::{ Size, Position };

/// Trait for backends, implementing this trait on a datatype
/// means you can use it as a backend for the context!
/// backends are responsible for everything regarding the terminal.
/// This means you could actually implement a backend that talks to
/// a GUI written in GTK, QT, Iced, or anything else!
pub trait Backend {
    /// Flush queued changes
    fn flush(&mut self) -> Result<(), io::Error>;

    /// Get the size of the terminal in rows and columns
    fn terminal_size(&self) -> Result<Size, io::Error>;

    /// Set the cursor position in the terminal
    fn set_cursor_pos(&mut self, position: Position) -> Result<(), io::Error>;

    /// Enter/leave alternate screen
    fn alt_screen(&mut self, enable: bool) -> Result<(), io::Error>;

    /// Enable/disable raw mode
    fn raw_mode(&mut self, enable: bool) -> Result<(), io::Error>;

    /// Clear entire terminal
    fn clear_all(&mut self) -> Result<(), io::Error>;

    /// Clear the row in the terminal that the cursor is at
    fn clear_current_line(&mut self) -> Result<(), io::Error>;

    /// Show/hide the cursor
    fn show_cursor(&mut self, enable: bool) -> Result<(), io::Error>;

    /// Print to the screen
    fn print<S: AsRef<str>>(&mut self, print: S) -> Result<(), io::Error>;
}
