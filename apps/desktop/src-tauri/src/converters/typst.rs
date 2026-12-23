use std::path::{Path, PathBuf};
use tauri_plugin_shell::ShellExt;

/// Typst as installed: next to the app, where Tauri puts its sidecars.
pub fn path() -> Result<PathBuf, String> {
    let app = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(app.with_file_name(format!("typst{}", std::env::consts::EXE_SUFFIX)))
}

/// The downloaded Typst under its installed name, the only one Pandoc accepts.
#[cfg(test)]
pub fn installed_copy(dir: &Path) -> PathBuf {
    let binaries = Path::new(env!("CARGO_MANIFEST_DIR")).join("binaries");
    let downloaded = std::fs::read_dir(binaries)
        .unwrap()
        .map(Result::unwrap)
        .find(|file| file.file_name().to_string_lossy().starts_with("typst-"))
        .expect("download-typst.sh has not been run")
        .path();
    let installed = dir.join(format!("typst{}", std::env::consts::EXE_SUFFIX));
    // Linux may refuse to run a file that was just copied, so link it when possible.
    std::fs::hard_link(&downloaded, &installed)
        .or_else(|_| std::fs::copy(&downloaded, &installed).map(|_| ()))
        .unwrap();
    installed
}

/// Requested width and height, in pixels.
type Size = (Option<u32>, Option<u32>);

/// At 72 pixels per inch, one point of the page is one pixel of the picture.
const DRAW_ARGS: [&str; 5] = ["compile", "--ppi", "72", "page.typ", "out.png"];

/// Writes into `dir` a page that is exactly the drawing, at the requested size if there is one.
/// Enlarging the finished picture instead would make it blurry.
fn prepare(dir: &Path, input_path: &str, output_format: &str, size: Size) -> std::io::Result<()> {
    let fill = if super::ffmpeg::OPAQUE_FORMATS.contains(&output_format) {
        "white"
    } else {
        "none"
    };
    let ratio = match size {
        // A point is 4/3 of a CSS pixel.
        (None, None) => "4 / 3".to_string(),
        (Some(w), None) => format!("{w}pt / size.width"),
        (None, Some(h)) => format!("{h}pt / size.height"),
        (Some(w), Some(h)) => format!("calc.min({w}pt / size.width, {h}pt / size.height)"),
    };
    let page = format!(
        r#"#set page(width: auto, height: auto, margin: 0pt, fill: {fill})
#context {{
  let size = measure(image("in.svg"))
  image("in.svg", width: size.width * ({ratio}))
}}
"#
    );
    // shortcut: pictures the SVG links to are left out, copy them too if someone needs them.
    std::fs::write(dir.join("in.svg"), std::fs::read(input_path)?)?;
    std::fs::write(dir.join("page.typ"), page)
}

/// Draws an SVG as `out.png` in a temporary folder, deleted when the returned value is dropped.
pub async fn draw_svg(
    app: &tauri::AppHandle,
    input_path: &str,
    output_format: &str,
    size: Size,
) -> Result<tempfile::TempDir, String> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    prepare(dir.path(), input_path, output_format, size).map_err(|e| e.to_string())?;
    let out = app
        .shell()
        .sidecar("typst")
        .map_err(|e| e.to_string())?
        .args(DRAW_ARGS)
        .current_dir(dir.path())
        .output()
        .await
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        let error = String::from_utf8_lossy(&out.stderr);
        return Err(format!("typst failed: {}", error.trim()));
    }
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A red square on the left half, nothing on the right half.
    const HALF_RED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" SIZE viewBox="0 0 40 20"><rect width="20" height="20" fill="#f00"/></svg>"##;

    fn draw(attributes: &str, format: &str, size: Size) -> image::RgbaImage {
        let source = tempfile::tempdir().unwrap();
        let input = source.path().join("l'été (1).svg");
        std::fs::write(&input, HALF_RED.replace("SIZE", attributes)).unwrap();
        let dir = tempfile::tempdir().unwrap();
        prepare(dir.path(), input.to_str().unwrap(), format, size).unwrap();
        let out = std::process::Command::new(installed_copy(dir.path()))
            .args(DRAW_ARGS)
            .current_dir(dir.path())
            .output()
            .unwrap();
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{}", error);
        image::open(dir.path().join("out.png"))
            .unwrap()
            .into_rgba8()
    }

    #[test]
    fn test_svg_keeps_its_size_and_transparency() {
        for attributes in [r#"width="40" height="20""#, ""] {
            let picture = draw(attributes, "png", (None, None));
            assert_eq!(picture.dimensions(), (40, 20));
            assert_eq!(picture.get_pixel(5, 10).0, [255, 0, 0, 255]);
            assert_eq!(picture.get_pixel(35, 10).0[3], 0);
        }
    }

    #[test]
    fn test_svg_gets_a_white_page_when_the_format_has_no_transparency() {
        let picture = draw("", "jpeg", (None, None));
        assert_eq!(picture.get_pixel(35, 10).0, [255; 4]);
    }

    #[test]
    fn test_svg_is_drawn_at_the_requested_size() {
        let size = |w, h| draw("", "png", (w, h)).dimensions();
        assert_eq!(size(Some(1000), None), (1000, 500));
        assert_eq!(size(None, Some(300)), (600, 300));
        assert_eq!(size(Some(1000), Some(100)), (200, 100));
        // Sharp: no blended pixel between the red half and the empty half.
        let picture = draw("", "png", (Some(1000), None));
        assert_eq!(picture.get_pixel(498, 250).0, [255, 0, 0, 255]);
        assert_eq!(picture.get_pixel(501, 250).0[3], 0);
    }
}
