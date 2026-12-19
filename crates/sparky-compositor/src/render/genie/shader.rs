use smithay::backend::renderer::gles::{
    GlesError, GlesRenderer, GlesTexProgram, UniformName, UniformType,
};

const SOURCE: &str = include_str!("genie.frag");

#[derive(Debug, Clone)]
struct GenieShader(GlesTexProgram);

pub fn program(renderer: &mut GlesRenderer) -> Result<GlesTexProgram, GlesError> {
    if let Some(shader) = renderer.egl_context().user_data().get::<GenieShader>() {
        return Ok(shader.0.clone());
    }
    let program = renderer.compile_custom_texture_shader(
        SOURCE,
        &[
            UniformName::new("size", UniformType::_2f),
            UniformName::new("window", UniformType::_4f),
            UniformName::new("mouth", UniformType::_3f),
            UniformName::new("form", UniformType::_1f),
            UniformName::new("slide", UniformType::_1f),
        ],
    )?;
    renderer
        .egl_context()
        .user_data()
        .insert_if_missing(|| GenieShader(program.clone()));
    Ok(program)
}
