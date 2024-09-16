use crate::Style;

pub trait ContentProcessor {
    fn stringify(&mut self, character: char, style: &Style) -> String;
}
