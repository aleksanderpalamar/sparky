use smithay::backend::renderer::Texture;
use smithay::backend::renderer::element::{Element, Id, RenderElement};
use smithay::backend::renderer::gles::{
    GlesError, GlesFrame, GlesRenderer, GlesTexProgram, GlesTexture, Uniform,
};
use smithay::backend::renderer::utils::CommitCounter;
use smithay::utils::user_data::UserDataMap;
use smithay::utils::{Buffer, Physical, Rectangle, Scale, Size, Transform};

use crate::motion::genie::Shape;

#[derive(Debug)]
pub struct GenieElement {
    pub id: Id,
    pub commit: CommitCounter,
    pub texture: GlesTexture,
    pub program: GlesTexProgram,
    pub area: Rectangle<i32, Physical>,
    pub shape: Shape,
    pub scale: f64,
}

impl GenieElement {
    fn uniforms(&self) -> Vec<Uniform<'static>> {
        let scale = self.scale as f32;
        let [left, top, right, bottom] = self.shape.window.map(|value| value * scale);
        let [mouth_left, mouth_right, neck] = self.shape.mouth.map(|value| value * scale);
        vec![
            Uniform::new("size", (self.area.size.w as f32, self.area.size.h as f32)),
            Uniform::new("window", (left, top, right, bottom)),
            Uniform::new("mouth", (mouth_left, mouth_right, neck)),
            Uniform::new("form", self.shape.form),
            Uniform::new("slide", self.shape.slide),
        ]
    }
}

impl Element for GenieElement {
    fn id(&self) -> &Id {
        &self.id
    }

    fn current_commit(&self) -> CommitCounter {
        self.commit
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        let size: Size<i32, Buffer> = self.texture.size();
        Rectangle::from_size(size.to_f64())
    }

    fn geometry(&self, _scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.area
    }
}

impl RenderElement<GlesRenderer> for GenieElement {
    fn draw(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        src: Rectangle<f64, Buffer>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        _opaque_regions: &[Rectangle<i32, Physical>],
        _cache: Option<&UserDataMap>,
    ) -> Result<(), GlesError> {
        frame.render_texture_from_to(
            &self.texture,
            src,
            dst,
            damage,
            &[],
            Transform::Normal,
            1.0,
            Some(&self.program),
            &self.uniforms(),
        )
    }
}
