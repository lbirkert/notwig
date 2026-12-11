use egui::{ColorImage, Context, TextureHandle, TextureOptions};

pub const DARK_TEXTURE: &str = "notwig-brand-dark";
pub const LIGHT_TEXTURE: &str = "notwig-brand-light";

const DARK_PNG: &[u8] = include_bytes!("../../../../brand/notwig-dark.png");
const LIGHT_PNG: &[u8] = include_bytes!("../../../../brand/notwig-light.png");

pub fn icon(ctx: &Context, dark_mode: bool) -> TextureHandle {
    let id = egui::Id::new("notwig-brand-icon").with(dark_mode);
    if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(id)) {
        return texture;
    }
    let (bytes, name) = if dark_mode {
        (DARK_PNG, DARK_TEXTURE)
    } else {
        (LIGHT_PNG, LIGHT_TEXTURE)
    };
    let texture = load_texture(ctx, name, bytes);
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    texture
}

pub fn aspect_ratio(dark_mode: bool) -> f32 {
    use std::sync::OnceLock;
    static DARK: OnceLock<f32> = OnceLock::new();
    static LIGHT: OnceLock<f32> = OnceLock::new();
    let cache = if dark_mode { &DARK } else { &LIGHT };
    *cache.get_or_init(|| {
        let bytes = if dark_mode { DARK_PNG } else { LIGHT_PNG };
        let image = image::load_from_memory(bytes)
            .expect("embedded Notwig brand asset should be a valid PNG");
        image.width() as f32 / image.height().max(1) as f32
    })
}

pub fn image(dark_mode: bool) -> ColorImage {
    let bytes = if dark_mode { DARK_PNG } else { LIGHT_PNG };
    let image = image::load_from_memory(bytes)
        .expect("embedded Notwig brand asset should be a valid PNG")
        .to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    ColorImage::from_rgba_unmultiplied(size, image.as_raw())
}

fn load_texture(ctx: &Context, name: &str, bytes: &[u8]) -> TextureHandle {
    let image = image::load_from_memory(bytes)
        .expect("embedded Notwig brand asset should be a valid PNG")
        .to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color = ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    ctx.load_texture(name, color, TextureOptions::LINEAR)
}

#[doc(hidden)]
pub mod test_api {
    pub fn icon_size(ctx: &egui::Context, dark_mode: bool) -> [usize; 2] {
        super::icon(ctx, dark_mode).size()
    }
}
