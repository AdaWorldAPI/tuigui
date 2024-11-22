use crate::preludes::widget_creation::*;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Orientation
pub enum Orientation {
    /// Side to side
    Horizontal,
    /// Up and down
    Vertical,
}

/// Stack a bunch of widgets horizontally or vertically
pub struct BoxContainer<W: Widget> {
    pub orientation: Orientation,
    pub widgets: Vec<W>,
    widget_data: WidgetData,
}

impl<W: Widget> BoxContainer<W> {
    pub fn new(orientation: Orientation, widgets: Vec<W>) -> Self {
        Self {
            orientation,
            widgets,
            widget_data: WidgetData::new(),
        }
    }
}

impl<W: Widget> Widget for BoxContainer<W> {
    fn draw(&mut self, canvas: &mut Canvas, state_frame: Option<&EventStateFrame>) {
        if canvas.is_visible() == false {
            return;
        }

        let count = self.widgets.len();

        let (scalar, _remainder) = match self.orientation {
            Orientation::Horizontal => (canvas.transform.size.cols / count as u16, canvas.transform.size.cols.rem_euclid(count as u16)),
            Orientation::Vertical => (canvas.transform.size.rows / count as u16, canvas.transform.size.rows.rem_euclid(count as u16)),
        };

        let mut next_position: i16 = 0;

        let mut total_size: u16 = 0;

        for (i, widget) in self.widgets.iter_mut().enumerate() {
            let widget_info = widget.widget_info();

            let position = match self.orientation {
                Orientation::Horizontal => Position::new(next_position, 0),
                Orientation::Vertical => Position::new(0, next_position),
            };

            let mut size = match self.orientation {
                Orientation::Horizontal => Size::new(scalar, canvas.transform.size.rows),
                Orientation::Vertical => Size::new(canvas.transform.size.cols, scalar),
            };

            size = widget_info.size_info.correct_size(size);

            next_position += match self.orientation {
                Orientation::Horizontal => size.cols as i16,
                Orientation::Vertical => size.rows as i16,
            };

            let mut inner_canvas = canvas.new_child(Transform::new(
                position,
                size,
            ));

            total_size += match self.orientation {
                Orientation::Horizontal => size.cols,
                Orientation::Vertical => size.rows,
            };

            if i == count - 1 {
                match self.orientation {
                    Orientation::Horizontal => inner_canvas.transform.size.cols += canvas.transform.size.cols.saturating_sub(total_size),
                    Orientation::Vertical => inner_canvas.transform.size.rows += canvas.transform.size.rows.saturating_sub(total_size),
                };

                inner_canvas.transform.size = widget_info.size_info.correct_size(inner_canvas.transform.size);
            }

            widget.draw(&mut inner_canvas, state_frame);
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
