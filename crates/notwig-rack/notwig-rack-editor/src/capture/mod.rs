//! Platform screenshot capture for native plugin editor windows.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

use notwig_rack_core::Result;
use winit::window::Window;

pub(crate) fn capture_png(window: &Window) -> Result<Vec<u8>> {
    #[cfg(target_os = "linux")]
    {
        linux::capture_png(window)
    }
    #[cfg(target_os = "windows")]
    {
        windows::capture_png(window)
    }
}

fn encode_rgb_png(width: u32, height: u32, rgb: Vec<u8>) -> Result<Vec<u8>> {
    let image = image::RgbImage::from_raw(width, height, rgb).ok_or_else(|| {
        notwig_rack_core::Error::Other("capture produced an invalid RGB buffer".into())
    })?;
    let mut bytes = Vec::new();
    image
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .map_err(|error| notwig_rack_core::Error::Other(format!("encode PNG: {error}")))?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    #[test]
    fn encodes_rgb_png() {
        let png = super::encode_rgb_png(2, 1, vec![255, 0, 0, 0, 255, 0]).expect("encode");
        let image = image::load_from_memory(&png).expect("decode").to_rgb8();
        assert_eq!(image.dimensions(), (2, 1));
        assert_eq!(image.as_raw(), &[255, 0, 0, 0, 255, 0]);
    }
}
