mod backend;
pub use backend::*;

mod widget;
pub use widget::*;

mod type_aliases;
use type_aliases::*;

pub mod backends;
pub mod widgets;

use std::io;

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
enum Content {
    Char(char),
    String(String),
}

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Dictates how the terminal should be cleared before drawing a frame
pub enum ClearMethod {
    /// Don't clear the terminal, only overwrite existing characters (recommended)
    None,
    /// Clear the entire terminal
    All,
    /// Only clear the row (current line) the cursor is on
    Line,
}

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Context configuration, this contains config options for different
/// things regarding the context
pub struct ContextConfig {
    /// Delay between each frame draw (doesn't block logic loop).
    /// This option doesn't block, because it is simply a condition
    /// on whether or not the context should draw, there is no thread
    /// sleeping going on here
    pub frame_delay: Option<std::time::Duration>,
    /// This is blocking, and it is a delay for drawing each row
    pub draw_row_delay: Option<std::time::Duration>,
    /// This is blocking, and it is a delay for drawing each column
    pub draw_col_delay: Option<std::time::Duration>,
    /// Clear method to use before every frame draw
    pub clear_method: ClearMethod,
}

impl Default for ContextConfig {
    fn default() -> Self {
        Self {
            frame_delay: None,
            draw_row_delay: None,
            draw_col_delay: None,
            clear_method: ClearMethod::None,
        }
    }
}

#[derive(Debug, Clone)]
/// The context, this handles everything.
/// It handles drawing the frames, it stores the root
/// widget, it calls backend commands, etc...
pub struct Context<B: Backend, R: RootWidget> {
    pub config: ContextConfig,
    pub backend: B,
    pub root: R,
    last_draw: Option<std::time::Instant>,
    last_size: Option<Size>,
    content: HashMap<Position, Content>,
}

impl<B: Backend, R: RootWidget> Context<B, R> {
    /// Create a new context
    pub fn new(config: ContextConfig, backend: B, root: R) -> Self {
        Self {
            config,
            backend,
            root,
            last_draw: None,
            last_size: None,
            content: HashMap::new(),
        }
    }

    /// Set up the context (call before logic loop)
    pub fn setup(&mut self) -> Result<(), io::Error> {
        self.set_state(true)
    }

    /// Set up the context (call after logic loop)
    pub fn cleanup(&mut self) -> Result<(), io::Error> {
        self.set_state(false)
    }

    fn set_state(&mut self, enable: bool) -> Result<(), io::Error> {
        self.backend.alt_screen(enable)?;
        self.backend.raw_mode(enable)?;
        self.backend.show_cursor(!enable)?;

        Ok(())
    }

    /// Obtain the terminal's previous size
    pub fn last_size(&self) -> Option<Size> {
        return self.last_size;
    }

    /// Obtain the time that the context's previous draw happened
    pub fn last_draw(&self) -> Option<std::time::Instant> {
        return self.last_draw;
    }

    /// The duration since the last frame draw
    pub fn duration_since_last_draw(&self) -> Option<std::time::Duration> {
        match self.last_draw() {
            Some(s) => Some(std::time::Instant::now() - s),
            None => None,
        }
    }

    fn should_draw(&self) -> bool {
        let mut should_draw = true;

        if let Some(frame_delay) = self.config.frame_delay {
            match self.duration_since_last_draw() {
                Some(s) => {
                    if s < frame_delay {
                        should_draw = false;
                    }
                },
                None => (),
            };
        }

        return should_draw;
    }

    /// Draw the context (this should be called after every update)
    pub fn draw(&mut self) -> Result<(), io::Error> {
        if self.should_draw() == false {
            return Ok(());
        }

        let size = self.backend.terminal_size()?;

        if let Some(last_size) = self.last_size {
            if size != last_size {
                self.content.clear();
                self.backend.clear_all()?;
                self.backend.flush()?;
            }
        }

        let mut canvas = Canvas::new(Position::new(0, 0), size);

        self.root.draw(&mut canvas);

        for i in canvas.waiting {
            self.set(i.0, i.1);
        }

        if self.config.clear_method == ClearMethod::All {
            self.backend.clear_all()?;
        }

        for row in 0..size.rows {
            if self.config.clear_method == ClearMethod::Line {
                self.backend.set_cursor_pos(Position::new(0, row))?;
                self.backend.clear_current_line()?;
            }

            for col in 0..size.cols {
                let position = Position::new(col, row);

                self.backend.set_cursor_pos(position)?;

                let content_val = self.content.get(&position);
                if let Some(s) = content_val {
                    match s {
                        Content::Char(character) => print!("{}", character),
                        Content::String(string) => print!("{}", string),
                    };
                }

                if let Some(s) = self.config.draw_col_delay {
                    self.backend.flush()?;
                    std::thread::sleep(s);
                }
            }

            if let Some(s) = self.config.draw_row_delay {
                self.backend.flush()?;
                std::thread::sleep(s);
            }
        }

        self.backend.flush()?;

        self.last_draw = Some(std::time::Instant::now());
        self.last_size = Some(size);

        Ok(())
    }

    fn set(&mut self, position: Position, content: Content) {
        self.content.insert(position, content);
    }
}

/// A canvas is how a widget displays contents
/// you can create a mutable canvas with a certain size and position
/// relative to the parent, and then tell a widget to draw to that canvas
/// via a mutable reference
pub struct Canvas {
    pub position: Position,
    pub size: Size,
    waiting: Vec<(Position, Content)>,
}

impl Canvas {
    /// Create a new canvas
    pub fn new(position: Position, size: Size) -> Self {
        return Self {
            position,
            size,
            waiting: Vec::new(),
        };
    }

    /// Returns 'true' if the canvas is actually visible,
    /// the canvas is not visible when either the rows or columns
    /// in the canvas size are 0
    pub fn is_visible(&self) -> bool {
        if self.size.cols == 0 || self.size.rows == 0 {
            return false;
        }

        return true;
    }

    fn set(&mut self, position: Position, content: Content) {
        if position.row < self.size.rows && position.col < self.size.cols {
            let data = (self.position + position, content);

            self.waiting.push(data);
        }
    }

    /// Draw a character at a position on the canvas
    pub fn set_char(&mut self, position: Position, character: char) {
        self.set(position, Content::Char(character));
    }

    /// Draw a string at a position on the canvas
    /// this is useful for colored text where there
    /// is only one visible character, but due to how terminals work,
    /// there are hidden characters before that one visible character
    pub fn set_string<S: ToString>(&mut self, position: Position, string: S) {
        self.set(position, Content::String(string.to_string()));
    }

    /// Delete a character at a position on the canvas
    pub fn unset(&mut self, position: Position) {
        self.set_char(position, ' ');
    }

    /// Consume an inner canvas, this is used for widgets that draw child
    /// widgets
    ///
    /// # Examples:
    /// ```rust
    /// use tuigui::{
    ///     Widget,
    ///     WidgetInfo,
    ///     WidgetSizeInfo,
    ///     Canvas,
    ///     Size,
    ///     Position,
    /// };
    ///
    /// // All this widget does is draw a line of '@'s over its child
    /// struct MyContainerWidget<W: Widget> {
    ///     child: W,
    /// }
    ///
    /// impl<W: Widget> Widget for MyContainerWidget<W> {
    ///     fn draw(&mut self, canvas: &mut Canvas) {
    ///         let mut inner = Canvas::new(
    ///             canvas.position + Position::new(0, 1), // Down 1 row.
    ///             canvas.size - Size::new(0, 1), // Smaller by 1 row.
    ///         );
    ///
    ///         self.child.draw(&mut inner);
    ///
    ///         // Absorb everything done in the child widget's canvas.
    ///         // Not doing this means that the child widget's drawings
    ///         // are just discarded. (How DARE you waste a child's work!)
    ///         canvas.consume(inner);
    ///     }
    ///
    ///     fn widget_info(&self) -> WidgetInfo {
    ///         return self.child.widget_info(); // I'm being lazy.
    ///     }
    /// }
    /// ```
    pub fn consume(&mut self, inner_canvas: Self) {
        for i in inner_canvas.waiting {
            self.set(i.0, i.1);
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Size of an area in the terminal
pub struct Size {
    pub cols: u16,
    pub rows: u16,
}

impl Size {
    pub fn new(cols: u16, rows: u16) -> Self {
        Self {
            cols,
            rows,
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Position in the terminal where (col: 0, row: 0) is the top left
pub struct Position {
    pub col: u16,
    pub row: u16,
}

impl Position {
    pub fn new(col: u16, row: u16) -> Self {
        Self {
            col,
            row,
        }
    }
}

macro_rules! op_impl_core {
    ($op: ident, $func: ident, $subfunc: ident) => {
        impl std::ops::$op for Size {
            type Output = Self;

            fn $func(self, rhs: Self) -> Self::Output {
                Self {
                    cols: self.cols.$subfunc(rhs.cols),
                    rows: self.rows.$subfunc(rhs.rows),
                }
            }
        }

        impl std::ops::$op for Position {
            type Output = Self;

            fn $func(self, rhs: Self) -> Self::Output {
                Self {
                    col: self.col.$subfunc(rhs.col),
                    row: self.row.$subfunc(rhs.row),
                }
            }
        }
    };
}

macro_rules! op_impl {
    ($op: ident, $func: ident) => {
        op_impl_core!($op, $func, $func);
    };
    ($op: ident, $func: ident, $subfunc: ident) => {
        op_impl_core!($op, $func, $subfunc);
    };
}

op_impl!(Add, add, saturating_add);
op_impl!(Sub, sub, saturating_sub);
op_impl!(Mul, mul, saturating_mul);
op_impl!(Div, div, saturating_div);
op_impl!(Rem, rem);
op_impl!(Shl, shl);
op_impl!(Shr, shr);
