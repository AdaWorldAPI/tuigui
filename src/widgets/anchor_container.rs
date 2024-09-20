use crate::preludes::widget_creation::*;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Column anchor
pub enum ColAnchor {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Row anchor
pub enum RowAnchor {
    Top,
    Center,
    Bottom,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Terminal anchor
pub struct Anchor {
    pub col: ColAnchor,
    pub row: RowAnchor,
}

impl Anchor {
    /// Create new anchor
    pub fn new(col: ColAnchor, row: RowAnchor) -> Self {
        Self {
            col,
            row,
        }
    }

    fn get_position(&self, canvas_size: Size, widget_size: Size) -> Position {
        let mut col = match self.col {
            ColAnchor::Left => 0,
            ColAnchor::Center => canvas_size.cols.saturating_sub(widget_size.cols) >> 1,
            ColAnchor::Right => canvas_size.cols.saturating_sub(widget_size.cols),
        };

        let mut row = match self.row {
            RowAnchor::Top => 0,
            RowAnchor::Center => canvas_size.rows.saturating_sub(widget_size.rows) >> 1,
            RowAnchor::Bottom => canvas_size.rows.saturating_sub(widget_size.rows),
        };

        if widget_size.cols > canvas_size.cols {
            col = 0;
        }

        if widget_size.rows > canvas_size.rows {
            row = 0;
        }

        Position::new(col as i16, row as i16)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// How to size the child widget of the anchor container widget
pub enum AnchorContainerWidgetSize {
    /// Consistent size that doesn't change when the terminal is resized
    Fixed(Size),
    /// Relative, changes when the terminal is resized
    Ratio(Size),
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Anchor container, anchor a widget
/// to a certain edge or center of the parent widget
pub struct AnchorContainer<W: Widget> {
    pub anchor: Anchor,
    pub widget: W,
    pub widget_size: AnchorContainerWidgetSize,
    widget_data: WidgetData,
}

impl<W: Widget> AnchorContainer<W> {
    pub fn new(
        anchor: Anchor,
        widget_size: AnchorContainerWidgetSize,
        widget: W,
    ) -> Self {
        Self {
            anchor,
            widget,
            widget_size,
            widget_data: WidgetData::new(),
        }
    }
}

impl<W: Widget> Widget for AnchorContainer<W> {
    fn draw(&mut self, canvas: &mut Canvas) {
        if canvas.is_visible() == false {
            return;
        }

        let size = match self.widget_size {
            AnchorContainerWidgetSize::Fixed(size) => size,
            AnchorContainerWidgetSize::Ratio(ratio) => canvas.transform.size / ratio,
        };

        let mut inner = Canvas::new(Transform::new(
            self.anchor.get_position(canvas.transform.size, size),
            size,
        ));

        self.widget.draw(&mut inner);

        canvas.consume(inner);
    }

    fn widget_info(&self) -> WidgetInfo {
        let child_info = self.widget.widget_info();

        WidgetInfo {
            size_info: match child_info.size_info {
                WidgetSizeInfo::Dynamic { min, .. } => {
                    WidgetSizeInfo::Dynamic {
                        min,
                        max: None,
                    }
                },
                WidgetSizeInfo::Fixed(size) => {
                    WidgetSizeInfo::Dynamic {
                        min: Some(size),
                        max: None,
                    }
                },
            },
        }
    }

    fn widget_data(&mut self) -> &mut WidgetData {
        return &mut self.widget_data;
    }
}
