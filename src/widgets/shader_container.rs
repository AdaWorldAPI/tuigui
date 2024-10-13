use crate::preludes::widget_creation::*;
use crate::{ Shader, Content };

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Shaders<S: Shader> {
    Single(S),
    Many(Vec<S>),
}

impl<S: Shader> Shaders<S> {
    fn apply(&mut self, canvas: &mut Canvas) {
        let old_len = canvas.waiting.len();

        for i in 0..canvas.waiting.len() {
            let (position, content) = canvas.waiting[i].clone();

            match self {
                Self::Single(ref mut single) => {
                    apply(single, canvas, position, &content);
                },
                Self::Many(many) => {
                    for shader in many {
                        shader.apply(canvas, position, &content);
                    }
                },
            };
        }

        canvas.set_start_index(old_len);
    }
}

fn apply<S: Shader>(shader: &mut S, canvas: &mut Canvas, position: Position, content: &Option<Content>) {
    let shader_config = shader.config();

    let pos: Position;

    if shader_config.real_position {
        pos = position;
    } else {
        pos = position - canvas.transform.position;
    }

    let result = shader.apply(canvas, pos, content);

    canvas.waiting.push((position, result));
}

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
/// Apply shaders to a widget
pub struct ShaderContainer<W: Widget, S: Shader> {
    pub widget: W,
    pub shaders: Shaders<S>,
    widget_data: WidgetData,
}

impl<W: Widget, S: Shader> ShaderContainer<W, S> {
    pub fn new(shaders: Shaders<S>, widget: W) -> Self {
        Self {
            widget,
            shaders,
            widget_data: WidgetData::new(),
        }
    }
}

impl<W: Widget, S: Shader> Widget for ShaderContainer<W, S> {
    fn draw(&mut self, canvas: &mut Canvas) {
        self.widget.draw(canvas);
        self.shaders.apply(canvas);
    }

    fn widget_info(&self) -> WidgetInfo {
        return self.widget.widget_info();
    }

    fn widget_data(&mut self) -> &mut WidgetData {
        return &mut self.widget_data;
    }
}
