use crate::preludes::shader_creation::*;

/// Shader configuration
pub struct ShaderConfig {
    /// Whether or not the shader should be given a position relative to the canvas,
    /// or the position relative to the world (world position is true position)
    pub real_position: bool,
}

impl Default for ShaderConfig {
    fn default() -> Self {
        Self {
            real_position: true,
        }
    }
}

/// Shaders are a way to take in what a widget has drawn and to change it in one way or another
pub trait Shader {
    /// Apply to canvas
    fn apply(&mut self, canvas: &Canvas, position: Position, content: &Option<Content>) -> Option<Content>;

    /// Configuration
    fn config(&self) -> ShaderConfig;
}
