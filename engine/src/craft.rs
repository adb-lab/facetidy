//! Helpers for the editors of the People page (which are written in Blood).
//! Blood has no JPEG reader or writer, so this side only turns a photo file into plain pixels
//! and plain pixels back into a JPEG file. All editing happens in the Blood app.
use anyhow::{bail, Context, Result};
use std::io::{Read, Write};

const MAGIC: &[u8; 8] = b"FGRAW001";

/// Write the pixels of `photo` (turned upright) to `out`: 8 letters, then width, height,
/// full width, full height (4 bytes each, low byte first), then red-green-blue bytes row by row.
/// `max_edge` > 0 makes a smaller copy whose long side is at most that many pixels.
pub fn pixels(photo: &str, out: &str, max_edge: usize) -> Result<()> {
    let img = crate::scan::load_photo(photo)?;
    let (fw, fh) = (img.width(), img.height());
    let long = fw.max(fh) as usize;
    let img = if max_edge > 0 && long > max_edge {
        let k = max_edge as f64 / long as f64;
        let (w, h) = (((fw as f64 * k).round() as u32).max(1), ((fh as f64 * k).round() as u32).max(1));
        image::imageops::resize(&img, w, h, image::imageops::FilterType::CatmullRom)
    } else {
        img
    };
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).with_context(|| format!("cannot write {out}"))?);
    f.write_all(MAGIC)?;
    for v in [img.width(), img.height(), fw, fh] {
        f.write_all(&v.to_le_bytes())?;
    }
    f.write_all(img.as_raw())?;
    f.flush()?;
    println!("{} {} {} {}", img.width(), img.height(), fw, fh);
    Ok(())
}

/// The photo (turned upright) as a JPEG, for the page: most browsers cannot show a HEIC file.
pub fn jpeg(photo: &str) -> Result<Vec<u8>> {
    let img = crate::scan::load_photo(photo)?;
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92).encode_image(&img)?;
    Ok(out)
}

/// The facts stored inside the original photo (date taken, camera), made fit for the edited copy:
/// the "which way is up" note is reset because the pixels are upright already, and the small
/// preview picture is unhooked because it would still show the photo before editing.
fn carried_exif(from: &str) -> Option<Vec<u8>> {
    use image::ImageDecoder;
    let (file, heic) = crate::scan::open_photo(from).ok()?;
    let mut exif = if heic {
        heifer::read_metadata_reader(file).ok()?.exif?
    } else {
        image::ImageReader::new(file).with_guessed_format().ok()?.into_decoder().ok()?.exif_metadata().ok()??
    };
    let _ = image::metadata::Orientation::remove_from_exif_chunk(&mut exif);
    if exif.len() < 14 {
        return None;
    }
    let le = match &exif[0..2] {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    let u16_at = |b: &[u8], at: usize| if le { u16::from_le_bytes([b[at], b[at + 1]]) } else { u16::from_be_bytes([b[at], b[at + 1]]) };
    let u32_at = |b: &[u8], at: usize| {
        let v = [b[at], b[at + 1], b[at + 2], b[at + 3]];
        if le { u32::from_le_bytes(v) } else { u32::from_be_bytes(v) }
    };
    let first = u32_at(&exif, 4) as usize;
    if first + 2 > exif.len() {
        return None;
    }
    let next = first + 2 + 12 * u16_at(&exif, first) as usize;
    if next + 4 > exif.len() {
        return None;
    }
    exif[next..next + 4].fill(0);
    Some(exif)
}

/// Turn a pixel file written by the Blood app into a new JPEG. Never replaces a file that is there.
pub fn encode(raw: &str, out: &str, quality: u8, exif_from: Option<&str>) -> Result<()> {
    use image::ImageEncoder;
    let mut bytes = Vec::new();
    std::fs::File::open(raw).with_context(|| format!("cannot read {raw}"))?.read_to_end(&mut bytes)?;
    if bytes.len() < 24 || &bytes[0..8] != MAGIC {
        bail!("{raw} is not a pixel file");
    }
    let n = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    let (w, h) = (n(8), n(12));
    if w == 0 || h == 0 || bytes.len() as u64 != 24 + w as u64 * h as u64 * 3 {
        bail!("{raw} is damaged");
    }
    let file = std::fs::OpenOptions::new().write(true).create_new(true).open(crate::scan::long_path(out)).with_context(|| format!("cannot make {out}"))?;
    let mut f = std::io::BufWriter::new(file);
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut f, quality.clamp(40, 100));
    if let Some(exif) = exif_from.and_then(carried_exif) {
        let _ = enc.set_exif_metadata(exif);
    }
    let done = enc.write_image(&bytes[24..], w, h, image::ExtendedColorType::Rgb8);
    drop(f);
    if let Err(e) = done {
        let _ = std::fs::remove_file(crate::scan::long_path(out));
        bail!("could not write the picture: {e}");
    }
    println!("{w} {h}");
    Ok(())
}
