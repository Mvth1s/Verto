pub mod ffmpeg;
pub mod image;
pub mod pandoc;
pub mod typst;

use std::path::Path;

/// Path a conversion writes to: the requested one, or the input with the new extension.
/// If a file is already there, `name (1).ext` is used instead, so that a conversion never
/// overwrites a file, nor deletes one when it fails.
pub fn output_path(input: &str, output_format: &str, requested: Option<String>) -> String {
    let wanted = requested.unwrap_or_else(|| {
        Path::new(input)
            .with_extension(output_format)
            .to_string_lossy()
            .into_owned()
    });
    let path = Path::new(&wanted);
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let extension = path.extension().unwrap_or_default().to_string_lossy();
    let mut free = path.to_path_buf();
    let mut n = 1;
    while free.exists() {
        free = path.with_file_name(format!("{} ({}).{}", stem, n, extension));
        n += 1;
    }
    free.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_path_never_targets_an_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("clip.mp4");
        std::fs::write(&source, "original").unwrap();
        let source = source.to_str().unwrap();

        let same_format = output_path(source, "mp4", Some(source.to_string()));
        assert_eq!(
            Path::new(&same_format),
            dir.path().join("clip (1).mp4").as_path()
        );

        std::fs::write(&same_format, "first").unwrap();
        assert_eq!(
            Path::new(&output_path(source, "mp4", None)),
            dir.path().join("clip (2).mp4").as_path()
        );
    }

    #[test]
    fn test_output_path_keeps_the_requested_extension() {
        let dir = tempfile::tempdir().unwrap();
        let taken = dir.path().join("talk.html");
        std::fs::write(&taken, "notes").unwrap();
        let requested = Some(taken.to_string_lossy().into_owned());
        assert_eq!(
            Path::new(&output_path("talk.md", "revealjs", requested)),
            dir.path().join("talk (1).html").as_path()
        );
    }

    #[test]
    fn test_output_path_keeps_a_free_name() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("clip.mov");
        assert_eq!(
            Path::new(&output_path(source.to_str().unwrap(), "mp4", None)),
            dir.path().join("clip.mp4").as_path()
        );
    }
}
