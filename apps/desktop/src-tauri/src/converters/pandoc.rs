use serde::Serialize;
use tauri_plugin_shell::process::CommandEvent;
use tauri_plugin_shell::ShellExt;

#[derive(Debug, Serialize)]
pub struct ConversionResult {
    pub output_path: String,
    pub input_size: u64,
    pub output_size: u64,
}

const ALLOWED_FORMATS: &[&str] = &[
    // Core
    "html", "pdf", "docx", "md", "rst", "odt", "epub", // Text/markup - priority
    "txt", "tex", "typ", "adoc", "org", "rtf", "pptx", // Data
    "ipynb", "docbook", "json", "xml", "opml", // Niche
    "textile", "wiki", "dokuwiki", "muse", "man", "ms", "beamer", "tei", "fb2", "icml", "jira",
    "markua", "zimwiki", "xwiki", "dj", "texi", // Web presentations
    "s5", "slidy", "slideous", "revealjs",
];

/// Returns the Pandoc `-t` format name for a given file extension.
/// For most formats the name matches the extension; only exceptions need explicit mapping.
fn output_format_flag(format: &str) -> &str {
    match format {
        "txt" => "plain",
        "tex" => "latex",
        "adoc" => "asciidoc",
        "md" => "markdown",
        "wiki" => "mediawiki",
        "docbook" => "docbook5",
        "xml" => "jats",
        "typ" => "typst",
        "dj" => "djot",
        "texi" => "texinfo",
        other => other,
    }
}

/// Reader to ask for when Pandoc does not recognise the extension and would read Markdown.
fn input_format_flag(input_path: &str) -> Option<&'static str> {
    let extension = std::path::Path::new(input_path).extension()?.to_str()?;
    match extension.to_lowercase().as_str() {
        "dbk" | "docbook" => Some("docbook"),
        _ => None,
    }
}

/// Pandoc options: a complete document, with its images looked up next to the source file.
/// Pandoc runs there: Typst only reads pictures from the folder it runs in.
fn work_dir() -> std::io::Result<tempfile::TempDir> {
    let dir = tempfile::tempdir()?;
    std::fs::write(dir.path().join("pdf.lua"), include_str!("pdf.lua"))?;
    Ok(dir)
}

fn pandoc_args(
    input_path: &str,
    output_format: &str,
    out_path: &str,
    typst: &std::path::Path,
) -> Vec<String> {
    let dir = std::path::Path::new(input_path)
        .parent()
        .unwrap_or(std::path::Path::new("."));
    let mut args = vec![
        input_path.to_string(),
        "-s".to_string(),
        format!("--resource-path={}", dir.display()),
        "-t".to_string(),
        output_format_flag(output_format).to_string(),
        "-o".to_string(),
        out_path.to_string(),
    ];
    if let Some(reader) = input_format_flag(input_path) {
        args.extend(["-f".to_string(), reader.to_string()]);
    }
    if output_format == "pdf" {
        args.push(format!("--pdf-engine={}", typst.display()));
        args.push("--extract-media=.".to_string());
        args.push("--lua-filter=pdf.lua".to_string());
        // Pandoc's defaults are US Letter and no font at all, which Typst refuses.
        // shortcut: these win over a document's own header, use --metadata-file if someone minds.
        args.extend(["-V", "papersize=a4"].map(String::from));
        args.extend(["-V", "mainfont=Libertinus Serif"].map(String::from));
    }
    args
}

pub async fn convert(
    app: &tauri::AppHandle,
    input_path: &str,
    output_format: &str,
    output_path: Option<&str>,
) -> Result<ConversionResult, String> {
    if !std::path::Path::new(input_path).exists() {
        return Err(format!("Input file not found: {}", input_path));
    }

    if !ALLOWED_FORMATS.contains(&output_format) {
        return Err(format!(
            "Unsupported output format: {}. Allowed: {}",
            output_format,
            ALLOWED_FORMATS.join(", ")
        ));
    }

    let out_path = match output_path {
        Some(p) => p.to_string(),
        None => std::path::Path::new(input_path)
            .with_extension(output_format)
            .to_str()
            .ok_or("Failed to compute output path")?
            .to_string(),
    };

    if !std::path::Path::new(input_path).is_absolute() {
        return Err("Input path must be absolute".to_string());
    }
    if !std::path::Path::new(&out_path).is_absolute() {
        return Err("Output path must be absolute".to_string());
    }

    let input_size = std::fs::metadata(input_path)
        .map_err(|e| format!("Failed to read input metadata: {}", e))?
        .len();

    let typst = super::typst::path()?;
    let work_dir = work_dir().map_err(|e| e.to_string())?;
    let (mut rx, _child) = app
        .shell()
        .sidecar("pandoc")
        .map_err(|e| e.to_string())?
        .args(pandoc_args(input_path, output_format, &out_path, &typst))
        .current_dir(work_dir.path())
        .spawn()
        .map_err(|e| e.to_string())?;

    let mut stderr_buf = String::new();
    let mut exit_code: Option<i32> = None;

    while let Some(event) = rx.recv().await {
        match event {
            CommandEvent::Stderr(line) => {
                stderr_buf.push_str(&String::from_utf8_lossy(&line));
            }
            CommandEvent::Terminated(payload) => {
                exit_code = payload.code;
                break;
            }
            _ => {}
        }
    }

    if exit_code != Some(0) {
        return Err(format!("pandoc failed: {}", stderr_buf.trim()));
    }

    let output_size = std::fs::metadata(&out_path)
        .map_err(|e| format!("Failed to read output metadata: {}", e))?
        .len();

    Ok(ConversionResult {
        output_path: out_path,
        input_size,
        output_size,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::converters::typst::installed_copy;
    use std::path::PathBuf;

    fn fixture(name: &str) -> String {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name)
            .to_string_lossy()
            .into_owned()
    }

    /// Locate the downloaded Pandoc sidecar binary, whichever platform we're on.
    fn pandoc_bin() -> Option<PathBuf> {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("binaries");
        [
            "pandoc-x86_64-unknown-linux-gnu",
            "pandoc-aarch64-unknown-linux-gnu",
            "pandoc-x86_64-apple-darwin",
            "pandoc-aarch64-apple-darwin",
            "pandoc-x86_64-pc-windows-msvc.exe",
        ]
        .iter()
        .map(|name| base.join(name))
        .find(|p| p.exists() && p.metadata().map(|m| m.len() > 0).unwrap_or(false))
    }

    // ── Format validation ─────────────────────────────────────────────────────

    #[test]
    fn test_allowed_formats_accepted() {
        for fmt in &[
            "html", "docx", "md", "rst", "odt", "epub", "pdf", "tex", "org", "txt", "adoc", "rtf",
            "pptx", "ipynb", "docbook", "json", "xml", "wiki", "fb2", "revealjs",
        ] {
            assert!(ALLOWED_FORMATS.contains(fmt), "{} should be allowed", fmt);
        }
    }

    #[test]
    fn test_disallowed_formats_rejected() {
        for fmt in &["mp3", "png", "zip", ""] {
            assert!(
                !ALLOWED_FORMATS.contains(fmt),
                "{} should not be allowed",
                fmt
            );
        }
    }

    #[test]
    fn test_output_format_flag() {
        assert_eq!(output_format_flag("txt"), "plain");
        assert_eq!(output_format_flag("tex"), "latex");
        assert_eq!(output_format_flag("adoc"), "asciidoc");
        assert_eq!(output_format_flag("md"), "markdown");
        assert_eq!(output_format_flag("wiki"), "mediawiki");
        assert_eq!(output_format_flag("docbook"), "docbook5");
        assert_eq!(output_format_flag("xml"), "jats");
        // identity mappings
        assert_eq!(output_format_flag("html"), "html");
        assert_eq!(output_format_flag("pdf"), "pdf");
        assert_eq!(output_format_flag("docx"), "docx");
        assert_eq!(output_format_flag("pptx"), "pptx");
        assert_eq!(output_format_flag("org"), "org");
        assert_eq!(output_format_flag("rtf"), "rtf");
        assert_eq!(output_format_flag("revealjs"), "revealjs");
    }

    // ── Output path computation ───────────────────────────────────────────────

    #[test]
    fn test_output_path_replaces_extension() {
        let p = PathBuf::from("/tmp/note.md").with_extension("html");
        assert_eq!(p.to_str().unwrap(), "/tmp/note.html");
    }

    #[test]
    fn test_output_path_docx_to_md() {
        let p = PathBuf::from("/home/user/report.docx").with_extension("md");
        assert_eq!(p.to_str().unwrap(), "/home/user/report.md");
    }

    // ── Integration: real Pandoc sidecar ─────────────────────────────────────

    #[test]
    fn test_document_is_complete_and_keeps_local_images() {
        let pandoc = match pandoc_bin() {
            Some(p) => p,
            None => return,
        };
        let dir = tempfile::tempdir().unwrap();
        let work_dir = work_dir().unwrap();
        let typst = installed_copy(work_dir.path());
        let picture = image::open(fixture("sample.png")).unwrap();
        picture.save(dir.path().join("picture.png")).unwrap();
        picture.save(dir.path().join("picture.bmp")).unwrap();
        let input = dir.path().join("note.md");
        std::fs::copy(fixture("report.md"), &input).unwrap();
        let convert = |input: &std::path::Path, format: &str| {
            let output = dir.path().join(format!("note.{}", format));
            let args = pandoc_args(
                input.to_str().unwrap(),
                format,
                output.to_str().unwrap(),
                &typst,
            );
            let status = std::process::Command::new(&pandoc)
                .args(args)
                .current_dir(work_dir.path())
                .status()
                .expect("failed to run pandoc");
            assert!(status.success());
            std::fs::read(output).unwrap()
        };

        assert!(convert(&input, "html").starts_with(b"<!DOCTYPE html>"));
        let contains =
            |file: &[u8], text: &str| file.windows(text.len()).any(|w| w == text.as_bytes());
        assert!(contains(&convert(&input, "docx"), "word/media"));
        for source in [&input, &dir.path().join("note.docx")] {
            let pdf = convert(source, "pdf");
            assert!(pdf.starts_with(b"%PDF"));
            assert!(contains(&pdf, "/Image"), "the picture is missing");
            assert!(contains(&pdf, "841.8"), "the page is not A4");
        }

        let links = dir.path().join("links.md");
        std::fs::write(&links, "[top](#) [code](#c)\n\n```{#c}\ncode\n```\n").unwrap();
        convert(&links, "pdf");

        let table = dir.path().join("table.csv");
        std::fs::write(&table, "ligne,prix\n".repeat(200)).unwrap();
        let pages = convert(&table, "pdf")
            .windows(5)
            .filter(|w| w == b"841.8")
            .count();
        assert!(pages > 5, "200 rows were cut to {} pages", pages);
    }

    /// Writes every offered format, then reads back the ones the app accepts as input.
    #[test]
    fn test_every_format_with_app_options() {
        let pandoc = match pandoc_bin() {
            Some(p) => p,
            None => return,
        };
        let dir = tempfile::tempdir().unwrap();
        let work_dir = work_dir().unwrap();
        let typst = installed_copy(work_dir.path());
        let input = dir.path().join("note.md");
        std::fs::write(&input, "# Title\n\nSome **needle** text.\n").unwrap();
        let mut failures = Vec::new();
        let mut convert = |input: &PathBuf, format: &str, output: PathBuf| {
            let args = pandoc_args(
                input.to_str().unwrap(),
                format,
                output.to_str().unwrap(),
                &typst,
            );
            let out = std::process::Command::new(&pandoc)
                .args(args)
                .current_dir(work_dir.path())
                .output()
                .expect("failed to run pandoc");
            if !out.status.success() {
                let error = String::from_utf8_lossy(&out.stderr);
                failures.push(format!("{} to {}: {}", input.display(), format, error));
            }
            output
        };
        for format in ALLOWED_FORMATS {
            convert(&input, format, dir.path().join(format!("out.{}", format)));
        }
        let readable = [
            "html", "docx", "md", "rst", "odt", "epub", "tex", "typ", "org", "rtf", "ipynb",
            "docbook", "opml", "textile", "wiki", "dokuwiki", "muse", "fb2", "dj",
        ];
        for format in readable {
            let written = dir.path().join(format!("out.{}", format));
            let back = convert(
                &written,
                "html",
                dir.path().join(format!("{}.html", format)),
            );
            let html = std::fs::read_to_string(back).unwrap();
            assert!(
                html.contains("<strong>needle</strong>"),
                "{}: {}",
                format,
                html
            );
        }
        assert!(failures.is_empty(), "\n{}", failures.join("\n"));
    }

    #[test]
    fn test_md_to_html() {
        let pandoc = match pandoc_bin() {
            Some(p) => p,
            None => return,
        };
        let input = fixture("sample.md");
        if !PathBuf::from(&input).exists() {
            return;
        }

        let output = std::env::temp_dir()
            .join("verto_test_pandoc_md_to_html.html")
            .to_string_lossy()
            .into_owned();

        let status = std::process::Command::new(&pandoc)
            .args([&input, "-o", &output])
            .status()
            .expect("failed to run pandoc");

        assert!(status.success(), "pandoc md→html failed");
        assert!(PathBuf::from(&output).exists());
        let content = std::fs::read_to_string(&output).unwrap();
        assert!(content.contains('<'), "output should contain HTML tags");
        let _ = std::fs::remove_file(&output);
    }

    #[test]
    fn test_md_to_docx() {
        let pandoc = match pandoc_bin() {
            Some(p) => p,
            None => return,
        };
        let input = fixture("sample.md");
        if !PathBuf::from(&input).exists() {
            return;
        }

        let output = std::env::temp_dir()
            .join("verto_test_pandoc_md_to_docx.docx")
            .to_string_lossy()
            .into_owned();

        let status = std::process::Command::new(&pandoc)
            .args([&input, "-o", &output])
            .status()
            .expect("failed to run pandoc");

        assert!(status.success(), "pandoc md→docx failed");
        assert!(PathBuf::from(&output).exists());
        // DOCX is a ZIP archive, verify PK magic bytes
        let bytes = std::fs::read(&output).unwrap();
        assert_eq!(&bytes[..2], b"PK", "docx should be a valid ZIP/OOXML");
        let _ = std::fs::remove_file(&output);
    }

    #[test]
    fn test_nonexistent_input_fails() {
        let pandoc = match pandoc_bin() {
            Some(p) => p,
            None => return,
        };

        let output = std::env::temp_dir()
            .join("verto_test_pandoc_nonexistent.html")
            .to_string_lossy()
            .into_owned();

        let status = std::process::Command::new(&pandoc)
            .args(["/nonexistent/path/file.md", "-o", &output])
            .status()
            .expect("failed to run pandoc");

        assert!(!status.success(), "pandoc should fail on nonexistent input");
    }
}
