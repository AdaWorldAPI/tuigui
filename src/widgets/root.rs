use crate::{
    Widget,
    RootWidget as RootWidgetTrait,
    WidgetInfo,
    Canvas,
};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Root widget, this widget implements the
/// required behavior of a root widget
pub struct RootWidget<W: Widget> {
    pub widget: W,
}

impl<W: Widget> RootWidget<W> {
    pub fn new(widget: W) -> Self {
        Self {
            widget,
        }
    }
}

impl<W: Widget> Widget for RootWidget<W> {
    fn draw(&mut self, canvas: &mut Canvas) {
        let child_info = self.widget.widget_info();

        let mut inner = Canvas::new(canvas.position, canvas.size);
        inner.size = child_info.size_info.correct_size(inner.size);

        self.widget.draw(&mut inner);

        canvas.consume(inner);
    }

    fn widget_info(&self) -> WidgetInfo {
        let child_info = self.widget.widget_info();

        WidgetInfo {
            size_info: child_info.size_info,
        }
    }
}

impl<W: Widget> RootWidgetTrait for RootWidget<W> {}
