//! X11 screenshot capture through a private XCB connection.

use notwig_rack_core::{Error, Result, WindowHandle};
use winit::window::Window;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt, ImageFormat};

pub(crate) fn capture_png(window: &Window) -> Result<Vec<u8>> {
    let WindowHandle::X11(window_id) = crate::winit_window::parent_handle(window)? else {
        return Err(Error::Other(
            "X11 capture requires an X11 window handle".into(),
        ));
    };
    let window_id = u32::try_from(window_id)
        .map_err(|_| Error::Other("X11 window id does not fit in 32 bits".into()))?;
    let (connection, _screen) = x11rb::connect(None)
        .map_err(|error| Error::Other(format!("connect to X11 for capture: {error}")))?;
    let geometry = connection
        .get_geometry(window_id)
        .map_err(|error| Error::Other(format!("X11 get_geometry: {error}")))?
        .reply()
        .map_err(|error| Error::Other(format!("X11 get_geometry reply: {error}")))?;
    if geometry.width == 0 || geometry.height == 0 {
        return Err(Error::Other("plugin editor window has zero size".into()));
    }
    let translated = connection
        .translate_coordinates(window_id, geometry.root, 0, 0)
        .map_err(|error| Error::Other(format!("X11 translate_coordinates: {error}")))?
        .reply()
        .map_err(|error| Error::Other(format!("X11 translate_coordinates reply: {error}")))?;

    let (x, y, width, height) = crop_to_root(
        i32::from(translated.dst_x),
        i32::from(translated.dst_y),
        u32::from(geometry.width),
        u32::from(geometry.height),
    )?;
    let reply = connection
        .get_image(
            ImageFormat::Z_PIXMAP,
            geometry.root,
            i16::try_from(x).map_err(|_| Error::Other("capture x coordinate too large".into()))?,
            i16::try_from(y).map_err(|_| Error::Other("capture y coordinate too large".into()))?,
            u16::try_from(width).map_err(|_| Error::Other("capture width too large".into()))?,
            u16::try_from(height).map_err(|_| Error::Other("capture height too large".into()))?,
            !0,
        )
        .map_err(|error| Error::Other(format!("X11 get_image: {error}")))?
        .reply()
        .map_err(|error| Error::Other(format!("X11 get_image reply: {error}")))?;
    let setup = connection.setup();
    let format = setup
        .pixmap_formats
        .iter()
        .find(|format| format.depth == reply.depth);
    let bits_per_pixel = format.map_or(32, |format| u32::from(format.bits_per_pixel));
    let scanline_pad = format.map_or(32, |format| u32::from(format.scanline_pad));
    let visual = setup
        .roots
        .iter()
        .find(|root| root.root == geometry.root)
        .and_then(|root| {
            root.allowed_depths
                .iter()
                .filter(|depth| depth.depth == reply.depth)
                .flat_map(|depth| depth.visuals.iter())
                .find(|visual| visual.visual_id == reply.visual)
        });
    let masks = visual.map_or((0x00ff_0000, 0x0000_ff00, 0x0000_00ff), |visual| {
        (visual.red_mask, visual.green_mask, visual.blue_mask)
    });
    let rgb = decode_zpixmap(
        &reply.data,
        width,
        height,
        bits_per_pixel,
        scanline_pad,
        masks,
        matches!(
            setup.image_byte_order,
            x11rb::protocol::xproto::ImageOrder::LSB_FIRST
        ),
    )?;
    super::encode_rgb_png(width, height, rgb)
}

fn crop_to_root(x: i32, y: i32, width: u32, height: u32) -> Result<(u32, u32, u32, u32)> {
    let left = x.max(0);
    let top = y.max(0);
    let right = x.saturating_add(i32::try_from(width).unwrap_or(i32::MAX));
    let bottom = y.saturating_add(i32::try_from(height).unwrap_or(i32::MAX));
    let width = u32::try_from(right - left).unwrap_or(0).min(width);
    let height = u32::try_from(bottom - top).unwrap_or(0).min(height);
    if width == 0 || height == 0 {
        return Err(Error::Other(
            "plugin editor window is outside the root window".into(),
        ));
    }
    Ok((
        u32::try_from(left).unwrap_or(0),
        u32::try_from(top).unwrap_or(0),
        width,
        height,
    ))
}

fn decode_zpixmap(
    data: &[u8],
    width: u32,
    height: u32,
    bits_per_pixel: u32,
    scanline_pad: u32,
    masks: (u32, u32, u32),
    little_endian: bool,
) -> Result<Vec<u8>> {
    let bytes_per_pixel = usize::try_from(bits_per_pixel.div_ceil(8))
        .map_err(|_| Error::Other("unsupported X11 pixel size".into()))?;
    if bytes_per_pixel == 0 || bytes_per_pixel > 4 {
        return Err(Error::Other(format!(
            "unsupported X11 pixel size {bits_per_pixel} bits"
        )));
    }
    let row_bits = u64::from(width) * u64::from(bits_per_pixel);
    let pad = u64::from(scanline_pad.max(1));
    let row_bytes = usize::try_from(row_bits.div_ceil(pad) * pad / 8)
        .map_err(|_| Error::Other("unsupported X11 image stride".into()))?;
    let needed = row_bytes
        .checked_mul(usize::try_from(height).map_err(|_| Error::Other("image too tall".into()))?)
        .ok_or_else(|| Error::Other("X11 image dimensions overflow".into()))?;
    if data.len() < needed {
        return Err(Error::Other(format!(
            "X11 image is short: {} bytes for {needed} expected",
            data.len()
        )));
    }
    let mut rgb = Vec::with_capacity((width as usize) * (height as usize) * 3);
    for row in 0..height as usize {
        let start = row * row_bytes;
        for column in 0..width as usize {
            let offset = start + column * bytes_per_pixel;
            let mut value = 0_u32;
            for byte in 0..bytes_per_pixel {
                let shift = if little_endian {
                    byte * 8
                } else {
                    (bytes_per_pixel - 1 - byte) * 8
                };
                value |= u32::from(data[offset + byte]) << shift;
            }
            rgb.push(component(value, masks.0));
            rgb.push(component(value, masks.1));
            rgb.push(component(value, masks.2));
        }
    }
    Ok(rgb)
}

fn component(value: u32, mask: u32) -> u8 {
    if mask == 0 {
        return 0;
    }
    let shift = mask.trailing_zeros();
    let max = mask >> shift;
    if max == 0 {
        return 0;
    }
    let value = (value & mask) >> shift;
    u8::try_from((u64::from(value) * 255 + u64::from(max) / 2) / u64::from(max)).unwrap_or(255)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_32_bit_lsb_pixels() {
        let pixels = [0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0x00, 0x00];
        let rgb = decode_zpixmap(
            &pixels,
            2,
            1,
            32,
            32,
            (0x00ff_0000, 0x0000_ff00, 0x0000_00ff),
            true,
        )
        .expect("decode");
        assert_eq!(rgb, vec![255, 0, 0, 0, 255, 0]);
    }

    #[test]
    fn decodes_16_bit_masked_pixels() {
        let pixels = [0x1f, 0x00, 0xe0, 0x07];
        let rgb =
            decode_zpixmap(&pixels, 2, 1, 16, 16, (0xf800, 0x07e0, 0x001f), true).expect("decode");
        assert_eq!(rgb, vec![0, 0, 255, 0, 255, 0]);
    }

    #[test]
    fn crops_windows_partly_off_screen() {
        assert_eq!(crop_to_root(10, 10, 100, 100).unwrap(), (10, 10, 100, 100));
        assert_eq!(crop_to_root(-10, -5, 100, 100).unwrap(), (0, 0, 90, 95));
        assert!(crop_to_root(0, 0, 0, 100).is_err());
    }
}
