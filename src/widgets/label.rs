use crate::preludes::widget_creation::*;

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Label widget (literally just text)
pub struct Label {
    pub label: String,
    pub respect_colors: bool,
    widget_data: WidgetData,
}

impl Label {
    /// Create new label widget.
    /// Respecting colors means that the widget
    /// will store the text in the canvas in such a way
    /// where the widget will get funky if it overlays
    /// another widget, but hidden color characters will work
    /// as intended
    pub fn new<S: ToString>(label: S, respect_colors: bool) -> Self {
        Self {
            label: label.to_string(),
            respect_colors,
            widget_data: WidgetData::new(),
        }
    }

    /// Set label text
    pub fn set_label<S: ToString>(&mut self, label: S) {
        self.label = label.to_string();
    }
}

impl Widget for Label {
    fn draw(&mut self, canvas: &mut Canvas) {
        if self.respect_colors {
            canvas.set_string(Position::new(0, 0), &self.label);
        } else {
            for (i, c) in self.label.chars().enumerate() {
                canvas.set_char(Position::new(i as u16, 0), c);
            }
        }
    }

    fn widget_info(&self) -> WidgetInfo {
        WidgetInfo {
            size_info: WidgetSizeInfo::Dynamic {
                min: Some(Size::new(2, 1)),
                max: Some(Size::new(u16::MAX, 1)),
            }
        }
    }

    fn widget_data(&mut self) -> &mut WidgetData {
        return &mut self.widget_data;
    }
}
