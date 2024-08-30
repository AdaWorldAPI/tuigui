macro_rules! include {
    ($module: ident) => {
        mod $module;
        pub use $module::*;
    };
}

include!(backend);
include!(widget);
include!(animation);
include!(shader);

mod type_aliases;
use type_aliases::*;

pub mod preludes;
pub mod backends;
pub mod widgets;
pub mod animations;

use std::io;

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Simple enum that dictates what is at a specific location
pub enum Content {
    Char(char),
    String(String),
    Null,
}

impl Content {
    fn print(&self, filler: &Content) -> String {
        match self {
            Self::Char(character) => format!("{}", character),
            Self::String(string) => format!("{}", string),
            Self::Null => filler.print(&Content::Char('?')),
        }
    }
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
    /// Clear the content buffer before every frame draw
    pub clear_buffer: bool,
    /// Specify a custom size for the context to use as the screen size
    pub custom_size: Option<Size>,
    /// If true, don't print at absolute values like (0, 0).
    /// Instead, print relative to where the cursor started
    pub relative_printing: bool,
}

impl Default for ContextConfig {
    fn default() -> Self {
        Self {
            frame_delay: None,
            draw_row_delay: None,
            draw_col_delay: None,
            clear_buffer: true,
            custom_size: None,
            relative_printing: false,
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// These are things that should be set and then never touched again.
/// These things relate to setting up and restoring the terminal environment.
pub struct ContextSetupConfig {
    /// Enable raw mode
    pub raw_mode: bool,
    /// Use alternate screen
    pub alt_screen: bool,
    /// Hide the cursor
    pub hide_cursor: bool,
}

impl Default for ContextSetupConfig {
    fn default() -> Self {
        Self {
            raw_mode: true,
            alt_screen: true,
            hide_cursor: true,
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
    setup_config: ContextSetupConfig,
    last_draw: Option<std::time::Instant>,
    last_size: Option<Size>,
    content: HashMap<Position, Content>,
    filler: Content,
}

impl<B: Backend, R: RootWidget> Context<B, R> {
    /// Create a new context
    pub fn new(config: ContextConfig, setup_config: ContextSetupConfig, backend: B, root: R) -> Self {
        Self {
            config,
            backend,
            root,
            setup_config,
            last_draw: None,
            last_size: None,
            content: HashMap::new(),
            filler: Content::Char(' '),
        }
    }

    /// Set up the context (call before logic loop)
    pub fn setup(&mut self) -> Result<(), io::Error> {
        self.set_state(true)?;

        Ok(())
    }

    /// Set up the context (call after logic loop)
    pub fn cleanup(&mut self) -> Result<(), io::Error> {
        self.set_state(false)?;

        if self.setup_config.alt_screen == false {
            self.backend.clear(ClearType::FromCursorDown)?;
        }

        Ok(())
    }

    fn set_state(&mut self, enable: bool) -> Result<(), io::Error> {
        if self.setup_config.alt_screen {
            self.backend.alt_screen(enable)?;
        }

        if self.setup_config.raw_mode {
            self.backend.raw_mode(enable)?;
        }

        if self.setup_config.hide_cursor {
            self.backend.show_cursor(!enable)?;
        }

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

    /// Set the filler content to a character
    pub fn set_filler_char(&mut self, character: char) {
        self.filler = Content::Char(character);
    }

    /// Set the filler content to a string
    pub fn set_filler_string<S: ToString>(&mut self, string: S) {
        self.filler = Content::String(string.to_string());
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

        if self.config.clear_buffer {
            self.content.clear();
        }

        let offset = match self.config.relative_printing {
            true => self.backend.cursor_position()?,
            false => Position::new(0, 0),
        };

        let size = match self.config.custom_size {
            Some(s) => s,
            None => self.backend.terminal_size()?,
        } - Size::new(offset.col, offset.row);

        let mut canvas = Canvas::new(Position::new(0, 0), size);

        self.root.draw(&mut canvas);

        for (i, data) in canvas.waiting.into_iter().enumerate() {
            if i < canvas.start_index {
                continue;
            }

            self.set(data.0, data.1);
        }

        for row in 0..size.rows {
            for col in 0..size.cols {
                let position = Position::new(col, row);

                self.backend.set_cursor_pos(position + offset)?;

                self.backend.print(self.content.get(&position).unwrap_or(&Content::Null).print(&self.filler))?;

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

        self.backend.set_cursor_pos(offset)?;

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
    /// Position without modifications
    position_raw: Position,
    /// Position with modifications
    pub position: Position,
    /// Size without modifications
    size_raw: Size,
    /// Size with modifications
    pub size: Size,
    /// Action queue
    pub waiting: Vec<(Position, Content)>,
    /// Index to start reading actions from when drawing a frame
    pub start_index: usize,
}

impl Canvas {
    /// Create a new canvas
    pub fn new(position: Position, size: Size) -> Self {
        return Self {
            position_raw: position,
            position,
            size_raw: size,
            size,
            waiting: Vec::new(),
            start_index: 0,
        };
    }

    /// Animate canvas
    pub fn animate<A: Animation>(
        &mut self,
        animation: &mut A,
        animation_data: &AnimationData,
    ) {
        self.animate_with_offset(animation, animation_data, 0.0);
    }

    /// Animate canvas (with extra offset option)
    pub fn animate_with_offset<A: Animation>(
        &mut self,
        animation: &mut A,
        animation_data: &AnimationData,
        offset: f64,
    ) {
        self.set_transform(animate(animation, animation_data, self.original_transform(), offset));
    }

    /// Original position (canvas position without modifications)
    pub fn original_position(&self) -> Position {
        return self.position_raw;
    }

    /// Original size (canvas size without modifications)
    pub fn original_size(&self) -> Size {
        return self.size_raw;
    }

    /// Original transform (canvas transform without modifications)
    pub fn original_transform(&self) -> Transform {
        Transform::new(
            self.position_raw,
            self.size_raw,
        )
    }

    /// Set canvas transform
    pub fn set_transform(&mut self, transform: Transform) {
        self.position = transform.pos;
        self.size = transform.size;
    }

    /// Get canvas transform
    pub fn transform(&self) -> Transform {
        Transform::new(
            self.position,
            self.size,
        )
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

    /// Set content at a certain position
    pub fn set(&mut self, position: Position, content: Content) {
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
        self.set(position, Content::Null);
    }

    /// Clear a character at a position on the canvas
    pub fn clear(&mut self, position: Position) {
        self.set_char(position, ' ');
    }

    /// Consume an inner canvas, this is used for widgets that draw child
    /// widgets
    ///
    /// # Examples:
    /// ```rust
    /// use tuigui::preludes::widget_creation::*;
    ///
    /// // All this widget does is draw a line of '@'s over its child
    /// struct MyContainerWidget<W: Widget> {
    ///     pub child: W,
    ///     widget_data: WidgetData,
    /// }
    ///
    /// impl<W: Widget> MyContainerWidget<W> {
    ///     pub fn new(child: W) -> Self {
    ///         Self {
    ///             child,
    ///             widget_data: WidgetData::new(),
    ///         }
    ///     }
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
    ///
    ///     fn widget_data(&mut self) -> &mut WidgetData {
    ///         return &mut self.widget_data;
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
/// Terminal transform for an area
pub struct Transform {
    pub pos: Position,
    pub size: Size,
}

impl Transform {
    pub fn new(pos: Position, size: Size) -> Self {
        Self {
            pos,
            size,
        }
    }

    pub fn apply_lerp(&self, b: Self, t: f64, f: fn(f64, f64, f64) -> f64) -> Self {
        return Self::new(
            Position {
                col: f(self.pos.col as f64, b.pos.col as f64, t) as u16,
                row: f(self.pos.row as f64, b.pos.row as f64, t) as u16,
            },
            Size {
                cols: f(self.size.cols as f64, b.size.cols as f64, t) as u16,
                rows: f(self.size.rows as f64, b.size.rows as f64, t) as u16,
            },
        );
    }

    pub fn apply_quadratic_bezier(&self, control: Self, b: Self, t: f64, f: fn(f64, f64, f64, f64) -> f64) -> Self {
        return Self::new(
            Position {
                col: f(self.pos.col as f64, control.pos.col as f64, b.pos.col as f64, t) as u16,
                row: f(self.pos.row as f64, control.pos.row as f64, b.pos.row as f64, t) as u16,
            },
            Size {
                cols: f(self.size.cols as f64, control.size.cols as f64, b.size.cols as f64, t) as u16,
                rows: f(self.size.rows as f64, control.size.rows as f64, b.size.rows as f64, t) as u16,
            },
        );
    }

    pub fn apply_cubic_bezier(&self, a_control: Self, b: Self, b_control: Self, t: f64, f: fn(f64, f64, f64, f64, f64) -> f64) -> Self {
        return Self::new(
            Position {
                col: f(self.pos.col as f64, a_control.pos.col as f64, b.pos.col as f64, b_control.pos.col as f64, t) as u16,
                row: f(self.pos.row as f64, a_control.pos.row as f64, b.pos.row as f64, b_control.pos.row as f64, t) as u16,
            },
            Size {
                cols: f(self.size.cols as f64, a_control.size.cols as f64, b.size.cols as f64, b_control.size.cols as f64, t) as u16,
                rows: f(self.size.rows as f64, a_control.size.rows as f64, b.size.rows as f64, b_control.size.rows as f64, t) as u16,
            },
        );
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

        impl std::ops::$op for Transform {
            type Output = Self;

            fn $func(self, rhs: Self) -> Self::Output {
                Self {
                    pos: self.pos.$func(rhs.pos),
                    size: self.size.$func(rhs.size),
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
