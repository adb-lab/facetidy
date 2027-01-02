//! The People page: a small web server on this computer only (127.0.0.1).
//! It serves the page, the face pictures and the original photos, and saves the names you give.

use crate::cluster;
use crate::delete;
use crate::engine::{dot, EMB_DIM};
use crate::scan::long_path;
use crate::store::{self, Db, People};
use anyhow::{anyhow, Result};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

const PAGE: &str = include_str!("ui.html");

struct State {
    /// Changes only when photos are deleted. Always locked before `people`.
    db: RwLock<Db>,
    people: RwLock<People>,
    thumbs: Mutex<Option<File>>,
    data: PathBuf,
    port: u16,
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).unwrap()
}

fn send_json(rq: Request, v: Value) {
    let body = v.to_string();
    let _ = rq.respond(Response::from_string(body).with_header(header("Content-Type", "application/json; charset=utf-8")).with_header(header("Cache-Control", "no-store")));
}

fn send_error(rq: Request, code: u16, msg: &str) {
    let _ = rq.respond(Response::from_string(json!({ "error": msg }).to_string()).with_status_code(StatusCode(code)).with_header(header("Content-Type", "application/json")));
}

fn query(url: &str) -> (String, HashMap<String, String>) {
    let (path, q) = url.split_once('?').unwrap_or((url, ""));
    let mut m = HashMap::new();
    for kv in q.split('&') {
        if let Some((k, v)) = kv.split_once('=') {
            m.insert(k.to_string(), v.to_string());
        }
    }
    (path.to_string(), m)
}

/// Turn %20 and friends in a web address back into text.
fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() && s.is_char_boundary(i + 1) && s.is_char_boundary(i + 3) {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The places photos come from: each drive, and under it the top folders that hold at least 10 faces.
fn sources(st: &State) -> Value {
    let db = st.db.read().unwrap();
    let mut drives: Vec<String> = Vec::new();
    let mut folders: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut photo_done: HashSet<u32> = HashSet::new();
    for f in &db.faces {
        if !photo_done.insert(f.photo) {
            continue;
        }
        let path = &db.photos[f.photo as usize].path;
        let Some(cut) = path.find(['\\', '/']) else { continue };
        let drive = format!("{}\\", &path[..cut]);
        let top = format!("{}\\", delete::top_folder(path));
        if seen.insert(drive.to_lowercase()) {
            drives.push(drive.clone());
        }
        if !top.eq_ignore_ascii_case(&drive) && seen.insert(top.to_lowercase()) {
            folders.push(top);
        }
    }
    let count = |src: &str| {
        let mut photos = HashSet::new();
        let faces = db.faces.iter().filter(|f| delete::in_src(&db.photos[f.photo as usize].path, src)).inspect(|f| { photos.insert(f.photo); }).count();
        (faces, photos.len())
    };
    drives.sort_by_key(|d| d.to_lowercase());
    let mut out = Vec::new();
    for d in &drives {
        let (faces, photos) = count(d);
        out.push(json!({ "src": d, "label": d, "level": 0, "faces": faces, "photos": photos }));
        let mut inside: Vec<(usize, usize, &String)> = folders.iter().filter(|f| delete::in_src(f, d)).map(|f| { let (a, b) = count(f); (a, b, f) }).filter(|x| x.0 >= 10).collect();
        inside.sort_by(|a, b| b.0.cmp(&a.0));
        for (faces, photos, f) in inside {
            out.push(json!({ "src": f, "label": f.trim_end_matches('\\'), "level": 1, "faces": faces, "photos": photos }));
        }
    }
    json!({ "sources": out })
}

fn person_sizes(people: &People) -> HashMap<u32, Vec<u32>> {
    let mut m: HashMap<u32, Vec<u32>> = HashMap::new();
    for (i, &a) in people.assign.iter().enumerate() {
        m.entry(a).or_default().push(i as u32);
    }
    m
}

/// The clearest face of a group: big and confidently detected.
fn cover(db: &Db, faces: &[u32]) -> u32 {
    let mut best = faces[0];
    let mut best_q = -1.0f32;
    for &f in faces {
        let face = &db.faces[f as usize];
        let q = face.score * face.b[2].min(face.b[3]).min(400.0);
        if q > best_q {
            best_q = q;
            best = f;
        }
    }
    best
}

/// The clearest faces of a group, best first.
fn best_faces(db: &Db, faces: &[u32], n: usize) -> Vec<u32> {
    let mut v: Vec<(f32, u32)> = faces
        .iter()
        .map(|&f| {
            let face = &db.faces[f as usize];
            (face.score * face.b[2].min(face.b[3]).min(400.0), f)
        })
        .collect();
    v.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    v.into_iter().take(n).map(|(_, f)| f).collect()
}

fn sum_of(db: &Db, faces: &[u32]) -> Vec<f32> {
    let mut s = vec![0f32; EMB_DIM];
    for &f in faces {
        for (a, b) in s.iter_mut().zip(db.emb(f as usize)) {
            *a += *b;
        }
    }
    s
}

fn brief(db: &Db, people: &People, id: u32, faces: &[u32]) -> Value {
    let p = people.persons.get(&id);
    json!({
        "id": id,
        "name": p.map(|p| p.name.clone()).unwrap_or_default(),
        "count": faces.len(),
        "faces": best_faces(db, faces, 6),
    })
}

fn pair_key(a: u32, b: u32) -> [u32; 2] {
    [a.min(b), a.max(b)]
}

/// Pairs of groups whose faces look most alike on average: likely one person split in two.
fn suggest(st: &State, limit: usize, min_faces: usize) -> Value {
    let db = st.db.read().unwrap();
    let people = st.people.read().unwrap();
    let sizes = person_sizes(&people);
    let rejected: HashSet<[u32; 2]> = people.rejected.iter().copied().collect();
    let groups: Vec<(u32, &Vec<u32>, Vec<f32>)> = people
        .persons
        .iter()
        .filter(|(_, p)| !p.hidden)
        .filter_map(|(id, _)| sizes.get(id).filter(|f| f.len() >= min_faces).map(|f| (*id, f, sum_of(&db, f))))
        .collect();
    let mut pairs: Vec<(f32, usize, usize)> = Vec::new();
    for i in 0..groups.len() {
        for j in i + 1..groups.len() {
            let v = dot(&groups[i].2, &groups[j].2) / (groups[i].1.len() as f32 * groups[j].1.len() as f32);
            if v >= 0.20 && !rejected.contains(&pair_key(groups[i].0, groups[j].0)) {
                pairs.push((v, i, j));
            }
        }
    }
    pairs.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let total = pairs.len();
    let out: Vec<Value> = pairs
        .into_iter()
        .take(limit)
        .map(|(v, i, j)| {
            // the bigger (or named) group first: the other one is merged into it
            let (mut a, mut b) = (&groups[i], &groups[j]);
            let named = |g: &(u32, &Vec<u32>, Vec<f32>)| people.persons.get(&g.0).map(|p| !p.name.trim().is_empty()).unwrap_or(false);
            if (named(b) && !named(a)) || (named(a) == named(b) && b.1.len() > a.1.len()) {
                std::mem::swap(&mut a, &mut b);
            }
            json!({ "score": v, "a": brief(&db, &people, a.0, a.1), "b": brief(&db, &people, b.0, b.1) })
        })
        .collect();
    json!({ "pairs": out, "total": total })
}

/// The groups most like one person.
fn similar(st: &State, id: u32, limit: usize) -> Value {
    let db = st.db.read().unwrap();
    let people = st.people.read().unwrap();
    let sizes = person_sizes(&people);
    let Some(mine) = sizes.get(&id).filter(|_| id != 0) else { return json!({ "similar": [] }) };
    let my_sum = sum_of(&db, mine);
    let rejected: HashSet<[u32; 2]> = people.rejected.iter().copied().collect();
    let mut v: Vec<(f32, u32)> = people
        .persons
        .iter()
        .filter(|(oid, p)| **oid != id && !p.hidden && !rejected.contains(&pair_key(id, **oid)))
        .filter_map(|(oid, _)| {
            let f = sizes.get(oid)?;
            let s = dot(&my_sum, &sum_of(&db, f)) / (mine.len() as f32 * f.len() as f32);
            (s >= 0.20).then_some((s, *oid))
        })
        .collect();
    v.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let out: Vec<Value> = v
        .into_iter()
        .take(limit)
        .map(|(s, oid)| {
            let mut b = brief(&db, &people, oid, &sizes[&oid]);
            b["score"] = json!(s);
            b
        })
        .collect();
    json!({ "similar": out })
}

fn summary(st: &State) -> Value {
    let db = st.db.read().unwrap();
    let people = st.people.read().unwrap();
    let grouped = people.assign.iter().filter(|&&a| a != 0).count();
    let mut with_faces = HashSet::new();
    for f in &db.faces {
        with_faces.insert(f.photo);
    }
    json!({
        "photos": db.photos.len(),
        "photos_with_faces": with_faces.len(),
        "faces": db.faces.len(),
        "people": people.persons.len(),
        "named": people.persons.values().filter(|p| !p.name.trim().is_empty()).count(),
        "grouped": grouped,
        "ungrouped": db.faces.len() - grouped,
        "threshold": people.threshold,
        "gen": db.file_len,
    })
}

fn list_people(st: &State, src: &str) -> Value {
    let db = st.db.read().unwrap();
    let people = st.people.read().unwrap();
    let sizes = person_sizes(&people);
    let in_place = |db: &Db, f: u32| delete::in_src(&db.photos[db.faces[f as usize].photo as usize].path, src);
    let mut out = Vec::new();
    for (id, p) in &people.persons {
        let Some(all) = sizes.get(id) else { continue };
        // "count" and "photos" are for the place the page is filtered to; "total" is everywhere.
        let here: Vec<u32> = if src.is_empty() { all.clone() } else { all.iter().copied().filter(|&f| in_place(&db, f)).collect() };
        let photos: HashSet<u32> = here.iter().map(|&f| db.faces[f as usize].photo).collect();
        out.push(json!({
            "id": id, "name": p.name, "hidden": p.hidden, "count": here.len(), "total": all.len(), "photos": photos.len(),
            "cover": cover(&db, if here.is_empty() { all } else { &here }),
        }));
    }
    json!({ "people": out, "ungrouped": sizes.get(&0).map(|v| v.iter().filter(|&&f| in_place(&db, f)).count()).unwrap_or(0) })
}

fn person(st: &State, id: u32, offset: usize, limit: usize, src: &str) -> Value {
    let db = st.db.read().unwrap();
    let people = st.people.read().unwrap();
    let mut faces: Vec<u32> = people.assign.iter().enumerate().filter(|(_, &a)| a == id).map(|(i, _)| i as u32).collect();
    let everywhere = faces.len();
    faces.retain(|&f| delete::in_src(&db.photos[db.faces[f as usize].photo as usize].path, src));
    // Clearest faces first.
    faces.sort_by(|&a, &b| {
        let (fa, fb) = (&db.faces[a as usize], &db.faces[b as usize]);
        let (qa, qb) = (fa.score * fa.b[2].min(400.0), fb.score * fb.b[2].min(400.0));
        qb.partial_cmp(&qa).unwrap_or(std::cmp::Ordering::Equal)
    });
    let total = faces.len();
    let photos: HashSet<u32> = faces.iter().map(|&f| db.faces[f as usize].photo).collect();
    let page: Vec<Value> = faces.iter().skip(offset).take(limit).map(|&f| json!({ "id": f, "photo": db.faces[f as usize].photo })).collect();
    let p = people.persons.get(&id);
    json!({
        "id": id,
        "name": p.map(|p| p.name.clone()).unwrap_or_default(),
        "hidden": p.map(|p| p.hidden).unwrap_or(false),
        "count": total,
        "total": everywhere,
        "photos": photos.len(),
        "faces": page,
    })
}

fn body_json(rq: &mut Request) -> Result<Value> {
    let mut s = String::new();
    rq.as_reader().take(4 << 20).read_to_string(&mut s)?;
    Ok(serde_json::from_str(&s)?)
}

fn ids(v: &Value) -> Vec<u32> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_u64().map(|n| n as u32)).collect()).unwrap_or_default()
}

fn post(st: &State, path: &str, body: Value) -> Result<Value> {
    match path {
        "/api/rename" => {
            let id = body["id"].as_u64().ok_or_else(|| anyhow!("id missing"))? as u32;
            let name = body["name"].as_str().unwrap_or("").trim().to_string();
            let mut people = st.people.write().unwrap();
            if !people.persons.contains_key(&id) {
                return Err(anyhow!("no such person"));
            }
            // Giving a group the name of an existing person joins the two, as in Google Photos.
            let mut result = id;
            match people.find_by_name(&name) {
                Some(other) if other != id => {
                    people.merge(id, other);
                    result = other;
                }
                _ => {
                    let p = people.persons.get_mut(&id).unwrap();
                    p.name = name;
                    p.locked = true;
                }
            }
            people.save(&st.data)?;
            Ok(json!({ "id": result }))
        }
        "/api/merge" => {
            let list = ids(&body["ids"]);
            if list.len() < 2 {
                return Err(anyhow!("pick at least two people"));
            }
            let mut people = st.people.write().unwrap();
            // Keep the one that has a name, otherwise the first picked.
            let target = list.iter().copied().find(|id| people.persons.get(id).map(|p| !p.name.trim().is_empty()).unwrap_or(false)).unwrap_or(list[0]);
            for id in list {
                if id != target && people.persons.contains_key(&id) {
                    people.merge(id, target);
                }
            }
            people.save(&st.data)?;
            Ok(json!({ "id": target }))
        }
        "/api/move" => {
            let faces = ids(&body["faces"]);
            let mut people = st.people.write().unwrap();
            let target: u32 = if let Some(name) = body["name"].as_str().map(|s| s.trim()).filter(|s| !s.is_empty()) {
                match people.find_by_name(name) {
                    Some(id) => id,
                    None => {
                        let id = people.new_person(name);
                        people.persons.get_mut(&id).unwrap().locked = true;
                        id
                    }
                }
            } else {
                body["to"].as_u64().unwrap_or(0) as u32
            };
            if target != 0 && !people.persons.contains_key(&target) {
                return Err(anyhow!("no such person"));
            }
            let mut touched = HashSet::new();
            for f in faces {
                if let Some(a) = people.assign.get_mut(f as usize) {
                    touched.insert(*a);
                    *a = target;
                }
            }
            touched.insert(target);
            for id in touched {
                if let Some(p) = people.persons.get_mut(&id) {
                    p.locked = true;
                }
            }
            people.drop_empty();
            people.save(&st.data)?;
            Ok(json!({ "id": target }))
        }
        "/api/reject" => {
            let a = body["a"].as_u64().ok_or_else(|| anyhow!("a missing"))? as u32;
            let b = body["b"].as_u64().ok_or_else(|| anyhow!("b missing"))? as u32;
            let mut people = st.people.write().unwrap();
            let key = pair_key(a, b);
            if !people.rejected.contains(&key) {
                people.rejected.push(key);
            }
            people.save(&st.data)?;
            Ok(json!({ "ok": true }))
        }
        "/api/hide" => {
            let id = body["id"].as_u64().ok_or_else(|| anyhow!("id missing"))? as u32;
            let mut people = st.people.write().unwrap();
            let p = people.persons.get_mut(&id).ok_or_else(|| anyhow!("no such person"))?;
            p.hidden = body["hidden"].as_bool().unwrap_or(true);
            people.save(&st.data)?;
            Ok(json!({ "ok": true }))
        }
        "/api/regroup" => {
            let thr = body["threshold"].as_f64().unwrap_or(0.6).clamp(0.3, 0.8) as f32;
            let merge = body["merge"].as_f64().map(|m| m as f32).unwrap_or(0.35).clamp(0.2, 0.7);
            let db = st.db.read().unwrap();
            let mut people = st.people.write().unwrap();
            let s = cluster::regroup(&db, &mut people, thr, merge);
            people.save(&st.data)?;
            Ok(json!({ "groups": s.groups, "grouped": s.grouped, "ungrouped": s.ungrouped }))
        }
        "/api/reveal" => {
            // Open Explorer with this photo selected. Only photos in the index can be shown.
            let pid = body["photo"].as_u64().ok_or_else(|| anyhow!("photo missing"))? as usize;
            let path = st.db.read().unwrap().photos.get(pid).ok_or_else(|| anyhow!("no such photo"))?.path.clone();
            std::process::Command::new("explorer.exe").arg(format!("/select,{path}")).spawn()?;
            Ok(json!({ "ok": true }))
        }
        "/api/delete/preview" => {
            let db = st.db.read().unwrap();
            let people = st.people.read().unwrap();
            let plan = delete::plan(&db, &people, &ids(&body["persons"]), &ids(&body["faces"]), body["src"].as_str().unwrap_or(""))?;
            Ok(delete::preview(&db, &plan))
        }
        "/api/delete" => {
            let mode = match body["mode"].as_str() {
                Some("bin") => delete::Mode::Bin,
                Some("forever") => delete::Mode::Forever,
                _ => return Err(anyhow!("say how to delete: bin or forever")),
            };
            // Nothing else may read or change the index while files are being deleted.
            let mut db = st.db.write().unwrap();
            let mut people = st.people.write().unwrap();
            if body["gen"].as_u64() != Some(db.file_len) {
                return Err(anyhow!("{STALE}"));
            }
            if std::fs::metadata(store::faces_path(&st.data)).map(|m| m.len()).ok() != Some(db.file_len) {
                return Err(anyhow!("photos were scanned since this page was started; close and reopen FaceTidy first"));
            }
            let plan = delete::plan(&db, &people, &ids(&body["persons"]), &ids(&body["faces"]), body["src"].as_str().unwrap_or(""))?;
            let targets = plan.targets(body["include_shared"].as_bool().unwrap_or(false));
            // The page says how many files it showed you; if that no longer matches, nothing is deleted.
            if targets.is_empty() || body["expect"].as_u64() != Some(targets.len() as u64) {
                return Err(anyhow!("the choice changed since it was shown; open the delete box again"));
            }
            let out = delete::run(&db, &targets, mode, &st.data);
            if !out.gone.is_empty() {
                let regions: Vec<[u64; 2]> = db.faces.iter().filter(|f| out.gone.contains(&f.photo)).map(|f| f.thumb).collect();
                let fresh = store::remove_photos(&st.data, &out.gone, &db, &mut people)
                    .map_err(|e| anyhow!("{} photo files were deleted, but the index could not be updated: {e}", out.gone.len()))?;
                *db = fresh;
                wipe_thumbs(st, &regions);
            }
            Ok(json!({
                "deleted": out.gone.len() - out.already_gone,
                "already_gone": out.already_gone,
                "failed_count": out.failed.len(),
                "failed": out.failed.iter().take(20).map(|(p, why)| json!({ "path": p, "why": why })).collect::<Vec<_>>(),
                "gen": db.file_len,
            }))
        }
        _ => Err(anyhow!("unknown action")),
    }
}

const STALE: &str = "This page is out of date. Reload it (F5) and try again.";

/// Blank out the small face pictures of photos that were deleted, so nothing of them stays behind.
fn wipe_thumbs(st: &State, regions: &[[u64; 2]]) {
    let _guard = st.thumbs.lock().unwrap();
    let Ok(mut f) = std::fs::OpenOptions::new().write(true).open(store::thumbs_path(&st.data)) else { return };
    for r in regions {
        if f.seek(SeekFrom::Start(r[0])).is_ok() {
            let _ = f.write_all(&vec![0u8; r[1] as usize]);
        }
    }
    let _ = f.flush();
}

fn content_type(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("").to_lowercase().as_str() {
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "tif" | "tiff" => "image/tiff",
        _ => "image/jpeg",
    }
}

fn handle(st: &State, mut rq: Request) {
    let (path, q) = query(rq.url());
    let num = |k: &str| q.get(k).and_then(|v| v.parse::<usize>().ok());
    let src = q.get("src").map(|s| decode(s)).unwrap_or_default();
    if *rq.method() == Method::Post {
        // Only this page may change anything: refuse requests coming from another web page.
        let allowed = [format!("http://127.0.0.1:{}", st.port), format!("http://localhost:{}", st.port)];
        let origin = rq.headers().iter().find(|h| h.field.equiv("Origin")).map(|h| h.value.as_str().to_string());
        if let Some(o) = origin {
            if !allowed.contains(&o) {
                return send_error(rq, 403, "not allowed");
            }
        }
        let body = match body_json(&mut rq) {
            Ok(b) => b,
            Err(e) => return send_error(rq, 400, &format!("{e}")),
        };
        // Face numbers shift when photos are deleted: a page loaded before that must not change anything.
        if let Some(g) = body.get("gen").and_then(|g| g.as_u64()) {
            if g != st.db.read().unwrap().file_len {
                return send_error(rq, 409, STALE);
            }
        }
        return match post(st, &path, body) {
            Ok(v) => send_json(rq, v),
            Err(e) => send_error(rq, 400, &format!("{e}")),
        };
    }
    match path.as_str() {
        "/" | "/index.html" => {
            let _ = rq.respond(Response::from_string(PAGE).with_header(header("Content-Type", "text/html; charset=utf-8")).with_header(header("Cache-Control", "no-store")));
        }
        "/api/summary" => send_json(rq, summary(st)),
        "/api/people" => send_json(rq, list_people(st, &src)),
        "/api/sources" => send_json(rq, sources(st)),
        "/api/person" => send_json(rq, person(st, num("id").unwrap_or(0) as u32, num("offset").unwrap_or(0), num("limit").unwrap_or(300).min(2000), &src)),
        "/api/suggest" => send_json(rq, suggest(st, num("limit").unwrap_or(30).min(200), num("min").unwrap_or(3).max(1))),
        "/api/similar" => send_json(rq, similar(st, num("id").unwrap_or(0) as u32, num("limit").unwrap_or(8).min(50))),
        "/api/face" => {
            let db = st.db.read().unwrap();
            let Some(face) = num("id").and_then(|i| db.faces.get(i)) else { return send_error(rq, 404, "no such face") };
            let photo = &db.photos[face.photo as usize];
            let person = st.people.read().unwrap().assign.get(num("id").unwrap()).copied().unwrap_or(0);
            send_json(rq, json!({ "photo": face.photo, "path": photo.path, "w": photo.w, "h": photo.h, "box": face.b, "person": person }));
        }
        "/thumb" => {
            let Some(thumb) = num("id").and_then(|i| st.db.read().unwrap().faces.get(i).map(|f| f.thumb)) else { return send_error(rq, 404, "no such face") };
            let mut buf = vec![0u8; thumb[1] as usize];
            let ok = {
                let mut guard = st.thumbs.lock().unwrap();
                match guard.as_mut() {
                    Some(f) => f.seek(SeekFrom::Start(thumb[0])).is_ok() && f.read_exact(&mut buf).is_ok(),
                    None => false,
                }
            };
            if !ok {
                return send_error(rq, 500, "face picture could not be read");
            }
            let _ = rq.respond(Response::from_data(buf).with_header(header("Content-Type", "image/jpeg")).with_header(header("Cache-Control", "max-age=86400")));
        }
        "/photo" => {
            let Some(path) = num("id").and_then(|i| st.db.read().unwrap().photos.get(i).map(|p| p.path.clone())) else { return send_error(rq, 404, "no such photo") };
            if matches!(crate::scan::open_photo(&path), Ok((_, true))) {
                return match crate::craft::jpeg(&path) {
                    Ok(jpeg) => {
                        let _ = rq.respond(Response::from_data(jpeg).with_header(header("Content-Type", "image/jpeg")).with_header(header("Cache-Control", "max-age=3600")));
                    }
                    Err(e) => send_error(rq, 500, &format!("this photo could not be opened: {e}")),
                };
            }
            match File::open(long_path(&path)) {
                Ok(f) => {
                    let _ = rq.respond(Response::from_file(f).with_header(header("Content-Type", content_type(&path))).with_header(header("Cache-Control", "max-age=3600")));
                }
                Err(_) => send_error(rq, 404, "the photo file is not reachable (is the drive plugged in?)"),
            }
        }
        _ => send_error(rq, 404, "not found"),
    }
}

pub fn serve(data: PathBuf, port: u16) -> Result<()> {
    let db = store::load(&data)?;
    let people = People::load(&data, db.faces.len())?;
    let thumbs = File::open(store::thumbs_path(&data)).ok();
    println!("{} photos, {} faces, {} groups", db.photos.len(), db.faces.len(), people.persons.len());
    let st = Arc::new(State { db: RwLock::new(db), people: RwLock::new(people), thumbs: Mutex::new(thumbs), data, port });
    let server = Arc::new(Server::http(("127.0.0.1", port)).map_err(|e| anyhow!("cannot open port {port}: {e}"))?);
    println!("People page: http://127.0.0.1:{port}   (close this window or press Ctrl+C to stop)");
    let mut workers = Vec::new();
    for _ in 0..8 {
        let (server, st) = (server.clone(), st.clone());
        workers.push(std::thread::spawn(move || {
            while let Ok(rq) = server.recv() {
                handle(&st, rq);
            }
        }));
    }
    for w in workers {
        let _ = w.join();
    }
    Ok(())
}
