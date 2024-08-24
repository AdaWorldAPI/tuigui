use crate::{
    RootWidget,
    Widget,
    WidgetInfo,
    WidgetSizeInfo,
    Canvas,
};

/// Create layers of widgets so widgets can overlay each other
/// the last item in the vector will be the front-most item
pub struct Layers {
    pub roots: Vec<Box<dyn RootWidget>>,
}

impl Layers {
    pub fn new(roots: Vec<Box<dyn RootWidget>>) -> Self {
        Self {
            roots,
        }
    }
}

impl Widget for Layers {
    fn draw(&mut self, canvas: &mut Canvas) {
        if canvas.is_visible() == false {
            return;
        }

        for widget in self.roots.iter_mut() {
            let mut inner = Canvas::new(
                canvas.position,
                canvas.size,
            );

            widget.draw(&mut inner);

            canvas.consume(inner);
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
