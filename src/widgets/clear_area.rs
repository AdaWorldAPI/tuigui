use crate::preludes::widget_creation::*;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Simply a widget that clears an area in the terminal
pub struct ClearArea {
    widget_data: WidgetData,
}

impl ClearArea {
    pub fn new() -> Self {
        Self {
            widget_data: WidgetData::new(),
        }
    }
}

impl Widget for ClearArea {
    fn draw(&mut self, canvas: &mut Canvas) {
        for row in 0..canvas.size.rows {
            for col in 0..canvas.size.cols {
                canvas.clear(Position::new(col, row));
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

    fn widget_data(&mut self) -> &mut WidgetData {
        return &mut self.widget_data;
    }
}
