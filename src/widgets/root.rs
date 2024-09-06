use crate::preludes::widget_creation::*;
use crate::preludes::widget_creation::RootWidget as RootWidgetTrait;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Root widget, this widget implements the
/// required behavior of a root widget
pub struct RootWidget<W: Widget> {
    pub widget: W,
    widget_data: WidgetData,
}

impl<W: Widget> RootWidget<W> {
    /// Create a new root widget
    /// Static widget means that the child doesn't
    /// disappear or animate its transform in any way
    pub fn new(widget: W) -> Self {
        Self {
            widget,
            widget_data: WidgetData::new(),
        }
    }
}

impl<W: Widget> Widget for RootWidget<W> {
    fn draw(&mut self, canvas: &mut Canvas) {
        let child_info = self.widget.widget_info();

        let mut inner = Canvas::new(canvas.transform);
        inner.transform.size = child_info.size_info.correct_size(inner.transform.size);

        if inner.transform == canvas.transform {
            self.widget.draw(canvas);
        } else {
            self.widget.draw(&mut inner);

            canvas.consume(inner);
        }
    }

    fn widget_info(&self) -> WidgetInfo {
        let child_info = self.widget.widget_info();

        WidgetInfo {
            size_info: child_info.size_info,
        }
    }

    fn widget_data(&mut self) -> &mut WidgetData {
        return &mut self.widget_data;
    }
}

impl<W: Widget> RootWidgetTrait for RootWidget<W> {}
