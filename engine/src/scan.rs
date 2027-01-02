//! Walk the folders, find the faces in every photo, and append the results to the data folder.
//! Photos are only ever opened for reading.

use crate::engine::{Det, Engine};
use crate::store::{self, FaceRec, PhotoRec};
use anyhow::{bail, Context, Result};
use image::{DynamicImage, ImageDecoder, ImageReader, RgbImage};
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

const EXTS: [&str; 10] = ["jpg", "jpeg", "png", "bmp", "gif", "webp", "tif", "tiff", "heic", "heif"];
const SKIP_DIRS: [&str; 18] = [
    "$recycle.bin",
    "system volume information",
    ".thumbnails",
    ".dtrash",
    ".trash",
    // Windows and program folders, which hold graphics but no personal photos
    "windows",
    "program files",
    "program files (x86)",
    "programdata",
    "appdata",
    "node_modules",
    ".git",
    ".cargo",
    ".rustup",
    "site-packages",
    "__pycache__",
    ".venv",
    "venv",
];
/// Files that exist only in the cloud (OneDrive "online-only"): reading them would download them.
const CLOUD_ONLY: u32 = 0x0040_0000 | 0x0004_0000 | 0x0000_1000;
pub const MIN_SCORE: f32 = 0.80;
/// Faces smaller than this (shorter side, photo pixels) are too small to tell people apart.
pub const MIN_FACE: f32 = 40.0;
const MIN_PHOTO_SIDE: u32 = 200;
const THUMB: u32 = 128;
/// Pictures with more pixels than this are skipped (a damaged file can claim absurd sizes).
const MAX_PIXELS: u64 = 120_000_000;
/// The scanner stops itself if it ever holds more memory than this.
const MEMORY_LIMIT: u64 = 6 << 30;

/// Windows needs the \\?\ prefix for paths longer than 260 characters.
pub fn long_path(p: &str) -> PathBuf {
    if p.len() > 2 && p.as_bytes()[1] == b':' && !p.starts_with(r"\\?\") {
        PathBuf::from(format!(r"\\?\{}", p.replace('/', r"\")))
    } else {
        PathBuf::from(p)
    }
}

fn display_path(p: &Path) -> String {
    let s = p.to_string_lossy().to_string();
    s.strip_prefix(r"\\?\").map(|x| x.to_string()).unwrap_or(s)
}

pub fn collect_files(roots: &[String]) -> Vec<String> {
    collect_files_with(roots, &EXTS)
}

/// Every file below the folders whose ending is one of `exts`.
pub fn collect_files_with(roots: &[String], exts: &[&str]) -> Vec<String> {
    use std::os::windows::fs::MetadataExt;
    let mut out = Vec::new();
    let mut cloud_only = 0usize;
    let mut stack: Vec<PathBuf> = roots.iter().map(|r| long_path(r)).collect();
    while let Some(dir) = stack.pop() {
        let rd = match std::fs::read_dir(&dir) {
            Ok(r) => r,
            Err(_) => continue,
        };
        for e in rd.flatten() {
            let path = e.path();
            let name = e.file_name().to_string_lossy().to_lowercase();
            let ft = match e.file_type() {
                Ok(t) => t,
                Err(_) => continue,
            };
            if ft.is_dir() {
                // folders starting with a dot are settings and caches of programs
                if !SKIP_DIRS.contains(&name.as_str()) && !name.starts_with('.') {
                    stack.push(path);
                }
            } else if ft.is_file() {
                if let Some(ext) = path.extension().and_then(|x| x.to_str()) {
                    if exts.contains(&ext.to_lowercase().as_str()) {
                        if e.metadata().map(|m| m.file_attributes() & CLOUD_ONLY != 0).unwrap_or(false) {
                            cloud_only += 1;
                        } else {
                            out.push(display_path(&path));
                        }
                    }
                }
            }
        }
    }
    if cloud_only > 0 {
        println!("{cloud_only} files are online-only (not downloaded to this PC) and were left alone");
    }
    out.sort();
    out
}

/// Opens a photo and tells whether it is a HEIC, whatever its name says: phones and chat programs
/// also hand out HEIC files called .jpg, and JPEG files called .heic.
pub fn open_photo(path: &str) -> Result<(BufReader<File>, bool)> {
    use heifer::FileTypeResult::{MayBe, Supported};
    let mut file = BufReader::new(File::open(long_path(path))?);
    let heic = matches!(heifer::check_file_type(file.fill_buf()?), Supported | MayBe);
    Ok((file, heic))
}

/// The pixels are upright already: a HEIC file holds the turn itself, and its "which way is up"
/// note only repeats it. The colours (Display P3 on iPhones) are turned into sRGB.
fn load_heic(file: BufReader<File>) -> Result<RgbImage> {
    // one thread, because the photos themselves are read in parallel
    let options = heifer::Options::new().with_max_threads(1).with_max_pixels(MAX_PIXELS).with_fallback_to_coded_color(true);
    let img = heifer::decode_reader_srgb_rgba8(file, &options)?;
    let rgb = img.data.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    RgbImage::from_raw(img.width, img.height, rgb).context("the picture has an unexpected size")
}

pub fn load_photo(path: &str) -> Result<RgbImage> {
    let (file, heic) = open_photo(path)?;
    if heic {
        return load_heic(file);
    }
    let mut reader = ImageReader::new(file).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(30_000);
    limits.max_image_height = Some(30_000);
    limits.max_alloc = Some(1 << 30);
    reader.limits(limits);
    let mut dec = reader.into_decoder()?;
    let (w, h) = dec.dimensions();
    if w as u64 * h as u64 > MAX_PIXELS || dec.total_bytes() > MAX_PIXELS * 4 {
        bail!("picture too large to scan: {w}x{h}");
    }
    let orientation = dec.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(dec)?;
    img.apply_orientation(orientation);
    Ok(img.into_rgb8())
}

pub fn face_thumb(img: &RgbImage, d: &Det) -> Vec<u8> {
    let side = (d.w.max(d.h) * 1.5).max(8.0);
    let cx = d.x + d.w / 2.0;
    let cy = d.y + d.h / 2.0;
    let (iw, ih) = (img.width() as f32, img.height() as f32);
    let x0 = (cx - side / 2.0).clamp(0.0, (iw - 1.0).max(0.0));
    let y0 = (cy - side / 2.0).clamp(0.0, (ih - 1.0).max(0.0));
    let x1 = (cx + side / 2.0).clamp(x0 + 1.0, iw);
    let y1 = (cy + side / 2.0).clamp(y0 + 1.0, ih);
    let crop = image::imageops::crop_imm(img, x0 as u32, y0 as u32, ((x1 - x0) as u32).max(1), ((y1 - y0) as u32).max(1)).to_image();
    let small = if crop.width() > THUMB || crop.height() > THUMB {
        image::imageops::thumbnail(&crop, THUMB, THUMB)
    } else {
        crop
    };
    let mut buf = Vec::new();
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 82);
    let _ = enc.encode_image(&small);
    buf
}

pub struct Out {
    pub rec: PhotoRec,
    pub thumbs: Vec<Vec<u8>>,
}

pub fn blank_record(path: &str) -> PhotoRec {
    let meta = std::fs::metadata(long_path(path)).ok();
    let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
    let mtime = meta
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    PhotoRec { p: path.to_string(), m: mtime, s: size, w: 0, h: 0, f: vec![], err: None, v: None }
}

type InFlight = Arc<Mutex<HashSet<String>>>;

fn process(engine: &Engine, path: &str, inflight: &InFlight) -> Out {
    inflight.lock().unwrap().insert(path.to_string());
    let mut rec = blank_record(path);
    let mut thumbs = Vec::new();
    let work = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<()> {
        let img = load_photo(path)?;
        rec.w = img.width();
        rec.h = img.height();
        if img.width().min(img.height()) < MIN_PHOTO_SIDE {
            return Ok(());
        }
        for d in engine.detect(&img, MIN_SCORE)? {
            if d.w.min(d.h) < MIN_FACE {
                continue;
            }
            let e = engine.embed(&img, &d)?;
            thumbs.push(face_thumb(&img, &d));
            rec.f.push(FaceRec { b: [d.x, d.y, d.w, d.h], sc: d.score, e, t: [0, 0], n: None, ts: None });
        }
        Ok(())
    }));
    match work {
        Ok(Ok(())) => {}
        Ok(Err(e)) => rec.err = Some(format!("{e:#}").chars().take(200).collect()),
        Err(_) => rec.err = Some("the image decoder crashed on this file".into()),
    }
    if rec.err.is_some() {
        rec.f.clear();
        thumbs.clear();
    }
    inflight.lock().unwrap().remove(path);
    Out { rec, thumbs }
}

/// Appends results to faces.jsonl and thumbs.bin.
pub struct Sink {
    thumbs: BufWriter<File>,
    lines: BufWriter<File>,
    off: u64,
}

impl Sink {
    pub fn open(data: &Path) -> Result<Sink> {
        let tp = store::thumbs_path(data);
        let thumbs = BufWriter::new(OpenOptions::new().create(true).append(true).open(&tp)?);
        let off = std::fs::metadata(&tp).map(|m| m.len()).unwrap_or(0);
        let lines = BufWriter::new(OpenOptions::new().create(true).append(true).open(store::faces_path(data))?);
        Ok(Sink { thumbs, lines, off })
    }

    pub fn put(&mut self, mut out: Out) -> Result<()> {
        for (f, t) in out.rec.f.iter_mut().zip(out.thumbs.iter()) {
            self.thumbs.write_all(t)?;
            f.t = [self.off, t.len() as u64];
            self.off += t.len() as u64;
        }
        // The face pictures go to disk before the line that points at them.
        self.thumbs.flush()?;
        serde_json::to_writer(&mut self.lines, &out.rec)?;
        self.lines.write_all(b"\n")?;
        self.lines.flush()?;
        Ok(())
    }
}

#[repr(C)]
struct ProcessMemory {
    cb: u32,
    page_faults: u32,
    peak_working_set: usize,
    working_set: usize,
    quota_peak_paged: usize,
    quota_paged: usize,
    quota_peak_nonpaged: usize,
    quota_nonpaged: usize,
    pagefile: usize,
    peak_pagefile: usize,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> isize;
    fn K32GetProcessMemoryInfo(process: isize, info: *mut ProcessMemory, cb: u32) -> i32;
}

/// Memory this program has asked Windows for, in bytes.
fn memory_in_use() -> u64 {
    let mut pm: ProcessMemory = unsafe { std::mem::zeroed() };
    pm.cb = std::mem::size_of::<ProcessMemory>() as u32;
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pm, pm.cb) };
    if ok != 0 {
        pm.pagefile as u64
    } else {
        0
    }
}

fn dump_inflight(data: &Path, inflight: &InFlight) {
    if let Ok(set) = inflight.try_lock() {
        let text: String = set.iter().map(|p| format!("{p}\n")).collect();
        let _ = std::fs::write(data.join("inflight.txt"), text);
    }
}

/// If a photo makes memory run away, stop cleanly and leave a note of what was being read,
/// so the next start can find the file responsible and skip it.
fn start_memory_guard(data: PathBuf, inflight: InFlight) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(300));
        let used = memory_in_use();
        if used > MEMORY_LIMIT {
            dump_inflight(&data, &inflight);
            eprintln!("stopped: memory use reached {} MB; the photos being read are noted in inflight.txt", used >> 20);
            std::process::exit(3);
        }
    });
}

/// After a run that stopped badly: read the photos it was working on one at a time, and mark
/// the one that stops the scanner again as unreadable.
fn recover(data: &Path, engine: &Engine, inflight: &InFlight) -> Result<()> {
    let current = data.join("current.txt");
    let noted = data.join("inflight.txt");
    if let Ok(p) = std::fs::read_to_string(&current) {
        let p = p.trim().to_string();
        if !p.is_empty() {
            let mut rec = blank_record(&p);
            rec.err = Some("this file made the scanner run out of memory or crash; skipped".into());
            Sink::open(data)?.put(Out { rec, thumbs: vec![] })?;
            println!("Skipping a file that stopped the scanner: {p}");
        }
        let _ = std::fs::remove_file(&current);
    }
    let Ok(text) = std::fs::read_to_string(&noted) else { return Ok(()) };
    let seen = store::load(data)?.seen;
    let suspects: Vec<String> = text.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !seen.contains_key(l)).collect();
    if !suspects.is_empty() {
        println!("Checking {} photos from the run that stopped, one at a time...", suspects.len());
    }
    let mut sink = Sink::open(data)?;
    for p in suspects {
        std::fs::write(&current, &p)?;
        let out = process(engine, &p, inflight);
        sink.put(out)?;
        let _ = std::fs::remove_file(&current);
    }
    let _ = std::fs::remove_file(&noted);
    Ok(())
}

/// Tell the People page where a scan is before the first file is done.
pub fn note_stage(data: &Path, kind: &str, stage: &str, total: usize) {
    let _ = std::fs::write(data.join("progress.json"), format!("{{\"kind\":\"{kind}\",\"stage\":\"{stage}\",\"done\":0,\"total\":{total},\"faces\":0,\"errors\":0,\"eta_s\":0}}"));
}

/// The People page asks a running scan to stop by leaving this file in the data folder.
pub fn stop_asked(data: &Path) -> bool {
    data.join("scan.stop").exists()
}

/// Returns how many photos were scanned, how many faces were found and how many photos could not be read.
pub fn scan(roots: &[String], data: &Path, models: &Path, threads: usize, limit: usize) -> Result<(usize, usize, usize)> {
    std::fs::create_dir_all(data)?;
    let engine = Engine::load(models)?;
    let inflight: InFlight = Arc::new(Mutex::new(HashSet::new()));
    start_memory_guard(data.to_path_buf(), inflight.clone());
    recover(data, &engine, &inflight)?;

    println!("Listing photos...");
    note_stage(data, "photo", "listing", 0);
    let files = collect_files(roots);
    let db = store::load(data)?;
    let mut todo: Vec<String> = files
        .iter()
        .filter(|p| {
            // Photos already scanned and unchanged are skipped, so a scan can be stopped and resumed.
            match (db.seen.get(*p), std::fs::metadata(long_path(p))) {
                (Some(&(_, s)), Ok(md)) => md.len() != s,
                _ => true,
            }
        })
        .cloned()
        .collect();
    let already = files.len() - todo.len();
    if limit > 0 && todo.len() > limit {
        todo.truncate(limit);
    }
    println!("{} photos found, {} already scanned, {} to do", files.len(), already, todo.len());
    drop(db);
    note_stage(data, "photo", if todo.is_empty() { "nothing new" } else { "starting" }, todo.len());
    if todo.is_empty() {
        return Ok((0, 0, 0));
    }
    let total = todo.len();
    let (tx, rx) = mpsc::sync_channel::<Out>(64);
    let data_dir = data.to_path_buf();
    let noted = inflight.clone();
    let writer = std::thread::spawn(move || -> Result<(usize, usize, usize)> {
        let mut sink = Sink::open(&data_dir)?;
        let start = Instant::now();
        let (mut n, mut faces, mut errors) = (0usize, 0usize, 0usize);
        let mut last = Instant::now();
        for out in rx {
            faces += out.rec.f.len();
            if out.rec.err.is_some() {
                errors += 1;
            }
            sink.put(out)?;
            n += 1;
            if last.elapsed().as_secs() >= 2 || n == total {
                last = Instant::now();
                let rate = n as f64 / start.elapsed().as_secs_f64().max(0.001);
                let eta = ((total - n) as f64 / rate.max(0.001)) as u64;
                println!(
                    "[{n}/{total}] faces {faces}  errors {errors}  {rate:.1} photos/s  memory {} MB  about {:02}:{:02}:{:02} left",
                    memory_in_use() >> 20,
                    eta / 3600,
                    eta / 60 % 60,
                    eta % 60
                );
                let _ = std::fs::write(
                    data_dir.join("progress.json"),
                    format!("{{\"kind\":\"photo\",\"done\":{n},\"total\":{total},\"faces\":{faces},\"errors\":{errors},\"rate\":{rate:.2},\"eta_s\":{eta}}}"),
                );
                dump_inflight(&data_dir, &noted);
            }
        }
        Ok((n, faces, errors))
    });
    // Plain worker threads, each taking the next photo in order. (A rayon pool must not be used
    // here: while one photo waits for the face model, rayon would start further photos on the
    // same thread and pile them up in memory.)
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            let tx = tx.clone();
            let (next, todo, engine, inflight) = (&next, &todo, &engine, &inflight);
            s.spawn(move || loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= todo.len() || stop_asked(data) {
                    break;
                }
                if tx.send(process(engine, &todo[i], inflight)).is_err() {
                    break;
                }
            });
        }
        drop(tx);
    });
    let (n, faces, errors) = writer.join().map_err(|_| anyhow::anyhow!("the writer stopped unexpectedly"))??;
    let _ = std::fs::remove_file(data.join("inflight.txt"));
    println!("Done: {n} photos scanned, {faces} faces found, {errors} photos could not be read.");
    Ok((n, faces, errors))
}
