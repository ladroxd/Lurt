//! The icon Windows shows for a file, as a PNG the UI can draw in the downloads list.

use std::io::Write as _;

use base64::Engine as _;
use windows::{
    Win32::{
        Graphics::Gdi::{BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits, HBITMAP, ReleaseDC},
        Storage::FileSystem::FILE_ATTRIBUTE_NORMAL,
        UI::{
            Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_USEFILEATTRIBUTES, SHGetFileInfoW},
            WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO},
        },
    },
    core::HSTRING,
};

/// A `data:` URL of the icon for `path`. A file that isn't there (yet) gets its type's icon.
pub fn data_url(path: &str) -> Option<String> {
    let mut flags = SHGFI_ICON | SHGFI_LARGEICON;
    if !std::path::Path::new(path).exists() {
        flags |= SHGFI_USEFILEATTRIBUTES;
    }
    let mut info = SHFILEINFOW::default();
    let found = unsafe {
        SHGetFileInfoW(&HSTRING::from(path), FILE_ATTRIBUTE_NORMAL, Some(&mut info), size_of::<SHFILEINFOW>() as u32, flags)
    };
    if found == 0 || info.hIcon.is_invalid() {
        return None;
    }
    let pixels = pixels(info.hIcon);
    let _ = unsafe { DestroyIcon(info.hIcon) };
    let (w, h, rgba) = pixels?;
    Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png(w, h, &rgba)?)))
}

/// The icon's size and RGBA pixels, top row first.
fn pixels(icon: HICON) -> Option<(u32, u32, Vec<u8>)> {
    let mut parts = ICONINFO::default();
    unsafe { GetIconInfo(icon, &mut parts) }.ok()?;
    let color = read_bitmap(parts.hbmColor);
    let mask = read_bitmap(parts.hbmMask);
    unsafe {
        let _ = DeleteObject(parts.hbmColor.into());
        let _ = DeleteObject(parts.hbmMask.into());
    }
    let (w, h, mut px) = color?;
    // Old icons have no alpha channel: their mask (white = see-through) says what shows.
    let opaque = px.chunks_exact(4).all(|p| p[3] == 0);
    for (i, p) in px.chunks_exact_mut(4).enumerate() {
        p.swap(0, 2); // BGRA to RGBA
        if opaque {
            let hidden = mask.as_ref().and_then(|m| m.2.get(i * 4)).is_some_and(|&v| v != 0);
            p[3] = if hidden { 0 } else { 255 };
        }
    }
    Some((w, h, px))
}

/// A bitmap as 32-bit BGRA, top row first.
fn read_bitmap(bitmap: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    if bitmap.is_invalid() {
        return None;
    }
    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, ..Default::default() },
        ..Default::default()
    };
    unsafe {
        let dc = GetDC(None);
        // The first call only fills in the size.
        let sized = GetDIBits(dc, bitmap, 0, 0, None, &mut bmi, DIB_RGB_COLORS) != 0;
        let (w, h) = (bmi.bmiHeader.biWidth, bmi.bmiHeader.biHeight.abs());
        let mut px = Vec::new();
        let mut read = false;
        if sized && (1..=256).contains(&w) && (1..=256).contains(&h) {
            px = vec![0u8; (w * h * 4) as usize];
            bmi.bmiHeader.biHeight = -h;
            bmi.bmiHeader.biBitCount = 32;
            bmi.bmiHeader.biCompression = BI_RGB.0;
            read = GetDIBits(dc, bitmap, 0, h as u32, Some(px.as_mut_ptr().cast()), &mut bmi, DIB_RGB_COLORS) != 0;
        }
        ReleaseDC(None, dc);
        read.then_some((w as u32, h as u32, px))
    }
}

/// `rgba` (top row first) as a PNG file.
fn png(w: u32, h: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    let mut data = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    for row in rgba.chunks_exact(w as usize * 4) {
        data.write_all(&[0]).ok()?; // no filter
        data.write_all(row).ok()?;
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8; 4], body: &[u8]| {
        out.extend_from_slice(&(body.len() as u32).to_be_bytes());
        let mut crc = flate2::Crc::new();
        crc.update(kind);
        crc.update(body);
        out.extend_from_slice(kind);
        out.extend_from_slice(body);
        out.extend_from_slice(&crc.sum().to_be_bytes());
    };
    let mut header = [w.to_be_bytes(), h.to_be_bytes()].concat();
    header.extend_from_slice(&[8, 6, 0, 0, 0]); // 8 bits per channel, RGBA
    chunk(b"IHDR", &header);
    chunk(b"IDAT", &data.finish().ok()?);
    chunk(b"IEND", &[]);
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn draws_type_and_program_icons() {
        // A file that doesn't exist, and a real program with its own icon.
        for path in [r"C:\nowhere\archive.zip".to_string(), std::env::current_exe().unwrap().to_string_lossy().into_owned()] {
            let url = super::data_url(&path).expect("an icon");
            assert!(url.starts_with("data:image/png;base64,iVBOR"), "{path}");
        }
    }
}
