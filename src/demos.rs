// Demos: runs recorded by the engine (demos\*.rsdemo) and played by it again. A demo holds input,
// not pictures, so it needs the very data.win it was recorded with. When the mods change and
// cache\data.win is about to be built anew, the old one goes to cache\demos\<hash>.win if a demo
// still needs it, and is deleted with the last such demo.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use crate::{js_str, stamp};

pub struct Demo {
    pub file: String,
    frames: u64,
    bytes: u64,
    whole: bool,
    data: String, // the hash of its data.win
}

pub fn dir(root: &Path) -> PathBuf {
    root.join("demos")
}

fn kept_dir(root: &Path) -> PathBuf {
    root.join("cache").join("demos")
}

// A file name of the demos folder, nothing else (it comes from the page).
pub fn path_of(root: &Path, file: &str) -> Option<PathBuf> {
    let ok = file.ends_with(".rsdemo") && !file.contains(['/', '\\', ':']) && !file.contains("..");
    let p = dir(root).join(file);
    (ok && p.is_file()).then_some(p)
}

fn engine(root: &Path, args: &[&std::ffi::OsStr]) -> String {
    let mut c = Command::new(crate::update::game_exe(root));
    c.arg("demo-list").args(args);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, crate::CREATE_NO_WINDOW);
    c.output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

pub fn list(root: &Path) -> Vec<Demo> {
    parse(&engine(root, &[dir(root).as_os_str()]))
}

// The engine's lines: file, frames, bytes, -, whole, hash; the newest first (the names are dates).
fn parse(t: &str) -> Vec<Demo> {
    let mut v: Vec<Demo> = t
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let [file, frames, bytes, _, whole, data] = f[..] else { return None };
            Some(Demo { file: file.into(), frames: frames.parse().ok()?, bytes: bytes.parse().ok()?, whole: whole == "1", data: data.trim().into() })
        })
        .collect();
    v.sort_by(|a, b| b.file.cmp(&a.file));
    v
}

// The hash of a data.win, read again only when the file changed.
fn hash(root: &Path, p: &Path) -> String {
    static KNOWN: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
    let key = format!("{} {}", p.display(), stamp(p));
    if let Some(h) = KNOWN.lock().unwrap().get_or_insert_with(HashMap::new).get(&key) {
        return h.clone();
    }
    let h = engine(root, &["--hash".as_ref(), p.as_os_str()]).trim().to_string();
    if h.len() == 16 {
        KNOWN.lock().unwrap().get_or_insert_with(HashMap::new).insert(key, h.clone());
    }
    h
}

fn kept(root: &Path) -> Vec<(String, PathBuf)> {
    let rd = std::fs::read_dir(kept_dir(root)).into_iter().flatten().flatten();
    rd.map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "win"))
        .map(|p| (crate::stem(&p), p))
        .filter(|(h, _)| h.len() == 16 && h.chars().all(|c| c.is_ascii_hexdigit()))
        .collect()
}

// Every data.win a demo may be played with: (hash, file).
fn builds(root: &Path, game: Option<&Path>) -> Vec<(String, PathBuf)> {
    let mut v = kept(root);
    let mut own = vec![root.join("cache").join("data.win")];
    own.extend(game.into_iter().flat_map(|g| [g.join("data.win"), g.join("vanilla.win")]));
    v.extend(own.into_iter().filter(|p| p.exists()).map(|p| (hash(root, &p), p)));
    v
}

pub fn build_for(root: &Path, game: Option<&Path>, file: &str) -> Option<PathBuf> {
    let d = list(root).into_iter().find(|d| d.file == file)?;
    builds(root, game).into_iter().find(|(h, _)| *h == d.data).map(|(_, p)| p)
}

// Before cache\data.win is built anew.
pub fn keep_build(root: &Path) {
    let data = root.join("cache").join("data.win");
    let demos = list(root);
    if demos.is_empty() || !data.exists() {
        return;
    }
    let h = hash(root, &data);
    let to = kept_dir(root).join(format!("{h}.win"));
    if h.len() == 16 && demos.iter().any(|d| d.data == h) && !to.exists() {
        let _ = std::fs::create_dir_all(kept_dir(root));
        let _ = std::fs::rename(&data, &to);
    }
}

// The kept builds no demo needs any more. Only when the list could be read: an engine that
// did not answer is not a folder without demos.
fn prune(root: &Path, demos: &[Demo]) {
    let files = std::fs::read_dir(dir(root)).map(|r| r.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "rsdemo")).count()).unwrap_or(0);
    if files != demos.len() {
        return;
    }
    for (h, p) in kept(root) {
        if !demos.iter().any(|d| d.data == h) {
            let _ = std::fs::remove_file(p);
        }
    }
}

// rs.update({demos: [...]}) for the page.
pub fn js(root: &Path, game: Option<&Path>) -> String {
    let demos = list(root);
    prune(root, &demos);
    let have: Vec<String> = if demos.is_empty() { vec![] } else { builds(root, game).into_iter().map(|b| b.0).collect() };
    let rows: Vec<String> = demos
        .iter()
        .map(|d| format!("{{file:{},frames:{},bytes:{},whole:{},ok:{}}}", js_str(&d.file), d.frames, d.bytes, d.whole, have.contains(&d.data)))
        .collect();
    format!("rs.update({{demos:[{}]}})", rows.join(","))
}

// A new demo's file: the local date and time, so that names sort by age.
pub fn new_file(root: &Path) -> PathBuf {
    let _ = std::fs::create_dir_all(dir(root));
    let (y, mo, d, h, mi, s) = crate::civil(std::time::SystemTime::now());
    dir(root).join(format!("{y:04}-{mo:02}-{d:02}_{h:02}-{mi:02}-{s:02}.rsdemo"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_of_the_engine() {
        let v = parse("2026-12-01_10-00-00.rsdemo\t400\t9000\t-1\t1\t5b58ba28a616888f\r\nnoise\n2026-12-02_10-00-00.rsdemo\t80\t5\t0\t0\tff\n");
        assert_eq!(v.len(), 2);
        assert!(v[0].file.starts_with("2026-12-02") && !v[0].whole && v[0].frames == 80);
        assert!(v[1].whole && v[1].data == "5b58ba28a616888f");
    }

    // With the real engine: RSL_ROOT is a test launcher folder whose cache\\data.win made its demos.
    // RSL_ROOT=... cargo test --release -- --ignored builds_are_kept
    #[test]
    #[ignore]
    fn builds_are_kept_for_their_demos() {
        let root = PathBuf::from(std::env::var("RSL_ROOT").expect("RSL_ROOT"));
        let data = root.join("cache").join("data.win");
        let h = hash(&root, &data);
        let mine = list(&root).into_iter().find(|d| d.data == h).expect("a demo of this data.win").file;
        assert_eq!(build_for(&root, None, &mine), Some(data.clone()));
        keep_build(&root);
        let to = kept_dir(&root).join(format!("{h}.win"));
        assert!(!data.exists() && to.exists());
        assert_eq!(build_for(&root, None, &mine), Some(to.clone()));
        std::fs::write(&data, "another build").unwrap();
        assert!(js(&root, None).contains(&format!("{},", js_str(&mine))) && to.exists());
        for d in list(&root).iter().filter(|d| d.data == h) {
            std::fs::remove_file(path_of(&root, &d.file).unwrap()).unwrap();
        }
        js(&root, None);
        assert!(!to.exists() && data.exists());
    }

    #[test]
    fn only_files_of_the_folder() {
        let root = std::env::temp_dir().join(format!("rsl_demos_{}", std::process::id()));
        std::fs::create_dir_all(dir(&root)).unwrap();
        std::fs::write(dir(&root).join("a.rsdemo"), "x").unwrap();
        std::fs::write(root.join("b.rsdemo"), "x").unwrap();
        assert!(path_of(&root, "a.rsdemo").is_some());
        for bad in ["../b.rsdemo", "..\\b.rsdemo", "C:b.rsdemo", "a.txt", "none.rsdemo"] {
            assert!(path_of(&root, bad).is_none(), "{bad}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
