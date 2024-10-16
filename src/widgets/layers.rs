use crate::preludes::widget_creation::*;

/// Create layers of widgets so widgets can overlay each other
/// the last item in the vector will be the front-most item
pub struct Layers<W: Widget> {
    pub roots: Vec<W>,
    widget_data: WidgetData,
}

impl<W: Widget> Layers<W> {
    pub fn new(roots: Vec<W>) -> Self {
        Self {
            roots,
            widget_data: WidgetData::new(),
        }
    }
}

impl<W: Widget> Widget for Layers<W> {
    fn draw(&mut self, canvas: &mut Canvas, state_frame: &EventStateFrame) {
        if canvas.is_visible() == false {
            return;
        }

        for widget in self.roots.iter_mut() {
            widget.draw(canvas, state_frame);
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
