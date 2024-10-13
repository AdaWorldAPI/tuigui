use owo_colors::OwoColorize;

use crate::preludes::content_processor_creation::*;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct OwoColorsContentProcessor {}

impl OwoColorsContentProcessor {
    pub fn new() -> Self {
        Self {}
    }
}

impl ContentProcessor<String> for OwoColorsContentProcessor {
    fn process(&mut self, character: char, style: &Style) -> String {
        let mut result = format!("{}", character);

        if let StyleGround::Color(color) = style.fg {
            owo_colorize(&mut result, color, true);
        }

        if let StyleGround::Color(color) = style.bg {
            owo_colorize(&mut result, color, false);
        }

        for i in style.effects.iter() {
            result = match i {
                Effect::Bold => result.bold().to_string(),
                Effect::Dimmed => result.dimmed().to_string(),
                Effect::Italic => result.italic().to_string(),
                Effect::Underline => result.underline().to_string(),
                Effect::Blink => result.blink().to_string(),
                Effect::BlinkFast => result.blink_fast().to_string(),
                Effect::Reversed => result.reversed().to_string(),
                Effect::Hidden => result.hidden().to_string(),
                Effect::Strikethrough => result.strikethrough().to_string(),
            };
        }

        return result;
    }
}

fn owo_colorize(string: &mut String, color: Color, fg: bool) {
    macro_rules! colorize {
        ($color: expr) => {
            if fg {
                *string = string.color($color).to_string();
            } else {
                *string = string.on_color($color).to_string();
            }
        };
    }

    match color {
        Color::Custom { r, g, b } => {
            if fg {
                *string = string.truecolor(r, g, b).to_string();
            } else {
                *string = string.on_truecolor(r, g, b).to_string();
            }
        },
        Color::Ansi(color) => {
            match color {
                AnsiColor::Black => colorize!(owo_colors::AnsiColors::Black),
                AnsiColor::BrightBlack => colorize!(owo_colors::AnsiColors::BrightBlack),
                AnsiColor::Red => colorize!(owo_colors::AnsiColors::Red),
                AnsiColor::BrightRed => colorize!(owo_colors::AnsiColors::BrightRed),
                AnsiColor::Green => colorize!(owo_colors::AnsiColors::Green),
                AnsiColor::BrightGreen => colorize!(owo_colors::AnsiColors::BrightGreen),
                AnsiColor::Yellow => colorize!(owo_colors::AnsiColors::Yellow),
                AnsiColor::BrightYellow => colorize!(owo_colors::AnsiColors::BrightYellow),
                AnsiColor::Blue => colorize!(owo_colors::AnsiColors::Blue),
                AnsiColor::BrightBlue => colorize!(owo_colors::AnsiColors::BrightBlue),
                AnsiColor::Magenta => colorize!(owo_colors::AnsiColors::Magenta),
                AnsiColor::BrightMagenta => colorize!(owo_colors::AnsiColors::BrightMagenta),
                AnsiColor::Cyan => colorize!(owo_colors::AnsiColors::Cyan),
                AnsiColor::BrightCyan => colorize!(owo_colors::AnsiColors::BrightCyan),
                AnsiColor::White => colorize!(owo_colors::AnsiColors::White),
                AnsiColor::BrightWhite => colorize!(owo_colors::AnsiColors::BrightWhite),
            };
        },
    };
}
