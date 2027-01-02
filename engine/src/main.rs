//! facetidy-engine: find the faces in a photo library and group them by person.
//!
//!   facetidy-engine scan <folder> [<folder>...]   find faces (can be stopped and resumed)
//!   facetidy-engine scan-video <folder>...        find the people in videos (needs ffmpeg)
//!   facetidy-engine group                         put the faces into groups, one per person
//!   facetidy-engine serve                         open the People page at http://127.0.0.1:8765
//!   facetidy-engine stats                         numbers only
//!   facetidy-engine arrange <folder> [--dry]      move photos into <folder>\<Name>\ per named person
//!   facetidy-engine unarrange <list>              put the photos of one arrange run back
//!   facetidy-engine relink <list>                 save the new places if arrange was cut short
//!
//! Options: --data <dir>  --models <dir>  --threads <n>  --limit <n>  --threshold <0..1>
//!          --merge <0..1>  --port <n>

mod arrange;
mod cluster;
mod craft;
mod delete;
mod engine;
mod scan;
mod server;
mod store;
mod video;

use anyhow::{bail, Result};
use std::path::PathBuf;

struct Opts {
    positional: Vec<String>,
    data: PathBuf,
    models: PathBuf,
    threads: usize,
    limit: usize,
    threshold: f32,
    merge: f32,
    port: u16,
    dry: bool,
    ffmpeg: String,
    photos: bool,
    videos: bool,
}

/// ffmpeg next to this program (or in its tools folder) is used before one found on the PATH.
fn find_ffmpeg(exe_dir: &std::path::Path) -> String {
    for p in [exe_dir.join("ffmpeg.exe"), exe_dir.join("tools").join("ffmpeg.exe")] {
        if p.is_file() {
            return p.to_string_lossy().into_owned();
        }
    }
    "ffmpeg".to_string()
}

/// What the People page shows when a scan started from it has ended.
fn note_end(data: &std::path::Path, stage: &str, photos: (usize, usize, usize), videos: (usize, usize, usize), note: &str) {
    let note = note.replace('\\', "/").replace('"', "'");
    let _ = std::fs::write(
        data.join("progress.json"),
        format!(
            "{{\"kind\":\"all\",\"stage\":\"{stage}\",\"photos\":{},\"photo_faces\":{},\"photo_errors\":{},\"videos\":{},\"video_faces\":{},\"video_errors\":{},\"note\":\"{note}\"}}",
            photos.0, photos.1, photos.2, videos.0, videos.1, videos.2
        ),
    );
}

fn parse(args: &[String]) -> Result<Opts> {
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_else(|| PathBuf::from("."));
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let mut o = Opts {
        positional: vec![],
        data: exe_dir.join("data"),
        models: exe_dir.join("models"),
        threads: cores.saturating_sub(2).max(1),
        limit: 0,
        threshold: 0.60,
        merge: 0.35,
        port: 8765,
        dry: false,
        ffmpeg: find_ffmpeg(&exe_dir),
        photos: true,
        videos: true,
    };
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let mut val = || -> Result<String> {
            i += 1;
            args.get(i).cloned().ok_or_else(|| anyhow::anyhow!("{a} needs a value"))
        };
        match a.as_str() {
            "--data" => o.data = PathBuf::from(val()?),
            "--models" => o.models = PathBuf::from(val()?),
            "--threads" => o.threads = val()?.parse()?,
            "--limit" => o.limit = val()?.parse()?,
            "--threshold" => o.threshold = val()?.parse()?,
            "--merge" => o.merge = val()?.parse()?,
            "--port" => o.port = val()?.parse()?,
            "--dry" => o.dry = true,
            "--no-photos" => o.photos = false,
            "--no-videos" => o.videos = false,
            "--ffmpeg" => o.ffmpeg = val()?,
            _ => o.positional.push(a.clone()),
        }
        i += 1;
    }
    Ok(o)
}

fn print_stats(db: &store::Db, people: &store::People) {
    let with_faces = {
        let mut seen = vec![false; db.photos.len()];
        for f in &db.faces {
            seen[f.photo as usize] = true;
        }
        seen.iter().filter(|&&s| s).count()
    };
    let mut sizes: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
    for &a in &people.assign {
        if a != 0 {
            *sizes.entry(a).or_insert(0) += 1;
        }
    }
    let mut v: Vec<usize> = sizes.values().cloned().collect();
    v.sort_unstable_by(|a, b| b.cmp(a));
    let grouped: usize = v.iter().sum();
    println!("photos scanned:      {}", db.photos.len());
    println!("photos with faces:   {with_faces}");
    println!("photos unreadable:   {}", db.errors);
    println!("faces:               {}", db.faces.len());
    println!("groups (people):     {}", v.len());
    println!("faces in a group:    {grouped}");
    println!("faces in no group:   {}", db.faces.len() - grouped);
    println!("named people:        {}", people.persons.values().filter(|p| !p.name.trim().is_empty()).count());
    println!("largest groups:      {:?}", &v[..v.len().min(15)]);
    for (lo, hi) in [(2usize, 2usize), (3, 5), (6, 20), (21, 100), (101, usize::MAX)] {
        let c = v.iter().filter(|&&s| s >= lo && s <= hi).count();
        let label = if hi == usize::MAX { format!("{lo}+") } else if lo == hi { format!("{lo}") } else { format!("{lo}-{hi}") };
        println!("  groups with {label:>6} faces: {c}");
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help").to_string();
    let o = parse(if args.is_empty() { &args } else { &args[1..] })?;
    match cmd.as_str() {
        "scan" => {
            if o.positional.is_empty() {
                bail!("give at least one folder to scan");
            }
            scan::scan(&o.positional, &o.data, &o.models, o.threads, o.limit)?;
        }
        "scan-all" => {
            // Photos first, then videos, in one go: this is what the Scan button of the People page starts.
            if o.positional.is_empty() {
                bail!("give at least one folder to scan");
            }
            std::fs::create_dir_all(&o.data)?;
            // This file is held open, unshared, for as long as the scan runs: the People page knows
            // the scan is alive while the file cannot be removed, and only one scan can hold it.
            let _lock = {
                use std::os::windows::fs::OpenOptionsExt;
                match std::fs::OpenOptions::new().write(true).create(true).truncate(true).share_mode(0).open(o.data.join("scan.lock")) {
                    Ok(f) => f,
                    Err(_) => bail!("a scan is already running"),
                }
            };
            let _ = std::fs::remove_file(o.data.join("scan.stop"));
            let mut photos = (0, 0, 0);
            let mut videos = (0, 0, 0);
            let mut note = String::new();
            let run = (|| -> Result<()> {
                if o.photos {
                    photos = scan::scan(&o.positional, &o.data, &o.models, o.threads, o.limit)?;
                }
                if o.videos && !scan::stop_asked(&o.data) {
                    if video::tools_work(&o.ffmpeg) {
                        videos = video::scan(&o.positional, &o.data, &o.models, (o.threads / 2).max(1), o.limit, &o.ffmpeg)?;
                    } else {
                        note = "Videos were skipped: FFmpeg is not installed on this PC.".to_string();
                        println!("{note}");
                    }
                }
                Ok(())
            })();
            let stopped = scan::stop_asked(&o.data);
            let _ = std::fs::remove_file(o.data.join("scan.stop"));
            match run {
                Ok(()) => note_end(&o.data, if stopped { "stopped" } else { "finished" }, photos, videos, &note),
                Err(e) => {
                    note_end(&o.data, "failed", photos, videos, &format!("{e}"));
                    return Err(e);
                }
            }
        }
        "pixels" => {
            // pixels <photo> <out file> [--limit <long side>]: the photo as plain pixels, for the editors
            if o.positional.len() < 2 {
                bail!("give the photo and the file to write");
            }
            craft::pixels(&o.positional[0], &o.positional[1], o.limit)?;
        }
        "jpeg" => {
            // jpeg <photo> <out file>: the photo as a JPEG, for the page to show a HEIC file
            if o.positional.len() < 2 {
                bail!("give the photo and the file to write");
            }
            std::fs::write(&o.positional[1], craft::jpeg(&o.positional[0])?)?;
        }
        "encode" => {
            // encode <pixel file> <new jpg> [<original photo, for its date and camera facts>]
            if o.positional.len() < 2 {
                bail!("give the pixel file and the picture to write");
            }
            craft::encode(&o.positional[0], &o.positional[1], 92, o.positional.get(2).map(|s| s.as_str()))?;
        }
        "ffmpeg-check" => {
            println!("{}", if video::tools_work(&o.ffmpeg) { "yes" } else { "no" });
        }
        "scan-video" => {
            if o.positional.is_empty() {
                bail!("give at least one folder to scan");
            }
            // each video also keeps an ffmpeg process busy, so fewer workers than for photos
            video::scan(&o.positional, &o.data, &o.models, (o.threads / 2).max(1), o.limit, &o.ffmpeg)?;
        }
        "group" => {
            let db = store::load(&o.data)?;
            let mut people = store::People::load(&o.data, db.faces.len())?;
            let t = std::time::Instant::now();
            let s = cluster::regroup(&db, &mut people, o.threshold, o.merge);
            people.save(&o.data)?;
            println!(
                "{} faces ({} regrouped) -> {} new groups, {} faces grouped, {} joined people you named, {} left alone; largest group {} ({:.1}s)",
                s.faces,
                s.free,
                s.groups,
                s.grouped,
                s.joined_named,
                s.ungrouped,
                s.largest,
                t.elapsed().as_secs_f32()
            );
            print_stats(&db, &people);
        }
        "stats" => {
            let db = store::load(&o.data)?;
            let people = store::People::load(&o.data, db.faces.len())?;
            print_stats(&db, &people);
            if o.positional.iter().any(|p| p == "hist") {
                println!("likeness of each face to its closest other face:");
                for (lo, c) in cluster::nearest_histogram(&db) {
                    println!("  {:.1}-{:.1}: {c}", lo, lo + 0.1);
                }
            }
        }
        "serve" => server::serve(o.data.clone(), o.port)?,
        "arrange" => {
            let root = o.positional.first().ok_or_else(|| anyhow::anyhow!("give the folder to sort into, for example G:\\People"))?;
            arrange::arrange(&o.data, root, o.dry, o.port)?;
        }
        "unarrange" | "relink" => {
            let list = PathBuf::from(o.positional.first().ok_or_else(|| anyhow::anyhow!("give the list of moves (moved-....tsv in the data folder)"))?);
            if cmd == "relink" {
                arrange::relink(&o.data, &list, o.port)?;
            } else {
                arrange::unarrange(&o.data, &list, o.port)?;
            }
        }
        "info" => {
            let e = engine::Engine::load(&o.models)?;
            print!("{}", e.describe());
        }
        "check" => {
            // Self-test on one photo: prints numbers only.
            let path = o.positional.first().ok_or_else(|| anyhow::anyhow!("give a photo"))?;
            let e = engine::Engine::load(&o.models)?;
            let img = scan::load_photo(path)?;
            let t = std::time::Instant::now();
            let dets = e.detect(&img, scan::MIN_SCORE)?;
            let t_det = t.elapsed();
            println!("{}x{} -> {} faces, detect {:.0} ms", img.width(), img.height(), dets.len(), t_det.as_secs_f64() * 1000.0);
            let mut embs = Vec::new();
            for d in &dets {
                let t = std::time::Instant::now();
                let aligned = engine::align(&img, &d.lm);
                let emb = e.embed_aligned(&aligned)?;
                // The same face mirrored should still look like the same person.
                let mut flipped = vec![0u8; aligned.len()];
                for y in 0..112 {
                    for x in 0..112 {
                        let (a, b) = ((y * 112 + x) * 3, (y * 112 + (111 - x)) * 3);
                        flipped[a..a + 3].copy_from_slice(&aligned[b..b + 3]);
                    }
                }
                let ef = e.embed_aligned(&flipped)?;
                println!(
                    "  face {:.0}x{:.0} score {:.2}  print {:.0} ms  likeness to own mirror image {:.2}",
                    d.w,
                    d.h,
                    d.score,
                    t.elapsed().as_secs_f64() * 500.0,
                    engine::dot(&emb, &ef)
                );
                embs.push(emb);
            }
            for i in 0..embs.len() {
                for j in i + 1..embs.len() {
                    println!("  likeness face {i} vs face {j}: {:.2}", engine::dot(&embs[i], &embs[j]));
                }
            }
        }
        _ => {
            println!("facetidy-engine scan <folder>... | scan-video <folder>... | group | serve | stats [hist] | info | check <photo>");
            println!("facetidy-engine arrange <folder> [--dry] | unarrange <list> | relink <list>");
            println!("options: --data <dir> --models <dir> --threads <n> --limit <n> --threshold <0..1> --merge <0..1> --port <n>");
        }
    }
    Ok(())
}
