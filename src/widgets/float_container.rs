use crate::preludes::widget_creation::*;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Place widgets anywhere on the available canvas space with this container
pub struct FloatContainer<W: Widget> {
    pub widget: W,
    pub widget_transform: Transform,
    widget_data: WidgetData,
}

impl<W: Widget> FloatContainer<W> {
    pub fn new(widget_transform: Transform, widget: W) -> Self {
        Self {
            widget,
            widget_transform,
            widget_data: WidgetData::new(),
        }
    }
}

impl<W: Widget> Widget for FloatContainer<W> {
    fn draw(&mut self, canvas: &mut Canvas) {
        let mut inner = Canvas::new(
            self.widget_transform.pos,
            self.widget_transform.size,
        );

        inner.size = self.widget.widget_info().size_info.correct_size(inner.size);

        self.widget.draw(&mut inner);

        canvas.consume(inner);
    }

    fn widget_info(&self) -> WidgetInfo {
        return self.widget.widget_info();
    }

    fn widget_data(&mut self) -> &mut WidgetData {
        return &mut self.widget_data;
    }
}
