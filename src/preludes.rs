pub mod widget_creation {
    pub use crate::{
        Widget,
        WidgetInfo,
        WidgetSizeInfo,
        RootWidget,
        Canvas,
        Transform,
        Size,
        Position,
        WidgetData,
        Content,
        Style,
        Color,
        AnsiColor,
    };
}

pub mod animation_creation {
    pub use crate::{
        Animation,
        Transform,
        Size,
        Position,
    };
}

pub mod shader_creation {
    pub use crate::{
        Shader,
        ShaderConfig,
        Canvas,
        Position,
        Content,
        Style,
        Color,
        AnsiColor,
    };
}
