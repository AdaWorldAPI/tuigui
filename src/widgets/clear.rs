use crate::{
    Widget,
    WidgetInfo,
    WidgetSizeInfo,
    Canvas,
    Position,
};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Simply a widget that clears an area in the terminal
pub struct ClearArea {}

impl ClearArea {
    pub fn new() -> Self {
        Self {}
    }
}

impl Widget for ClearArea {
    fn draw(&mut self, canvas: &mut Canvas) {
        for row in 0..canvas.size.rows {
            for col in 0..canvas.size.cols {
                canvas.unset(Position::new(col, row));
            }
        }
    }

    fn widget_info(&self) -> WidgetInfo {
        WidgetInfo {
            size_info: WidgetSizeInfo::Dynamic {
                min: None,
                max: None,
            },
        }
    }
}
