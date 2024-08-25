use crate::preludes::widget_creation::*;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Orientation
pub enum Orientation {
    Horizontal,
    Vertical,
}

/// Stack a bunch of widgets horizontally or vertically
pub struct BoxContainer {
    pub orientation: Orientation,
    pub widgets: Vec<Box<dyn Widget>>,
    widget_data: WidgetData,
}

impl BoxContainer {
    pub fn new(orientation: Orientation, widgets: Vec<Box<dyn Widget>>) -> Self {
        Self {
            orientation,
            widgets,
            widget_data: WidgetData::new(),
        }
    }
}

impl Widget for BoxContainer {
    fn draw(&mut self, canvas: &mut crate::Canvas) {
        if canvas.is_visible() == false {
            return;
        }

        let count = self.widgets.len();

        let (scalar, remainder) = match self.orientation {
            Orientation::Horizontal => (canvas.size.cols / count as u16, canvas.size.cols.rem_euclid(count as u16)),
            Orientation::Vertical => (canvas.size.rows / count as u16, canvas.size.rows.rem_euclid(count as u16)),
        };

        let mut next_position: u16 = 0;

        for (i, widget) in self.widgets.iter_mut().enumerate() {
            let widget_info = widget.widget_info();

            let position = match self.orientation {
                Orientation::Horizontal => Position::new(next_position, 0),
                Orientation::Vertical => Position::new(0, next_position),
            };

            let mut size = match self.orientation {
                Orientation::Horizontal => Size::new(scalar, canvas.size.rows),
                Orientation::Vertical => Size::new(canvas.size.cols, scalar),
            };

            size = widget_info.size_info.correct_size(size);

            next_position += match self.orientation {
                Orientation::Horizontal => size.cols,
                Orientation::Vertical => size.rows,
            };

            let mut inner_canvas = Canvas::new(
                position,
                size,
            );

            if i == count - 1 {
                match self.orientation {
                    Orientation::Horizontal => inner_canvas.size.cols += remainder,
                    Orientation::Vertical => inner_canvas.size.rows += remainder,
                };
            }

            widget.draw(&mut inner_canvas);

            canvas.consume(inner_canvas);
        }
    }

    fn widget_info(&self) -> WidgetInfo {
        let mut size_min: Option<Size> = None;

        for widget in self.widgets.iter() {
            let sm = size_min.unwrap_or(Size::new(0, 0));
            match widget.widget_info().size_info {
                WidgetSizeInfo::Fixed(fixed_size) => {
                    size_min = Some(sm + fixed_size);
                },
                WidgetSizeInfo::Dynamic { min, max: _ } => {
                    size_min = Some(sm + min.unwrap_or(Size::new(0, 0)));
                },
            };
        }

        return WidgetInfo {
            size_info: WidgetSizeInfo::Dynamic {
                min: size_min,
                max: None,
            },
        };
    }

    fn widget_data(&mut self) -> &mut WidgetData {
        return &mut self.widget_data;
    }
}
