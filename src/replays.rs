// Replays: runs recorded by the engine (replays\*.rsreplay, a file for each time the game was on)
// and watched in it, one replay for each character whatever number of files it is in. A replay holds
// the input and the state of every turn, and nothing the game has itself, so it opens at once anywhere.
// Older ones hold no turns and need the very engine and data.win they were recorded with: when the mods
// or the engine change, the old ones go to cache\replays\<hash>.win and <hash>.exe while a replay
// still needs them. cache\replays\states holds what the engine writes while the game is recorded, the
// turns worked out for older replays, and the game's own data for watching (own_*.pool).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use crate::{js_str, stamp};

pub struct Replay {
    pub who: String,
    name: String,
    turns: u64,
    bytes: u64,
    to: u64, // the last turn's time
    files: Vec<String>,
    builds: Vec<Build>,
}

// What turns were recorded with. Another data.win does as well when its Rogue Shard is the same:
// the other mods are not compared.
#[derive(PartialEq, Debug)]
struct Build {
    engine: String, // hashes
    data: String,
    shard: String, // the version of Rogue Shard; empty: not noted (an older engine)
}

pub fn dir(root: &Path) -> PathBuf {
    root.join("replays")
}

pub fn cache(root: &Path) -> PathBuf {
    root.join("cache").join("replays")
}

pub fn states(root: &Path) -> PathBuf {
    cache(root).join("states")
}

// Characters deleted from the list whose turns share a file with another's.
fn hidden_file(root: &Path) -> PathBuf {
    dir(root).join("hidden.txt")
}

// The viewer's own names of replays, a line for each: who, a tab, the name.
fn names_file(root: &Path) -> PathBuf {
    dir(root).join("names.txt")
}

fn names(root: &Path) -> HashMap<String, String> {
    let t = std::fs::read_to_string(names_file(root)).unwrap_or_default();
    t.lines().filter_map(|l| l.split_once('\t')).map(|(w, n)| (w.to_string(), n.to_string())).collect()
}

// An empty name: the character's again.
pub fn rename(root: &Path, who: &str, name: &str) -> std::io::Result<()> {
    let name: String = name.chars().filter(|c| !c.is_control()).take(80).collect();
    let mut v = names(root);
    if v.remove(who).is_none() && name.trim().is_empty() {
        return Ok(());
    }
    if !name.trim().is_empty() {
        v.insert(who.to_string(), name.trim().to_string());
    }
    let mut v: Vec<String> = v.into_iter().map(|(w, n)| format!("{w}\t{n}\n")).collect();
    v.sort();
    std::fs::create_dir_all(dir(root))?;
    std::fs::write(names_file(root), v.concat())
}

fn engine(root: &Path, args: &[&std::ffi::OsStr]) -> String {
    let mut c = Command::new(crate::update::game_exe(root));
    c.args(args);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, crate::CREATE_NO_WINDOW);
    c.output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

fn all(root: &Path) -> Vec<Replay> {
    parse(&engine(root, &["replay-list".as_ref(), dir(root).as_os_str()]))
}

pub fn list(root: &Path) -> Vec<Replay> {
    let gone = std::fs::read_to_string(hidden_file(root)).unwrap_or_default();
    all(root).into_iter().filter(|r| !gone.lines().any(|l| l == r.who)).collect()
}

// The engine's lines: who, name, turns, bytes, first and last time, files, builds; the last played first.
fn parse(t: &str) -> Vec<Replay> {
    let mut v: Vec<Replay> = t
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.trim_end_matches('\r').split('\t').collect();
            let [who, name, turns, bytes, _, to, files, builds] = f[..] else { return None };
            let files: Vec<String> = files.split('|').filter(|f| is_file_name(f)).map(|f| f.to_string()).collect();
            let builds = builds
                .split('|')
                .filter_map(|b| {
                    let mut p = b.split(':').map(|x| x.to_string());
                    Some(Build { engine: p.next()?, data: p.next()?, shard: p.next().unwrap_or_default() })
                })
                .collect();
            Some(Replay { who: who.into(), name: name.into(), turns: turns.parse().ok()?, bytes: bytes.parse().ok()?, to: to.parse().ok()?, files, builds })
        })
        .collect();
    v.sort_by(|a, b| b.to.cmp(&a.to));
    v
}

fn is_file_name(f: &str) -> bool {
    f.ends_with(".rsreplay") && !f.contains(['/', '\\', ':']) && !f.contains("..")
}

// The hash of a data.win or an engine.
fn hash(root: &Path, p: &Path) -> String {
    look(root, p).0
}

// That and the version of Rogue Shard in it, read again only when the file changed.
fn look(root: &Path, p: &Path) -> (String, String) {
    static KNOWN: Mutex<Option<HashMap<String, (String, String)>>> = Mutex::new(None);
    let key = format!("{} {}", p.display(), stamp(p));
    if let Some(h) = KNOWN.lock().unwrap().get_or_insert_with(HashMap::new).get(&key) {
        return h.clone();
    }
    let h = engine(root, &["demo-list".as_ref(), "--hash".as_ref(), p.as_os_str()]);
    let (h, v) = h.trim().split_once('\t').unwrap_or((h.trim(), ""));
    let h = (h.to_string(), v.to_string());
    if h.0.len() == 16 {
        KNOWN.lock().unwrap().get_or_insert_with(HashMap::new).insert(key, h.clone());
    }
    h
}

fn kept(root: &Path) -> Vec<(String, PathBuf)> {
    let rd = std::fs::read_dir(cache(root)).into_iter().flatten().flatten();
    rd.map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "win" || e == "exe"))
        .map(|p| (crate::stem(&p), p))
        .filter(|(h, _)| h.len() == 16 && h.chars().all(|c| c.is_ascii_hexdigit()))
        .collect()
}

// Every engine and data.win a replay may be watched with: (hash, file).
fn builds(root: &Path, game: Option<&Path>) -> Vec<(String, PathBuf)> {
    let mut own = vec![root.join("cache").join("data.win"), crate::update::game_exe(root)];
    own.extend(game.into_iter().flat_map(|g| [g.join("data.win"), g.join("vanilla.win")]));
    let mut v: Vec<_> = own.into_iter().filter(|p| p.exists()).map(|p| (hash(root, &p), p)).collect();
    v.extend(kept(root));
    v
}

// A data.win for turns of build b whose own is gone: one with the same Rogue Shard.
fn like(root: &Path, have: &[(String, PathBuf)], b: &Build) -> Option<PathBuf> {
    let win = |p: &PathBuf| p.extension().is_some_and(|e| e == "win");
    have.iter().map(|h| &h.1).filter(|p| !b.shard.is_empty() && win(p)).find(|p| look(root, p).1 == b.shard).cloned()
}

// How to watch a character's replay: the engine to begin with, and its arguments after `launch`.
pub fn watch(root: &Path, game: &Path, who: &str) -> Option<(PathBuf, Vec<String>)> {
    let r = list(root).into_iter().find(|r| r.who == who)?;
    let have = builds(root, Some(game));
    let find = |h: &str| have.iter().find(|b| b.0 == h).map(|b| b.1.clone());
    // files with their turns in them go with the engine that is here, and older ones beside them too:
    // the engine those were made with cannot read the new ones
    let here = crate::update::game_exe(root);
    let mine = hash(root, &here);
    let stays = r.builds.iter().any(|b| b.engine == mine);
    let engine = |b: &Build| if stays { Some(here.clone()) } else { find(&b.engine) };
    // the first turn's build, else the first that is still here (the player says so of the rest)
    let (exe, data) = r.builds.iter().find_map(|b| Some((engine(b)?, find(&b.data).or_else(|| like(root, &have, b))?)))?;
    let text = |p: &Path| p.display().to_string();
    let mut a = vec!["--data".into(), text(&data), "--who".into(), who.into(), "--cache".into(), text(&states(root))];
    for f in &r.files {
        a.extend(["--replay".into(), text(&dir(root).join(f))]);
    }
    for (h, p) in &have {
        a.extend(["--build".into(), format!("{h}={}", text(p))]);
    }
    for b in r.builds.iter().filter(|b| find(&b.data).is_none()) {
        if let Some(p) = like(root, &have, b) {
            a.extend(["--like".into(), format!("{}={}", b.data, text(&p))]);
        }
    }
    Some((exe, a))
}

// Before cache\data.win is built anew.
pub fn keep_build(root: &Path) {
    let data = root.join("cache").join("data.win");
    let v = list(root);
    if v.is_empty() || !data.exists() {
        return;
    }
    let h = hash(root, &data);
    let to = cache(root).join(format!("{h}.win"));
    if h.len() == 16 && v.iter().any(|r| r.builds.iter().any(|b| b.data == h)) && !to.exists() {
        let _ = std::fs::create_dir_all(cache(root));
        let _ = std::fs::rename(&data, &to);
    }
}

// After a recorded game: its engine, which the next version of the launcher replaces.
pub fn keep_engine(root: &Path) {
    let exe = crate::update::game_exe(root);
    let h = hash(root, &exe);
    let to = cache(root).join(format!("{h}.exe"));
    if h.len() == 16 && !to.exists() {
        let _ = std::fs::create_dir_all(cache(root));
        let _ = std::fs::copy(&exe, &to);
    }
}

// The kept builds no replay needs any more. Only when the list could be read: an engine that did
// not answer is not a folder without replays.
fn prune(root: &Path, v: &[Replay]) {
    let files = std::fs::read_dir(dir(root)).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "rsreplay")).count();
    if v.is_empty() && files > 0 {
        return;
    }
    for (h, p) in kept(root) {
        if !v.iter().any(|r| r.builds.iter().any(|b| b.engine == h || b.data == h)) {
            let _ = std::fs::remove_file(p);
        }
    }
}

// Deletes a character's replay: the files that hold nobody else's turns; one that does stays, and
// the character is not listed any more.
pub fn delete(root: &Path, who: &str) -> std::io::Result<()> {
    let v = list(root);
    let Some(r) = v.iter().find(|r| r.who == who) else { return Ok(()) };
    let mut shared = false;
    for f in &r.files {
        if v.iter().any(|o| o.who != who && o.files.contains(f)) {
            shared = true;
        } else {
            std::fs::remove_file(dir(root).join(f))?;
            forget_states(root, f);
        }
    }
    if shared {
        let mut t = std::fs::read_to_string(hidden_file(root)).unwrap_or_default();
        t += who;
        t.push('\n');
        std::fs::write(hidden_file(root), t)?;
    }
    rename(root, who, "")
}

// The kept turns of a file: <its name>_....states
fn forget_states(root: &Path, f: &str) {
    let own = format!("{}_", crate::stem(Path::new(f)));
    for e in std::fs::read_dir(states(root)).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if n.starts_with(&own) && n.ends_with(".states") {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

// rs.update({replays: [...]}) for the page. ok: 2 all of it can be watched, 1 a part, 0 none.
pub fn js(root: &Path, game: Option<&Path>) -> String {
    let v = list(root);
    prune(root, &v);
    let have = if v.is_empty() { vec![] } else { builds(root, game) };
    let is = |h: &str| have.iter().any(|b| b.0 == h);
    let own = names(root);
    let rows: Vec<String> = v
        .iter()
        .map(|r| {
            let n = r.builds.iter().filter(|b| is(&b.engine) && (is(&b.data) || like(root, &have, b).is_some())).count();
            let ok = if n == r.builds.len() { 2 } else { (n > 0) as u8 };
            format!("{{who:{},name:{},own:{},turns:{},bytes:{},to:{},ok:{ok}}}", js_str(&r.who), js_str(&r.name), js_str(own.get(&r.who).map(|n| n.as_str()).unwrap_or("")), r.turns, r.bytes, r.to)
        })
        .collect();
    format!("rs.update({{replays:[{}]}})", rows.join(","))
}

// A new file: the local date and time, so that names sort by age.
pub fn new_file(root: &Path) -> PathBuf {
    let _ = std::fs::create_dir_all(dir(root));
    let (y, mo, d, h, mi, s) = crate::civil(std::time::SystemTime::now());
    dir(root).join(format!("{y:04}-{mo:02}-{d:02}_{h:02}-{mi:02}-{s:02}.rsreplay"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_of_the_engine() {
        let v = parse("character_1:5\tЙоргрим\t400\t9000\t10\t20\ta.rsreplay|..\\b.rsreplay|b.rsreplay\tff:ee|ff:dd:1.0.13.15\r\nnoise\n-:7:1\t\t80\t5\t30\t40\tb.rsreplay\tff:ee\n");
        assert_eq!(v.len(), 2);
        assert_eq!((v[0].who.as_str(), v[0].turns), ("-:7:1", 80));
        assert_eq!(v[1].files, ["a.rsreplay", "b.rsreplay"], "only names of the folder");
        assert_eq!(v[1].builds[1], Build { engine: "ff".into(), data: "dd".into(), shard: "1.0.13.15".into() });
        assert_eq!(v[1].builds[0].shard, "");
    }

    #[test]
    fn a_replay_has_a_name_of_its_own() {
        let root = std::env::temp_dir().join(format!("rsl_names_{}", std::process::id()));
        rename(&root, "character_1:5", " Бой с \"троллем\"\n\t ").unwrap();
        rename(&root, "character_2:7", "x").unwrap();
        assert_eq!(names(&root)["character_1:5"], "Бой с \"троллем\"");
        rename(&root, "character_1:5", "Второй").unwrap();
        rename(&root, "character_2:7", "").unwrap();
        assert_eq!(names(&root), HashMap::from([("character_1:5".to_string(), "Второй".to_string())]));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn kept_turns_go_with_their_file() {
        let root = std::env::temp_dir().join(format!("rsl_states_{}", std::process::id()));
        std::fs::create_dir_all(states(&root)).unwrap();
        for n in ["a_live_1.states", "a_5_1.states", "ab_live_1.states", "a_x.txt"] {
            std::fs::write(states(&root).join(n), "").unwrap();
        }
        forget_states(&root, "a.rsreplay");
        let mut v: Vec<_> = std::fs::read_dir(states(&root)).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        v.sort();
        assert_eq!(v, ["a_x.txt", "ab_live_1.states"]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    // With the real engine: RSL_ROOT is a test launcher folder whose engine and cache\\data.win made
    // its replays. It deletes them.
    // RSL_ROOT=... cargo test --release -- --ignored builds_are_kept
    #[test]
    #[ignore]
    fn builds_are_kept_for_their_replays() {
        let root = PathBuf::from(std::env::var("RSL_ROOT").expect("RSL_ROOT"));
        let data = root.join("cache").join("data.win");
        let (h, e) = (hash(&root, &data), hash(&root, &crate::update::game_exe(&root)));
        let mine = list(&root).into_iter().find(|r| r.builds.iter().any(|b| b.engine == e && b.data == h)).expect("a replay of this build").who;
        let with = |w: &str| watch(&root, Path::new("none"), w).map(|a| a.1[1].clone());
        assert_eq!(with(&mine), Some(data.display().to_string()));
        keep_build(&root);
        keep_engine(&root);
        let (to, exe) = (cache(&root).join(format!("{h}.win")), cache(&root).join(format!("{e}.exe")));
        assert!(!data.exists() && to.exists() && exe.exists());
        assert_eq!(with(&mine), Some(to.display().to_string()));
        std::fs::write(&data, "another build").unwrap();
        assert!(js(&root, None).contains(&js_str(&mine)) && to.exists() && exe.exists());
        for r in list(&root) {
            delete(&root, &r.who).unwrap();
        }
        js(&root, None);
        assert!(!to.exists() && !exe.exists() && data.exists());
        assert!(list(&root).is_empty());
    }
}
