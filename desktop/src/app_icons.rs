use std::path::PathBuf;
use windows_sys::Win32::{
    Foundation::HANDLE,
    Graphics::Gdi::{
        CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, BITMAPINFO, DIB_RGB_COLORS,
    },
    UI::{
        Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON},
        WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO},
    },
};

const BI_BITFIELDS: u32 = 3;
const DIB_HEADER_V5: u32 = 124;
const FILE_HEADER_BYTES: usize = 14;
const DATA_OFFSET: usize = FILE_HEADER_BYTES + DIB_HEADER_V5 as usize;
const MASK_RED: u32 = 0x00ff_0000;
const MASK_GREEN: u32 = 0x0000_ff00;
const MASK_BLUE: u32 = 0x0000_00ff;
const MASK_ALPHA: u32 = 0xff00_0000;

pub fn icons_dir() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)?;
    Some(base.join("com.rubik.trigr").join("icons"))
}

pub fn icon_cache_file_name(exe: &str) -> String {
    let cleaned: String = exe
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '_' { c } else { '_' })
        .collect();
    cleaned.chars().take(80).collect()
}

pub fn cached_icon_path(dir: &std::path::Path, exe: &str) -> Option<PathBuf> {
    let file = dir.join(format!("{}.bmp", icon_cache_file_name(exe)));
    file.is_file().then_some(file)
}

pub fn write_bmp_cache(dir: &std::path::Path, exe: &str, bmp: &[u8]) -> Option<PathBuf> {
    let file = dir.join(format!("{}.bmp", icon_cache_file_name(exe)));
    std::fs::write(&file, bmp).ok()?;
    Some(file)
}

pub fn extract_app_icon(exe_path: &str, exe: &str) -> Option<PathBuf> {
    if exe_path.trim().is_empty() {
        return None;
    }
    let dir = icons_dir()?;
    std::fs::create_dir_all(&dir).ok()?;
    if let Some(cached) = cached_icon_path(&dir, exe) {
        return Some(cached);
    }
    let (bgra, width, height) = icon_bgra(exe_path)?;
    let bmp = bmp_from_bgra(&bgra, width, height)?;
    write_bmp_cache(&dir, exe, &bmp)
}

pub fn bmp_from_bgra(bgra: &[u8], width: usize, height: usize) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || width > 2048 || height > 2048 {
        return None;
    }
    let row = width * 4;
    if bgra.len() < row * height {
        return None;
    }
    let data_len = row * height;
    let bytes: Vec<u8> = Vec::with_capacity(DATA_OFFSET + data_len);
    let mut out = bytes;
    out.extend_from_slice(b"BM");
    push_u32(&mut out, (DATA_OFFSET + data_len) as u32);
    out.extend_from_slice(&[0u8; 4]);
    push_u32(&mut out, DATA_OFFSET as u32);
    push_u32(&mut out, DIB_HEADER_V5);
    push_i32(&mut out, width as i32);
    push_i32(&mut out, height as i32);
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    push_u32(&mut out, BI_BITFIELDS);
    push_u32(&mut out, data_len as u32);
    out.extend_from_slice(&[0u8; 16]);
    push_u32(&mut out, 0x00ff_0000);
    push_u32(&mut out, 0x0000_ff00);
    push_u32(&mut out, 0x0000_00ff);
    push_u32(&mut out, MASK_ALPHA);
    out.extend_from_slice(&[0u8; 68]);
    out.extend_from_slice(&bgra[..data_len]);
    Some(out)
}

fn push_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn push_i32(out: &mut Vec<u8>, v: i32) {
    out.extend_from_slice(&v.to_le_bytes());
}

struct DibHeader {
    bytes: [u8; DIB_HEADER_V5 as usize],
}

impl DibHeader {
    fn new() -> Self {
        let mut bytes = [0u8; DIB_HEADER_V5 as usize];
        put_u32(&mut bytes, 0, DIB_HEADER_V5);
        put_u32(&mut bytes, 16, BI_BITFIELDS);
        put_u16(&mut bytes, 12, 1);
        put_u16(&mut bytes, 14, 32);
        Self { bytes }
    }
}

fn put_u32(bytes: &mut [u8], at: usize, v: u32) {
    bytes[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

fn put_u16(bytes: &mut [u8], at: usize, v: u16) {
    bytes[at..at + 2].copy_from_slice(&v.to_le_bytes());
}

fn icon_bgra(exe_path: &str) -> Option<(Vec<u8>, usize, usize)> {
    let wide: Vec<u16> = exe_path.encode_utf16().chain(std::iter::once(0)).collect();
    let (bgra, dims) = unsafe {
        let mut shfi: SHFILEINFOW = std::mem::zeroed();
        let ok = SHGetFileInfoW(
            wide.as_ptr(),
            0,
            &mut shfi,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if ok == 0 {
            return None;
        }
        let icon = shfi.hIcon;
        let extracted = icon_bgra_from_hicon(icon);
        DestroyIcon(icon);
        extracted
    }?;
    Some((bgra, dims.0 as usize, dims.1 as usize))
}

unsafe fn icon_bgra_from_hicon(icon: HANDLE) -> Option<(Vec<u8>, (i32, i32))> {
    unsafe {
        let mut info: ICONINFO = std::mem::zeroed();
        if GetIconInfo(icon, &mut info) == 0 {
            return None;
        }
        let color = info.hbmColor;
        let mask = info.hbmMask;
        let result = color_bgra(color);
        DeleteObject(color);
        DeleteObject(mask);
        result
    }
}

unsafe fn color_bgra(color: *mut core::ffi::c_void) -> Option<(Vec<u8>, (i32, i32))> {
    unsafe {
        if color.is_null() {
            return None;
        }
        let hdc = CreateCompatibleDC(core::ptr::null_mut());
        if hdc.is_null() {
            return None;
        }
        let mut header = DibHeader::new();
        let probed = GetDIBits(
            hdc,
            color,
            0,
            0,
            core::ptr::null_mut(),
            header.bytes.as_mut_ptr() as *mut BITMAPINFO,
            DIB_RGB_COLORS,
        );
        if probed == 0 {
            DeleteDC(hdc);
            return None;
        }
        let width = i32::from_le_bytes(header.bytes[4..8].try_into().unwrap_or_default());
        let height = i32::from_le_bytes(header.bytes[8..12].try_into().unwrap_or_default()).abs();
        let result =
            read_32bpp(hdc, color, header.bytes.as_mut_ptr() as *mut BITMAPINFO, width, height);
        DeleteDC(hdc);
        result
    }
}

unsafe fn read_32bpp(
    hdc: *mut core::ffi::c_void,
    color: *mut core::ffi::c_void,
    dib: *mut BITMAPINFO,
    width: i32,
    height: i32,
) -> Option<(Vec<u8>, (i32, i32))> {
    unsafe {
        if width <= 0 || height <= 0 || width > 512 || height > 512 {
            return None;
        }
        let row = width as usize * 4;
        let mut pixels = vec![0u8; row * height as usize];
        let copied = GetDIBits(
            hdc,
            color,
            0,
            height as u32,
            pixels.as_mut_ptr() as *mut core::ffi::c_void,
            dib,
            DIB_RGB_COLORS,
        );
        if copied == 0 {
            return None;
        }
        if pixels.iter().skip(3).step_by(4).all(|a| *a == 0) {
            for alpha in pixels.iter_mut().skip(3).step_by(4) {
                *alpha = 255;
            }
        }
        Some((pixels, (width, height)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_names_are_sanitized_and_lowercased() {
        assert_eq!(icon_cache_file_name("Sublime_TEXT.EXE"), "sublime_text.exe");
        assert_eq!(icon_cache_file_name("we\\ird/name!"), "we_ird_name_");
        assert_eq!(icon_cache_file_name(""), "");
        let long = "a".repeat(120);
        assert_eq!(icon_cache_file_name(&long), "a".repeat(80));
    }

    #[test]
    fn bmp_layout_is_v4_style_bitfields_with_live_masks() {
        let bgra = [0xa1u8, 0xb2, 0xc3, 0xff];
        let bmp = bmp_from_bgra(&bgra, 1, 1).unwrap();
        assert_eq!(&bmp[0..2], b"BM");
        assert_eq!(u32::from_le_bytes(bmp[2..6].try_into().unwrap()), 142);
        assert_eq!(u32::from_le_bytes(bmp[10..14].try_into().unwrap()), 138);
        assert_eq!(
            u32::from_le_bytes(bmp[14..18].try_into().unwrap()),
            DIB_HEADER_V5
        );
        assert_eq!(
            u32::from_le_bytes(bmp[54..58].try_into().unwrap()),
            MASK_RED
        );
        assert_eq!(
            u32::from_le_bytes(bmp[58..62].try_into().unwrap()),
            MASK_GREEN
        );
        assert_eq!(
            u32::from_le_bytes(bmp[62..66].try_into().unwrap()),
            MASK_BLUE
        );
        assert_eq!(
            u32::from_le_bytes(bmp[66..70].try_into().unwrap()),
            MASK_ALPHA
        );
        assert_eq!(&bmp[138..142], &bgra[..]);
        assert_eq!(bmp.len(), 142);
    }

    #[test]
    fn bmp_rejects_bad_dimensions_and_short_data() {
        assert!(bmp_from_bgra(&[], 1, 1).is_none());
        assert!(bmp_from_bgra(&[0u8; 3], 1, 1).is_none());
        assert!(bmp_from_bgra(&[0u8; 7], 2, 1).is_none());
        assert!(bmp_from_bgra(&[0u8; 8], 2, 1).is_some());
        assert!(bmp_from_bgra(&[0u8; 8], 0, 1).is_none());
        assert!(bmp_from_bgra(&[0u8; 8], 1, 0).is_none());
        assert!(bmp_from_bgra(&[0u8; 400], 100, 100).is_none());
        assert!(bmp_from_bgra(&[0u8; 40000], 100, 100).is_some());
    }

    #[test]
    fn cached_icon_path_resolves_only_existing_files() {
        let dir = std::env::temp_dir().join("trigr-icon-cache-test");
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        assert!(cached_icon_path(&dir, "app.exe").is_none());
        std::fs::write(dir.join("app.exe.bmp"), b"stub").unwrap();
        assert_eq!(
            cached_icon_path(&dir, "APP.EXE").unwrap(),
            dir.join("app.exe.bmp")
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}
