use crate::preludes::widget_creation::*;

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Label widget (literally just text)
pub struct Label {
    pub label: String,
    pub style: Style,
    widget_data: WidgetData,
}

impl Label {
    /// Create new label widget.
    /// Respecting colors means that the widget
    /// will store the text in the canvas in such a way
    /// where the widget will get funky if it overlays
    /// another widget, but hidden color characters will work
    /// as intended
    pub fn new<S: ToString>(label: S, style: Style) -> Self {
        Self {
            label: label.to_string(),
            style,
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
        for (i, c) in self.label.chars().enumerate() {
            canvas.set(Position::new(i as i16, 0), Some(Content::Styled(c, self.style.clone())));
        }
    }

    fn widget_info(&self) -> WidgetInfo {
        WidgetInfo {
            size_info: WidgetSizeInfo::Dynamic {
                min: Some(Size::new(self.label.chars().count() as u16, 1)),
                max: Some(Size::new(u16::MAX, 1)),
            }
        }
    }

    fn widget_data(&mut self) -> &mut WidgetData {
        return &mut self.widget_data;
    }
}
