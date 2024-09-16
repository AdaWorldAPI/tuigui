use crate::preludes::widget_creation::*;
use crate::type_aliases::HashMap;

const DUAL_CHAR: char = '▀';

#[derive(Debug, Clone, Eq, PartialEq)]
/// A simple widget that just shows a grid of "pixels"
/// In this context, 2 pixels take up the same area as a character
pub struct PixelGrid {
    pub filler: Color,
    pub size_info: WidgetSizeInfo,
    pixels: HashMap<Position, Color>,
    widget_data: WidgetData,
}

impl PixelGrid {
    pub fn new() -> Self {
        Self {
            filler: Color::rgb(0, 0, 0),
            size_info: WidgetSizeInfo::Dynamic {
                min: None,
                max: None,
            },
            pixels: HashMap::new(),
            widget_data: WidgetData::new(),
        }
    }

    pub fn get_pixel(&self, position: Position) -> Color {
        return match self.pixels.get(&position) {
            Some(s) => *s,
            None => self.filler,
        };
    }

    pub fn set_pixel(&mut self, position: Position, color: Color) {
        self.pixels.insert(position, color);
    }

    pub fn set_pixel_rgb(&mut self, position: Position, rgb: (u8, u8, u8)) {
        self.set_pixel(position, Color::rgb(rgb.0, rgb.1, rgb.2));
    }

    pub fn set_pixel_ansi(&mut self, position: Position, ansi: AnsiColor) {
        self.set_pixel(position, Color::ansi(ansi));
    }

    pub fn clear_pixel(&mut self, position: Position) {
        self.pixels.remove(&position);
    }
}

impl Widget for PixelGrid {
    fn draw(&mut self, canvas: &mut Canvas) {
        for row in 0..canvas.transform.size.rows {
            for col in 0..canvas.transform.size.cols {
                let position = Position::new(col as i16, row as i16);

                let top_position = Position::new(col as i16, (row as i16) << 1);
                let bottom_position = top_position + Position::new(0, 1);

                let top_pixel = self.get_pixel(top_position);
                let bottom_pixel = self.get_pixel(bottom_position);

                canvas.set(
                    position,
                    Some(Content::Styled(
                        DUAL_CHAR,
                        Style::new()
                            .fg(Some(top_pixel))
                            .bg(Some(bottom_pixel)),
                    )),
                );
            }
        }
    }

    fn widget_info(&self) -> WidgetInfo {
        WidgetInfo {
            size_info: self.size_info,
        }
    }

    fn widget_data(&mut self) -> &mut WidgetData {
        return &mut self.widget_data;
    }
}
