//! Encode only the supplied stage pixels. No filesystem or network access is
//! needed for browser exports.
use eframe::egui::ColorImage;

fn encode(image: &ColorImage) -> Result<Vec<u8>, String> {
    let [width, height] = image.size;
    if width == 0 || height == 0 || width.checked_mul(height) != Some(image.pixels.len()) {
        return Err("No image to save.".into());
    }
    let mut rgba = Vec::with_capacity(image.pixels.len() * 4);
    for pixel in &image.pixels {
        // PNG uses straight alpha. Opaque stage pixels need no conversion.
        let color = if pixel.a() == 255 {
            pixel.to_array()
        } else {
            pixel.to_srgba_unmultiplied()
        };
        rgba.extend_from_slice(&color);
    }
    let mut data = Vec::new();
    let mut encoder = png::Encoder::new(&mut data, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().map_err(|err| err.to_string())?;
    writer
        .write_image_data(&rgba)
        .map_err(|err| err.to_string())?;
    writer.finish().map_err(|err| err.to_string())?;
    Ok(data)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save(image: &ColorImage) -> Result<(), String> {
    let path = rfd::FileDialog::new()
        .set_title("Save Torus snapshot")
        .add_filter("PNG image", &["png"])
        .set_file_name("torus.png")
        .save_file()
        .ok_or("Save cancelled.")?;
    let bytes = encode(image)?;
    std::fs::write(path, bytes).map_err(|err| format!("Could not save snapshot. {err}"))
}

#[cfg(target_arch = "wasm32")]
pub fn save(image: &ColorImage) -> Result<(), String> {
    download(&encode(image)?, "image/png", "torus.png")
}

#[cfg(target_arch = "wasm32")]
pub fn download(bytes: &[u8], mime: &str, filename: &str) -> Result<(), String> {
    use wasm_bindgen::{closure::Closure, JsCast};
    use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

    let window = web_sys::window().ok_or("Browser unavailable.")?;
    let document = window.document().ok_or("Document unavailable.")?;
    let body = document.body().ok_or("Document unavailable.")?;
    let link = document
        .create_element("a")
        .map_err(|_| "Could not create download link.")?
        .dyn_into::<HtmlAnchorElement>()
        .map_err(|_| "Download link unavailable.")?;
    let parts = js_sys::Array::new();
    parts.push(&js_sys::Uint8Array::from(bytes));
    let options = BlobPropertyBag::new();
    options.set_type(mime);
    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &options)
        .map_err(|_| "Could not prepare download.")?;
    let url =
        Url::create_object_url_with_blob(&blob).map_err(|_| "Could not create download URL.")?;
    link.set_href(&url);
    link.set_download(filename);
    link.set_hidden(true);
    if body.append_child(&link).is_err() {
        let _ = Url::revoke_object_url(&url);
        return Err("Could not start the download.".into());
    }
    link.click();
    link.remove();

    // Browsers may resolve the link asynchronously after the click.
    let revoke_url = url.clone();
    let cleanup = Closure::once_into_js(move || {
        let _ = Url::revoke_object_url(&revoke_url);
    });
    if window
        .set_timeout_with_callback_and_timeout_and_arguments_0(cleanup.unchecked_ref(), 30_000)
        .is_err()
    {
        let _ = Url::revoke_object_url(&url);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_retains_stage_colors_orientation_and_size() {
        let pixels = [255, 26, 10, 255, 12, 80, 251, 255];
        let image = ColorImage::from_rgba_unmultiplied([1, 2], &pixels);
        let encoded = encode(&image).unwrap();
        let mut reader = png::Decoder::new(encoded.as_slice()).read_info().unwrap();
        let mut output = [0; 8];
        let info = reader.next_frame(&mut output).unwrap();
        assert_eq!([info.width, info.height], [1, 2]);
        assert_eq!(output, pixels);
    }
}
