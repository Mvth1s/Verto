use crate::converters::ffmpeg as ffmpeg_converter;
use crate::converters::image as image_converter;
use crate::converters::typst::draw_svg;
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
pub struct ConversionResult {
    pub output_path: String,
    pub input_size: u64,
    pub output_size: u64,
    pub saved_bytes: i64,
}

#[tauri::command]
pub async fn convert_image(
    app: tauri::AppHandle,
    input_path: String,
    output_format: String,
    quality: Option<u8>,
    resize_width: Option<u32>,
    resize_height: Option<u32>,
    output_path: Option<String>,
) -> Result<ConversionResult, String> {
    let input = Path::new(&input_path);
    if !input.is_absolute() {
        return Err("Input path must be absolute".to_string());
    }

    if let Some(ref out) = output_path {
        if !Path::new(out).is_absolute() {
            return Err("Output path must be absolute".to_string());
        }
    }
    let out_path = crate::converters::output_path(&input_path, &output_format, output_path);

    let input_size = std::fs::metadata(input).map_err(|e| e.to_string())?.len();
    // Typst draws SVGs, which neither the image crate nor FFmpeg can read.
    let is_svg = input
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
    let mut size = (resize_width, resize_height);
    let drawing = if is_svg {
        let dir = draw_svg(&app, &input_path, &output_format, size).await?;
        // Already drawn at the requested size.
        size = (None, None);
        Some(dir)
    } else {
        None
    };
    let source = match &drawing {
        Some(dir) => dir.path().join("out.png").to_string_lossy().into_owned(),
        None => input_path,
    };

    let resize = match size {
        (Some(w), Some(h)) => Some((w, h)),
        (Some(w), None) => Some((w, u32::MAX)),
        (None, Some(h)) => Some((u32::MAX, h)),
        (None, None) => None,
    };
    let (from, format, to) = (source.clone(), output_format.clone(), out_path.clone());
    let native = tauri::async_runtime::spawn_blocking(move || {
        image_converter::convert(&from, &format, quality, Some(&to), resize)
    })
    .await
    .map_err(|e| e.to_string())?;

    // FFmpeg takes over for what the image crate cannot read or write: HEIC, AVIF, some TIFFs...
    let (output_path, output_size) = match native {
        Ok(result) => (result.output_path, result.output_size),
        Err(_) => {
            let resize = match size {
                (None, None) => None,
                pair => Some(pair),
            };
            let result = ffmpeg_converter::convert_image(
                &app,
                &source,
                &output_format,
                &out_path,
                quality,
                resize,
            )
            .await?;
            (result.output_path, result.output_size)
        }
    };

    Ok(ConversionResult {
        saved_bytes: input_size as i64 - output_size as i64,
        output_path,
        input_size,
        output_size,
    })
}
