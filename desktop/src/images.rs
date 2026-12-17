use gpui::ImageFormat;
use std::fs;
use std::path::{Path, PathBuf};

const IMAGES_DIRNAME: &str = "images";
const IMAGE_SUFFIX: &str = "png";
const MAX_ID_COMPONENT: usize = 120;

pub fn images_dir() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(
        PathBuf::from(appdata)
            .join("com.rubik.trigr")
            .join(IMAGES_DIRNAME),
    )
}
pub fn ensure_images_dir() -> Option<PathBuf> {
    let dir = images_dir()?;
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

pub fn safe_id_component(id: &str) -> String {
    let cleaned: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .take(MAX_ID_COMPONENT)
        .collect();
    if cleaned.is_empty() {
        "trigger".to_string()
    } else {
        cleaned
    }
}

pub fn image_file_name(trigger_id: &str) -> String {
    format!("{}.{}", safe_id_component(trigger_id), IMAGE_SUFFIX)
}

pub fn accepted_image_mime(mime: &str) -> bool {
    matches!(mime, "png" | "bmp")
}

pub fn image_mime(format: ImageFormat) -> Option<&'static str> {
    match format {
        ImageFormat::Png => Some("png"),
        ImageFormat::Bmp => Some("bmp"),
        _ => None,
    }
}

pub fn save_image_bytes(trigger_id: &str, bytes: &[u8], mime: &str) -> Result<PathBuf, ()> {
    let dir = ensure_images_dir().ok_or(())?;
    save_image_bytes_into(&dir, trigger_id, bytes, mime)
}

pub fn save_image_bytes_into(
    dir: &Path,
    trigger_id: &str,
    bytes: &[u8],
    mime: &str,
) -> Result<PathBuf, ()> {
    if !accepted_image_mime(mime) || bytes.is_empty() {
        return Err(());
    }
    let path = dir.join(image_file_name(trigger_id));
    fs::write(&path, bytes).map_err(|_| ())?;
    Ok(path)
}

pub fn copy_image_file(trigger_id: &str, source: &Path) -> Result<PathBuf, ()> {
    let dir = ensure_images_dir().ok_or(())?;
    copy_image_file_into(&dir, trigger_id, source)
}

pub fn copy_image_file_into(
    dir: &Path,
    trigger_id: &str,
    source: &Path,
) -> Result<PathBuf, ()> {
    if !source.is_file() {
        return Err(());
    }
    let path = dir.join(image_file_name(trigger_id));
    fs::copy(source, &path).map_err(|_| ())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_component_keeps_safe_chars_only() {
        assert_eq!(safe_id_component("abc-12_DEF.9"), "abc-12_DEF.9");
        assert_eq!(safe_id_component("pkg:today!"), "pkg_today_");
        assert_eq!(safe_id_component(""), "trigger");
        let long = "a".repeat(200);
        assert_eq!(safe_id_component(&long).len(), MAX_ID_COMPONENT);
    }

    #[test]
    fn file_name_uses_the_png_suffix() {
        assert_eq!(image_file_name("pkg:hi"), "pkg_hi.png");
    }

    #[test]
    fn mime_gate_accepts_png_and_bmp_only() {
        assert!(accepted_image_mime("png"));
        assert!(accepted_image_mime("bmp"));
        assert!(!accepted_image_mime("jpeg"));
        assert!(!accepted_image_mime("gif"));
        assert!(!accepted_image_mime("svg"));
        assert!(!accepted_image_mime(""));
        assert!(image_mime(ImageFormat::Png).is_some());
        assert!(image_mime(ImageFormat::Bmp).is_some());
        assert!(image_mime(ImageFormat::Jpeg).is_none());
        assert!(image_mime(ImageFormat::Svg).is_none());
    }

    #[test]
    fn save_image_rejects_unknown_mime_and_empty_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let out = save_image_bytes_into(&root, "t1", &[], "png");
        assert!(out.is_err());
        let out = save_image_bytes_into(&root, "t1", &[1, 2, 3], "jpeg");
        assert!(out.is_err());
        assert!(root.read_dir().unwrap().next().is_none());
    }

    #[test]
    fn save_image_writes_bytes_under_a_stable_name() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let bytes: Vec<u8> = (0..64).collect();
        let path = save_image_bytes_into(&root, "trigger 1/x", &bytes, "bmp").unwrap();
        assert_eq!(path.file_name().unwrap().to_str(), Some("trigger_1_x.png"));
        assert_eq!(fs::read(&path).unwrap(), bytes);
        let again = save_image_bytes_into(&root, "trigger 1/x", &[9], "png").unwrap();
        assert_eq!(again, path);
        assert_eq!(fs::read(&path).unwrap(), vec![9]);
    }

    #[test]
    fn copy_image_file_requires_a_real_source() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        assert!(copy_image_file_into(&root, "t", &root.join("missing.png")).is_err());
        let source = root.join("source.png");
        fs::write(&source, [7u8, 8]).unwrap();
        let out = copy_image_file_into(&root, "copied trigger", &source).unwrap();
        assert_eq!(out.file_name().unwrap().to_str(), Some("copied_trigger.png"));
        assert_eq!(fs::read(&out).unwrap(), vec![7, 8]);
    }
}
