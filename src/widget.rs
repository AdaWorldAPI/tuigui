use crate::{
    Canvas,
    Size,
};

/// This trait does nothing but allow a widget to be used
/// as a root widget. Root widgets are responsible for
/// resizing their child's canvas and whatnot, since the context
/// and other widgets that use root widgets don't resize the canvas
/// according to the widget's size information
pub trait RootWidget: Widget {}

/// All widgets implement this trait.
/// You can also create your own widgets by
/// implementing this trait yourself!
pub trait Widget {
    /// Logic for drawing to a canvas
    fn draw(&mut self, canvas: &mut Canvas);

    /// Information about the widget, such as the size information like,
    /// does your widget require a fixed size? Or is it dynamic with a
    /// minumum and maximum size?
    fn widget_info(&self) -> WidgetInfo;
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Widget information
pub struct WidgetInfo {
    /// Size information dictating whether or not
    /// the widget is fixed size or dynamic
    pub size_info: WidgetSizeInfo,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Widget size information
pub enum WidgetSizeInfo {
    Dynamic {
        min: Option<Size>,
        max: Option<Size>,
    },
    Fixed(Size),
}

impl WidgetSizeInfo {
    /// Correct a size, this is used for things like correcting
    /// a canvas in the parent widget. If the child's canvas is too
    /// small or too big, this function will correct the size according
    /// to the method owner's widget size information
    pub fn correct_size(&self, size: Size) -> Size {
        let mut new_size = size;

        match self {
            Self::Dynamic { min, max } => {
                let min = min.unwrap_or(Size::new(0, 0));

                let mut check_max = true;

                if new_size.cols < min.cols {
                    new_size.cols = min.cols;
                    check_max = false;
                }

                if new_size.rows < min.rows {
                    new_size.rows = min.rows;
                    check_max = false;
                }

                if check_max {
                    if let Some(max) = max {
                        if new_size.cols > max.cols {
                            new_size.cols = max.cols;
                        }

                        if new_size.rows > max.rows {
                            new_size.rows = max.rows;
                        }
                    }
                }
            },
            Self::Fixed(fixed_size) => new_size = *fixed_size,
        };

        return new_size;
    }
}
