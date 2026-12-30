//! What the window knows and what a click does. The rules are those of board/core.ts and page.js. Plain Rust: no window in here.
use serde_json::{Value, json};
use std::cmp::{Ordering, Reverse};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, mpsc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The game of a chat nobody knows.
pub const OTHER: &str = "Other";
/// Where a Roblox Player stands that is open without a job.
pub const FREE: &str = "Free";
/// The Roblox Player's jobs count from here on, its free players from twice that, games from a shop from three times: its tool begins at 1,
/// as kit does, and job 7 of the one is not job 7 of the other.
const PLAYER: u64 = 1 << 40;
/// So long a job that has ended is still shown.
pub const STAYS: i64 = 2500;
const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
/// Older than this, `now.json` says nothing any more.
const STALE: i64 = 10_000;
/// One step of the graph.
pub const STEP: i64 = 5 * MINUTE;

/// All times are in ms since 1970, world time.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Data {
    /// Out of the Roblox Player's folder, not out of kit's.
    pub player: bool,
    /// The folder is there: a program that runs jobs has made it.
    pub there: bool,
    /// Why kit's folder cannot be read, for 5 seconds now or from the start: the rest is what was known before. Else "".
    pub error: String,
    pub paused: bool,
    /// Jobs wait and nobody works on them: since when (0: kit never said anything).
    pub stale: Option<i64>,
    /// By game (`in_order`), then by when they began.
    pub running: Vec<Job>,
    /// Done, but their Studio keeps the game open. Not in `running`.
    pub held: Vec<Job>,
    /// Roblox Players that are open without a job. Not in `running`.
    pub free: Vec<Job>,
    /// Games from a shop that agents have open, out of sight. Not in `running`: no tool runs them. They come with the player's readings.
    pub others: Vec<Job>,
    /// Three at most, until `STAYS` after `at`.
    pub ended: Vec<Ended>,
    pub waiting: Vec<Waits>,
    /// What needs the owner, the most pressing first.
    pub needs: Vec<Need>,
    pub asks: Vec<Ask>,
    /// Today's jobs, the last first, each once however often it ran.
    pub finished: Arc<Vec<Run>>,
    /// The runs of each hour of today, and how many of them failed.
    pub runs: [usize; 24],
    pub fails: [usize; 24],
    pub games: Vec<Game>,
    pub load: Load,
    /// Of the job that is open, when it does not run any more.
    pub open: Option<Open>,
    /// Local time minus world time, in ms.
    pub zone: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Job {
    pub id: u64,
    /// Which Roblox Player it plays in, "Player 3". In kit: nothing.
    pub player: String,
    /// The same for every run of the same job.
    pub key: String,
    pub title: String,
    pub chat: String,
    pub game: String,
    pub folder: String,
    pub does: String,
    /// Step `at` of `of`; 0 of 0: it does not say.
    pub at: usize,
    pub of: usize,
    pub steps: Vec<String>,
    pub since: i64,
    pub gb: f64,
    pub stuck: Option<Stuck>,
    /// The newest last: of the run before, then two of its own.
    pub pictures: Vec<Picture>,
}

/// The same error `n` times since then, and not passed since.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stuck {
    pub n: usize,
    pub since: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picture {
    pub path: PathBuf,
    /// When it was made, or when its run ended.
    pub at: i64,
    /// Of an earlier run.
    pub before: bool,
    /// The program whose window it is of, while that may be filmed. 0: no.
    pub film: u32,
}
impl Picture {
    /// There is no file, only the film.
    pub fn no_file(&self) -> bool {
        self.path.as_os_str().is_empty()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ended {
    pub job: Job,
    pub at: i64,
    /// How this very run ended, whatever the same job does next.
    pub run: Run,
}

/// A job of today: its last run, and how many there were.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Run {
    pub id: u64,
    pub key: String,
    pub title: String,
    pub chat: String,
    pub game: String,
    pub folder: String,
    pub at: i64,
    pub ms: i64,
    pub ok: bool,
    pub why: String,
    pub n: usize,
    pub failed: usize,
    /// When it failed last. 0: never.
    pub failed_at: i64,
    pub stuck: Option<Stuck>,
    pub picture: Option<Picture>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Open {
    pub id: u64,
    /// Only when its answer says at which step it failed: that step, counted from 1. Else 0.
    pub broke: usize,
    pub steps: Vec<String>,
    pub printed: String,
    /// Of its folder, else the one of an earlier run.
    pub pictures: Vec<Picture>,
}

/// Jobs that wait for the same: "3 waiting " + `on`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Waits {
    pub on: String,
    pub jobs: Vec<Waiting>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Waiting {
    pub id: u64,
    pub title: String,
    pub chat: String,
    pub game: String,
    pub since: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Need {
    pub title: String,
    pub text: String,
    pub go: Go,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Go {
    Nowhere,
    Review(u64),
}

/// A question that only the owner answers. The window keeps a copy of what it shows and hands that to `respond`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ask {
    pub id: u64,
    pub title: String,
    pub chat: String,
    pub game: String,
    /// What is published, by its folder.
    pub called: String,
    /// `publish`, `draft`, `cloud`, or a word kit learns later.
    pub what: String,
    pub place: String,
    pub say: String,
    /// The fingerprint of the file.
    pub file: String,
    pub since: i64,
    /// Today's last publish of that place: when, and "version 45" or "".
    pub published: Option<(i64, String)>,
    pub tests: Tests,
    /// The three newest of that folder, each with its job's title.
    pub shots: Vec<(String, Picture)>,
}
/// How the jobs of the folder that is asked about stand.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tests {
    /// kit does not answer or cannot be read: what follows is old, and says nothing about now.
    pub silent: bool,
    pub any: bool,
    /// Titles of all whose last run today failed; the same one of two chats once.
    pub failing: Vec<String>,
    /// Failed since the last publish, and pass now.
    pub good: usize,
    pub running: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Game {
    pub name: String,
    pub chats: usize,
    /// Runs today, and how long they had a Studio.
    pub runs: usize,
    pub ms: i64,
    /// To-dos of its chats.
    pub done: usize,
    pub all: usize,
    pub running: Vec<u64>,
    /// The job that asks.
    pub asks: Option<u64>,
    /// `Run::key` of the job that keeps failing.
    pub stuck: Option<String>,
}

/// GB, and % of the whole processor.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Load {
    pub total: f64,
    pub used: f64,
    /// Below 0: not measured yet.
    pub cpu: f64,
    pub cores: usize,
    pub studios: f64,
    pub studios_cpu: f64,
    /// What kit leaves free. 0: it has not said.
    pub stay_free: f64,
    /// Today's means of five minutes; a gap where nothing was measured. The step that still runs is left out.
    pub bins: Vec<Bin>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bin {
    pub at: i64,
    pub used: f64,
    pub cpu: f64,
    pub studios: f64,
    pub studios_cpu: f64,
}

// ---- Out of files

/// Text that is missing or something else is "", a number 0.
fn text(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}
fn time(v: &Value) -> i64 {
    num(v) as i64
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], |a| a)
}
/// A place's number, as it is shown and compared.
fn place(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        v => v.to_string(),
    }
}
/// The number of a job in this window, out of the one in its files; back again with `in_files`. 0: that is none.
pub fn number(n: i64, player: bool) -> u64 {
    let n = u64::try_from(n).ok().filter(|n| (1..PLAYER).contains(n));
    n.map_or(0, |n| if player { PLAYER + n } else { n })
}
fn in_files(id: u64) -> u64 {
    id % PLAYER
}
pub fn is_player(id: u64) -> bool {
    id > PLAYER
}
/// A player without a job: its number is its program's.
pub fn is_free(id: u64) -> bool {
    id > 2 * PLAYER && !is_game(id)
}
/// A game from a shop: its number is its program's, too.
pub fn is_game(id: u64) -> bool {
    id > 3 * PLAYER
}
fn or(a: String, b: &str) -> String {
    if a.is_empty() { b.into() } else { a }
}
fn first(t: &str) -> &str {
    t.lines().next().unwrap_or("")
}
fn round(v: f64, by: f64) -> f64 {
    (v * by).round() / by
}
pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// `None`: it is not there. Half written or locked is an error, and what was known stays.
fn json(file: &Path) -> Result<Option<Value>, String> {
    let name = || file.file_name().unwrap_or_default().to_string_lossy().into_owned();
    match fs::read(file) {
        Ok(b) => {
            serde_json::from_slice(&b).map(Some).map_err(|_| format!("{} is not whole", name()))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", name())),
    }
}
fn there(file: &Path) -> Result<bool, String> {
    file.try_exists().map_err(|e| e.to_string())
}

fn is_picture(p: &Path) -> bool {
    let kind = p.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    ["png", "jpg", "jpeg"].contains(&&*kind)
}
/// A job may put its pictures anywhere on this PC, never on another one: Windows would send that one a sign-in.
fn on_this_pc(path: &str) -> bool {
    let b = path.as_bytes();
    let drive = b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':';
    is_picture(Path::new(path))
        && (drive || cfg!(unix) && b.starts_with(b"/") && !b.starts_with(b"//"))
}
/// The pictures of a job's folder, the newest last.
fn own_pictures(dir: &Path) -> Vec<Picture> {
    let files = fs::read_dir(dir).into_iter().flatten().flatten();
    let mut all: Vec<_> = files
        .filter(|f| is_picture(&f.path()))
        .filter_map(|f| {
            let made = f.metadata().ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
            Some(Picture { path: f.path(), at: made.as_millis() as i64, ..Default::default() })
        })
        .collect();
    all.sort_by(|a, b| (a.at, &a.path).cmp(&(b.at, &b.path)));
    all
}

/// The same job of the same chat in the same place.
fn key(chat: &str, call: &Value, title: &str) -> String {
    format!("{chat}\n{}\n{title}", call["place"].as_str().unwrap_or(""))
}
/// The project a job came from: the last name of its folder.
fn folder(cwd: &Value) -> String {
    let cwd = cwd.as_str().unwrap_or("").trim_end_matches(['/', '\\']);
    or(cwd.rsplit(['/', '\\']).next().unwrap_or("").into(), OTHER)
}

// ---- The day

#[derive(Default)]
struct Past {
    chat: String,
    run: Run,
    ok_at: i64,
}
#[derive(Default)]
struct ChatDay {
    done: usize,
    ms: i64,
    last: i64,
    fails: HashMap<String, Group>,
}
/// The same error of one chat.
#[derive(Default)]
struct Group {
    n: usize,
    first: i64,
    last: i64,
    /// Which job had it last.
    key: String,
}

/// Today's file: read once, then only its new end.
#[derive(Default)]
struct Day {
    player: bool,
    file: PathBuf,
    zone: i64,
    read: u64,
    /// In the middle of a line that is too long.
    long: bool,
    jobs: HashMap<String, Past>,
    chats: HashMap<String, ChatDay>,
    /// Place, when, what kit calls it.
    published: Vec<(String, i64, String)>,
    /// The last runs, each with its own result.
    last: VecDeque<Run>,
    runs: [usize; 24],
    fails: [usize; 24],
}

/// None of kit's lines is as long.
const MOST: u64 = 1 << 20;

impl Day {
    fn more(&mut self, file: PathBuf, zone: i64) -> std::io::Result<()> {
        if file != self.file || zone != self.zone {
            *self = Day { player: self.player, file, zone, ..Default::default() };
        }
        let mut f = match File::open(&self.file) {
            Err(e) if e.kind() == ErrorKind::NotFound => {
                // It was there and is gone: so is what it said.
                if self.read > 0 {
                    let file = std::mem::take(&mut self.file);
                    *self = Day { player: self.player, file, zone, ..Default::default() };
                }
                return Ok(());
            }
            f => f?,
        };
        let size = f.metadata()?.len();
        if size < self.read {
            let file = std::mem::take(&mut self.file);
            *self = Day { player: self.player, file, zone, ..Default::default() };
        }
        let mut new = Vec::new();
        while self.read < size {
            new.clear();
            f.seek(SeekFrom::Start(self.read))?;
            Read::by_ref(&mut f).take(MOST).read_to_end(&mut new)?;
            // A line that is still being written stays for the next time.
            let Some(end) = new.iter().rposition(|b| *b == b'\n') else {
                if (new.len() as u64) < MOST {
                    break;
                }
                self.long = true;
                self.read += MOST;
                continue;
            };
            self.read += end as u64 + 1;
            let skip = std::mem::take(&mut self.long) as usize;
            for line in new[..end].split(|b| *b == b'\n').skip(skip) {
                if let Ok(l) = serde_json::from_str(&String::from_utf8_lossy(line)) {
                    self.add(&l);
                }
            }
        }
        Ok(())
    }

    fn add(&mut self, l: &Value) {
        let id = number(time(&l["job"]), self.player);
        let (at, verdict) = (time(&l["ended"]), text(&l["verdict"]));
        if id == 0 || at <= 0 || verdict.is_empty() {
            return;
        }
        let chat_id = text(&l["chat"]);
        let chat = self.chats.entry(chat_id.clone()).or_default();
        chat.last = chat.last.max(at);
        let ok = verdict == "OK";
        if !ok && verdict != "FAIL" {
            return;
        }
        let title = or(text(&l["title"]), &format!("Job {}", in_files(id)));
        let key = key(&chat_id, l, &title);
        let ms = Some(time(&l["began"])).filter(|b| *b > 0).map_or(0, |b| (at - b).max(0));
        let hour = ((at + self.zone).div_euclid(HOUR).rem_euclid(24)) as usize;
        self.runs[hour] += 1;
        chat.done += 1;
        chat.ms += ms;
        let past = self.jobs.entry(key.clone()).or_default();
        let had = std::mem::take(&mut past.run);
        let own = l["picture"].as_str().filter(|p| on_this_pc(p));
        past.run = Run {
            id,
            key: key.clone(),
            title,
            folder: folder(&l["cwd"]),
            at,
            ms,
            ok,
            why: cut(l["why"].as_str().unwrap_or("")),
            n: had.n + 1,
            failed: had.failed + !ok as usize,
            failed_at: if ok { had.failed_at } else { at },
            picture: match own {
                Some(p) => Some(Picture { path: p.into(), at, ..Default::default() }),
                None => had.picture.map(|p| Picture { before: true, ..p }),
            },
            ..Default::default()
        };
        past.chat = chat_id;
        if self.last.len() >= 200 {
            self.last.pop_front();
        }
        self.last.push_back(past.run.clone());
        if ok {
            past.ok_at = at;
        } else {
            self.fails[hour] += 1;
            let g = chat.fails.entry(same_why(&past.run.why)).or_default();
            if g.n == 0 {
                g.first = at;
            }
            (g.n, g.last, g.key) = (g.n + 1, at, key);
        }
        if num(&l["published"]) > 0.0 && l["draft"] != true {
            let version = &l["version"];
            let why = if num(version) > 0.0 { format!("version {version}") } else { "".into() };
            self.published.push((place(&l["published"]), at, why));
        }
    }

    /// The chats whose job keeps failing, the latest first: the same error three times over 20 minutes, the last within
    /// the hour, and that job has not passed since.
    fn stuck(&self, now: i64) -> Vec<(&Past, Stuck)> {
        let mut all = Vec::new();
        for chat in self.chats.values() {
            let bad = |g: &&Group| {
                g.n >= 3
                    && g.last - g.first >= 20 * MINUTE
                    && now - g.last < HOUR
                    && self.jobs.get(&g.key).is_none_or(|p| p.ok_at <= g.last)
            };
            let worst = chat.fails.values().filter(bad).max_by_key(|g| (g.n, Reverse(g.first)));
            if let Some(g) = worst
                && let Some(p) = self.jobs.get(&g.key)
            {
                all.push((chat.last, p, Stuck { n: g.n, since: g.first }));
            }
        }
        all.sort_by_key(|(last, p, _)| Reverse((*last, p.run.id)));
        all.into_iter().map(|(_, p, s)| (p, s)).collect()
    }
}

/// The same mistake again: numbers in it (a line, a count of coins) do not make it another one.
fn same_why(why: &str) -> String {
    let mut out = String::new();
    for c in first(why).chars() {
        if !c.is_ascii_digit() {
            out.push(c);
        } else if !out.ends_with('#') {
            out.push('#');
        }
    }
    out.chars().take(160).collect()
}
/// A text that is shown whole, up to where nobody reads on.
fn cut(t: &str) -> String {
    match t.char_indices().nth(20_000) {
        Some((i, _)) => format!("{}\nCut here", &t[..i]),
        None => t.into(),
    }
}

// ---- The chats' names

#[derive(Clone, Default)]
struct Chat {
    title: String,
    game: String,
    done: usize,
    all: usize,
    read: i64,
}
#[derive(Default)]
struct Names {
    chats: HashMap<String, Chat>,
    /// Whose names are missing or old, the most wanted first.
    queue: VecDeque<String>,
    projects: HashMap<String, String>,
    /// Counts up with every change.
    turn: u64,
}
type Shared = Arc<(Mutex<Names>, Condvar)>;

fn is_chat(id: &str) -> bool {
    let rest = id.strip_prefix("thr_").unwrap_or("");
    !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Names and to-do lists come from Cloudroom, one chat after the other: it is slow.
fn ask_names(names: &Shared, ask: impl Fn(&[&str]) -> Result<Value, String>) {
    loop {
        let mut n = lock(&names.0);
        let id = loop {
            match n.queue.pop_front() {
                Some(id) => break id,
                None => n = names.1.wait(n).unwrap_or_else(|e| e.into_inner()),
            }
        };
        let (mut chat, mut projects) =
            (n.chats.get(&id).cloned().unwrap_or_default(), n.projects.clone());
        drop(n);
        // What does not come stays as it was.
        if let Ok(v) = ask(&["thread", "show", &id, "--json"]) {
            let (title, project) = (text(&v["thread"]["title"]), text(&v["thread"]["projectId"]));
            chat.title = or(title, &chat.title);
            if !project.is_empty()
                && !projects.contains_key(&project)
                && let Ok(all) = ask(&["project", "list", "--json"])
            {
                let named =
                    |p: &Value| Some((p["id"].as_str()?.into(), p["name"].as_str()?.into()));
                projects = list(&all).iter().filter_map(named).collect();
            }
            if let Some(game) = projects.get(&project) {
                chat.game = game.clone();
            }
            if let Ok(v) = ask(&["composer", "todos", "get", "--thread", &id, "--json"]) {
                let todos = list(&v["todos"]);
                chat.all = todos.len();
                chat.done = todos.iter().filter(|t| t["status"] == "completed").count();
            }
        }
        chat.read = now();
        let mut n = lock(&names.0);
        n.queue.retain(|q| *q != id);
        n.chats.insert(id, chat);
        (n.projects, n.turn) = (projects, n.turn + 1);
    }
}

/// A program without a window of its own: what it printed, or what it complained about. After 20 s it is left alone,
/// and eight that hang are enough.
fn run(program: &str, args: &[&str], home: Option<&Path>) -> Result<String, String> {
    static RUN: AtomicUsize = AtomicUsize::new(0);
    let mut c = command(program, args);
    if let Some(home) = home {
        c.env("KIT_HOME", home);
    }
    if RUN.fetch_add(1, SeqCst) >= 8 {
        RUN.fetch_sub(1, SeqCst);
        return Err("too much at once".into());
    }
    let (tell, told) = mpsc::channel();
    let went = std::thread::Builder::new().spawn(move || {
        let out = c.output();
        RUN.fetch_sub(1, SeqCst);
        let _ = tell.send(out);
    });
    if went.is_err() {
        RUN.fetch_sub(1, SeqCst);
    }
    printed(program, told.recv_timeout(Duration::from_secs(20)).map_err(|_| "no answer in 20 s")?)
}
fn command(program: &str, args: &[&str]) -> Command {
    let mut c = Command::new(program);
    c.args(args).stdin(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000); // CREATE_NO_WINDOW
    c
}
fn printed(program: &str, out: std::io::Result<Output>) -> Result<String, String> {
    let out = out.map_err(|e| format!("{program}: {e}"))?;
    let text = |b: &[u8]| String::from_utf8_lossy(b).trim().to_string();
    if out.status.success() {
        return Ok(text(&out.stdout));
    }
    let said = [text(&out.stderr), text(&out.stdout)].into_iter().find(|t| !t.is_empty());
    Err(said.unwrap_or(format!("{program} failed")))
}
pub fn room_cli(args: &[&str]) -> Result<Value, String> {
    serde_json::from_str(&run("room-cli.cmd", args, None)?).map_err(|e| e.to_string())
}

// ---- Several Roblox clients at once

/// The switches of the tool `live`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Switch {
    /// On: whatever he opens in Roblox runs beside its test players.
    Several,
    /// On: test players that start from then on open in a window, not hidden.
    Window,
}
/// One of them, turned on or off.
pub type Turn = (Switch, bool);
/// How `live` stands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Guard {
    /// `None`: it has never said.
    pub on: Option<bool>,
    /// `None`: this `live` has no such switch, and sends no account by a link either.
    pub window: Option<bool>,
    pub says: String,
    /// The test players that run now.
    pub players: usize,
    /// The sign-in window for a new account is open.
    pub signing: bool,
    /// The test accounts. `None`: this `live` does not know of any yet.
    pub accounts: Option<Vec<Account>>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Account {
    pub id: u64,
    pub name: String,
    /// What it does now, in words.
    pub does: String,
    pub out: bool,
    pub free: bool,
    /// He sent it into its game by a link, and no agent works in it.
    pub joined: bool,
    /// Its sign-in window is open.
    pub signing: bool,
    /// Since when its game is open. 0: none is.
    pub since: i64,
    /// Whose it is now: the last part of the folder the call came from.
    pub folder: String,
}
fn live_exe() -> Option<String> {
    let local = std::env::var_os("LOCALAPPDATA").filter(|d| !d.is_empty())?;
    let live = Path::new(&local).join("live");
    let exe = ["rbx.exe", "live.exe"]
        .map(|name| live.join(name))
        .into_iter()
        .find(|exe| exe.is_file())?;
    Some(exe.to_string_lossy().into_owned())
}
/// Opens the window in which he signs in a new account, or this one again. Back only when that is closed, minutes
/// later: it needs a thread of its own, and `run` with its 20 s and its eight at once is not for it.
pub fn login(who: Option<u64>) -> Result<(), String> {
    long(who, &["login"])
}
/// Sends this account into the game of `link`. Back when it is there or was refused: 10 to 100 s.
pub fn join(id: u64, link: &str) -> Result<(), String> {
    long(Some(id), &["join", link])
}
/// Takes it out of its game again: up to 45 s.
pub fn leave(id: u64) -> Result<(), String> {
    long(Some(id), &["stop"])
}
fn long(who: Option<u64>, what: &[&str]) -> Result<(), String> {
    let live = live_exe().ok_or("rbx is not installed: https://github.com/foodcel/rbx")?;
    let id = who.map(|id| id.to_string());
    let of: &[&str] = if let Some(id) = &id { &["--as", id] } else { &[] };
    let args = [of, what, &["--json"]].concat();
    let said = printed(&live, command(&live, &args).output());
    answer(&said).map(drop).map_err(|why| upper(&why))
}
/// What he copied, if it can lead into a game: a link, or the number of a place. All else stays unread, for it may be a password.
pub fn link(copied: &str) -> Option<&str> {
    let t = copied.trim();
    let leads = ["http://", "https://", "roblox://"].iter().any(|s| t.starts_with(s));
    let number = !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    let short = t.chars().count() <= 500 && !t.contains(char::is_control);
    ((leads || number) && short).then_some(t)
}
/// Asks `live` how it stands, or turns one of its switches. Nothing where that tool is not installed.
pub fn live(turn: Option<Turn>) -> Option<Result<Guard, String>> {
    let live = live_exe()?;
    let on = |on| if on { "on" } else { "off" };
    let args: &[&str] = match turn {
        None => &["guard", "--json"],
        Some((Switch::Several, to)) => &["guard", on(to), "--json"],
        Some((Switch::Window, to)) => &["window", on(to), "--json"],
    };
    // What did not work is in its answer too, with an exit code.
    Some(guard(&run(&live, args, None)))
}
fn answer(said: &Result<String, String>) -> Result<Value, String> {
    let (Ok(text) | Err(text)) = said;
    let v: Value = serde_json::from_str(text).unwrap_or_default();
    if v["verdict"] == "OK" {
        return Ok(v);
    }
    let why = v["why"].as_str().map(String::from);
    Err(why.or(said.clone().err()).unwrap_or("live: no answer to read".into()))
}
fn guard(said: &Result<String, String>) -> Result<Guard, String> {
    let v = answer(said)?;
    let on = v["on"].as_bool().ok_or("live: no answer to read")?;
    let players = v["players"].as_array().map_or(0, Vec::len);
    let says = match (v["state"].as_str(), players) {
        (Some("waiting"), _) => "Close Roblox once, then it works".into(),
        (_, 0) => String::new(),
        (_, 1) => "1 test player runs".into(),
        (_, n) => format!("{n} test players run"),
    };
    let accounts = v["accounts"].as_array().map(|all| all.iter().filter_map(account).collect());
    let (window, signing) = (v["window"].as_bool(), v["signing_in"] == true);
    Ok(Guard { on: Some(on), window, says, players, signing, accounts })
}
/// Without a number there is nothing to sign in.
fn account(v: &Value) -> Option<Account> {
    let id = v["id"].as_u64()?;
    // Names come from Roblox: one line, whatever is in them.
    let line = |v: &Value| text(v).split_whitespace().collect::<Vec<_>>().join(" ");
    let (state, game) = (line(&v["state"]), line(&v["game"]));
    let works = v["works"] == true;
    let joined = state == "playing" && !works && v["joined"] == true;
    let does = match (&*state, works, &*game) {
        _ if joined && game.is_empty() => "In its game".into(),
        _ if joined => format!("In {game}"),
        ("playing", true, "") => "Playing".into(),
        ("playing", true, game) => format!("Playing {game}"),
        ("playing", false, "") => "Open, nothing to do".into(),
        ("playing", false, game) => format!("Open in {game}, nothing to do"),
        ("starting", ..) => "Starts".into(),
        ("out", ..) => "Signed out".into(),
        _ => upper(&state),
    };
    let (open, used) = (state == "playing", ["playing", "starting"].contains(&&*state));
    let folder = line(&v["folder"]);
    let folder = folder.split(['/', '\\']).rfind(|part| used && !part.is_empty());
    Some(Account {
        id,
        name: Some(line(&v["name"])).filter(|n| !n.is_empty()).unwrap_or(format!("Account {id}")),
        does,
        out: state == "out",
        free: state == "free",
        joined,
        signing: state == "signing in",
        since: if open { time(&v["since"]).min(now()) } else { 0 },
        folder: folder.unwrap_or_default().into(),
    })
}

// ---- Games from a shop

/// Into which folders the shops put their games.
const SHOPS: [(&str, &str); 9] = [
    (r"\steamapps\common\", "Steam"),
    (r"\epic games\", "Epic Games"),
    (r"\gog galaxy\games\", "GOG"),
    (r"\gog games\", "GOG"),
    (r"\xboxgames\", "Xbox"),
    (r"\ea games\", "EA"),
    (r"\ubisoft game launcher\games\", "Ubisoft"),
    (r"\riot games\", "Riot Games"),
    (r"\rockstar games\", "Rockstar Games"),
];
/// The shops' own programs, beside the games in some of those folders. They may show a sign-in.
const NO_GAMES: [&str; 3] = ["Launcher", "Riot Client", "Social Club"];
/// Which game a program is, by the folder it lies in, and out of which shop. Any other program: none.
pub fn bought(path: &str) -> Option<(&str, &'static str)> {
    let low = path.to_ascii_lowercase();
    SHOPS.iter().find_map(|(dir, shop)| {
        let (name, _) = path[low.find(dir)? + dir.len()..].split_once('\\')?;
        (!NO_GAMES.contains(&name)).then_some((name, *shop))
    })
}
/// `film`: it can be filmed. Else its agent puts what it shows just now into `pictures`, as `<number of the program>.jpg`. One from before it
/// began is of another program.
pub fn game(pictures: &Path, (pid, path, since, film): (u32, String, i64, bool)) -> Option<Job> {
    let (name, shop) = bought(&path)?;
    let path = pictures.join(format!("{pid}.jpg"));
    let made =
        fs::metadata(&path).ok().and_then(|m| m.modified().ok()?.duration_since(UNIX_EPOCH).ok());
    let at = made.map_or(0, |t| t.as_millis() as i64);
    let picture = match film {
        true => Some(Picture { path: PathBuf::new(), at: since, before: false, film: pid }),
        false => (at >= since).then_some(Picture { path, at, before: false, film: 0 }),
    };
    Some(Job {
        id: 3 * PLAYER + u64::from(pid),
        title: name.into(),
        game: shop.into(),
        does: "Plays".into(),
        since,
        pictures: picture.into_iter().collect(),
        ..Default::default()
    })
}
#[cfg(windows)]
use crate::film::hidden;
#[cfg(not(windows))]
fn hidden() -> Vec<(u32, String, i64, bool)> {
    vec![]
}

// ---- This PC

/// Memory in GB, and the processors' time since the start of Windows: two of them make a share.
pub struct Pc {
    pub total: f64,
    pub free: f64,
    pub busy: u64,
    pub all: u64,
    pub cores: usize,
}
#[cfg(windows)]
pub fn pc() -> Option<Pc> {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows::Win32::System::Threading::GetSystemTimes;
    let mut m =
        MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let [mut idle, mut kernel, mut user] = [FILETIME::default(); 3];
    unsafe {
        GlobalMemoryStatusEx(&mut m).ok()?;
        GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).ok()?;
    }
    let gb = |b: u64| b as f64 / (1u64 << 30) as f64;
    let ticks = |t: FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
    let all = ticks(kernel) + ticks(user); // the kernel's time holds the idle time
    Some(Pc {
        total: gb(m.ullTotalPhys),
        free: gb(m.ullAvailPhys),
        busy: all.saturating_sub(ticks(idle)),
        all,
        cores: std::thread::available_parallelism().ok()?.get(),
    })
}
#[cfg(not(windows))]
pub fn pc() -> Option<Pc> {
    None
}

/// When, GB in use, % busy, GB of the Studios, % of the Studios.
type Point = [f64; 5];
fn points(v: &Value) -> Vec<Point> {
    let all = list(v).iter().map(|p| std::array::from_fn(|i| num(&p[i])));
    all.filter(|p: &Point| p[0] > 0.0).collect()
}
/// Today's points in steps of five minutes.
fn bins(points: &[Point], now: i64, zone: i64) -> Vec<Bin> {
    let midnight = (now + zone).div_euclid(DAY) * DAY - zone;
    let mut all: Vec<(Bin, f64)> = Vec::new();
    for p in points.iter().filter(|p| (midnight..=now).contains(&(p[0] as i64))) {
        let at = (p[0] as i64).div_euclid(STEP) * STEP;
        if all.last().is_none_or(|b| b.0.at != at) {
            all.push((Bin { at, ..Default::default() }, 0.0));
        }
        if let Some((b, n)) = all.last_mut() {
            b.used += p[1];
            b.cpu += p[2];
            b.studios += p[3];
            b.studios_cpu += p[4];
            *n += 1.0;
        }
    }
    // A few seconds of the step that still runs would bend the edge; but a new graph begins at once.
    let begin = all.first().map_or(0, |b| b.0.at);
    let end =
        (now.div_euclid(STEP) * STEP).max(begin + HOUR).min((now - STEP).max(begin + 2 * STEP));
    all.into_iter()
        .filter(|(b, _)| b.at < end)
        .map(|(b, n)| {
            let (used, cpu) = (b.used / n, b.cpu / n);
            let (studios, studios_cpu) = ((b.studios / n).min(used), (b.studios_cpu / n).min(cpu));
            Bin { at: b.at, used, cpu, studios, studios_cpu }
        })
        .collect()
}

/// Where this window keeps what is its own: never in kit's folder.
fn own_file() -> Option<PathBuf> {
    let dir = std::env::var_os("LOCALAPPDATA").filter(|d| !d.is_empty())?;
    Some(Path::new(&dir).join("studio-kit").join("known.json"))
}
/// The folder of the tool that runs jobs in the Roblox Player. It writes the same files as kit does (player.md).
pub fn player_home(kit: &Path) -> PathBuf {
    let set = |name| std::env::var_os(name).filter(|d| !d.is_empty()).map(PathBuf::from);
    let home = set("KIT_PLAYER_HOME").or_else(|| Some(set("LOCALAPPDATA")?.join("kit-player")));
    // Kit's own folder is never the player's: its pause would be kit's. Then it is one that is not there.
    let real = |home: &Path| fs::canonicalize(home).unwrap_or(home.into());
    home.filter(|home| real(home) != real(kit)).unwrap_or_else(|| kit.join("kit-player"))
}
fn write_whole(file: &Path, what: &Value) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    let part = file.with_extension("part");
    fs::write(&part, what.to_string())?;
    fs::rename(part, file)
}

// ---- All of it, once a second

/// `call.json` and the steps never change: each is read once.
#[derive(Clone, Default)]
struct Call {
    key: String,
    title: String,
    chat: String,
    folder: String,
    sent: i64,
    nth: usize,
    steps: Option<Vec<String>>,
}

#[derive(Default)]
pub struct Reader {
    /// This is the Roblox Player's folder.
    player: bool,
    home: PathBuf,
    /// The last whole state, and when it was read (0: never).
    last: Data,
    good: i64,
    calls: HashMap<u64, Call>,
    /// The questions of the jobs in the line.
    asked: HashMap<u64, Value>,
    day: Day,
    names: Shared,
    /// Of what `last.finished` was made.
    made: (PathBuf, i64, u64, u64, Vec<(String, Stuck)>),
    own: Option<PathBuf>,
    /// The turn of `names` that is in `own`.
    kept: u64,
    points: Vec<Point>,
    before: Option<Pc>,
    measured: i64,
    /// The job of `last.open` when its answer has been read: that never changes.
    opened: u64,
    /// `example.json` as it was read last.
    example: Option<(SystemTime, u64)>,
    /// Who is open without a job, since when.
    free: HashMap<u64, i64>,
}

impl Reader {
    pub fn new(home: PathBuf) -> Self {
        // An example brings its own names and hours, and never gets into those of this PC.
        let own = if home.join("example.json").exists() { None } else { own_file() };
        Self::with(home, own)
    }
    /// The second folder, of the tool that runs jobs in the Roblox Player (player.md). The same chats work in both, so
    /// both know them by the names that this one asks for and keeps.
    pub fn player(&self, home: PathBuf) -> Self {
        let day = Day { player: true, ..Default::default() };
        Reader { player: true, home, day, names: self.names.clone(), ..Default::default() }
    }
    fn with(home: PathBuf, own: Option<PathBuf>) -> Self {
        let mut r = Reader { home, own, ..Default::default() };
        r.last.load.cpu = -1.0;
        let known = r.own.as_ref().and_then(|f| json(f).ok()?).unwrap_or_default();
        r.points = points(&known["points"]);
        r.last.load.stay_free = num(&known["free"]);
        let chat = |c: &Value| {
            let n = |k: &str| num(&c[k]) as usize;
            let (title, game) = (text(&c["title"]), text(&c["game"]));
            Some((
                c["id"].as_str()?.into(),
                Chat { title, game, done: n("done"), all: n("all"), read: time(&c["read"]) },
            ))
        };
        lock(&r.names.0).chats = list(&known["chats"]).iter().filter_map(chat).collect();
        r
    }

    /// `open`: the job that is open. A read that fails keeps what was known.
    pub fn read(&mut self, now: i64, zone: i64, open: Option<u64>) -> Data {
        match self.fresh(now, zone, open) {
            Ok(d) => (self.last, self.good) = (d, now),
            Err(e) => {
                let d = &mut self.last;
                d.ended.retain(|j| now - j.at < STAYS);
                if self.good == 0 || (now - self.good).abs() > 5000 {
                    let title = if self.player {
                        "The Roblox Player's folder cannot be read"
                    } else {
                        "kit's folder cannot be read"
                    };
                    d.player = self.player;
                    d.needs.retain(|n| n.title != title);
                    d.needs
                        .insert(0, Need { title: title.into(), text: e.clone(), go: Go::Nowhere });
                    d.asks.iter_mut().for_each(|a| a.tests.silent = true);
                    d.error = e;
                }
            }
        }
        self.last.clone()
    }

    fn fresh(&mut self, now: i64, zone: i64, open: Option<u64>) -> Result<Data, String> {
        self.read_example();
        let player = self.player;
        let said = json(&self.home.join("now.json"))?.unwrap_or_default();
        let mut line: Vec<u64> = match fs::read_dir(self.home.join("line")) {
            Ok(all) => all
                .map(|f| f.map(|f| f.file_name().to_string_lossy().parse().unwrap_or(0)))
                .map(|n| n.map(|n| number(n, player)))
                .collect::<Result<_, _>>()
                .map_err(|e| format!("line: {e}"))?,
            Err(e) if e.kind() == ErrorKind::NotFound => vec![],
            Err(e) => return Err(format!("line: {e}")),
        };
        line.retain(|n| *n > 0);
        line.sort();
        let paused = there(&self.home.join("pause"))?;
        // After now.json: who has just ended has his result in there.
        let file = self.home.join("days").join(format!("{}.jsonl", date(now + zone)));
        self.day.more(file, zone).map_err(|e| format!("today's file: {e}"))?;

        // `line` holds every job without an answer, so a job the hub forgot shows too.
        let old = (now - time(&said["at"])).abs() > STALE;
        let hub = |k: &str| if old { &[][..] } else { list(&said[k]) };
        let mut had = std::mem::take(&mut self.asked);
        let mut asking = vec![];
        // Only kit asks: a publish goes through it alone.
        for &id in if player { &[][..] } else { &line[..] } {
            let dir = self.dir(id);
            let asks = json(&dir.join("asks")).unwrap_or_else(|_| had.remove(&id));
            if let Some(a) = asks.filter(Value::is_object) {
                if !dir.join("yes").exists() && !dir.join("no").exists() {
                    asking.push((id, a.clone()));
                }
                self.asked.insert(id, a);
            }
        }
        let stuck: Vec<(String, Stuck)> =
            self.day.stuck(now).into_iter().map(|(p, s)| (p.run.key.clone(), s)).collect();
        let (mut running, mut held, mut seen) = (vec![], vec![], HashSet::new());
        let free = if player { self.free(now, hub("studios")) } else { vec![] };
        let of = |v: &Value| number(time(&v["job"]), player);
        for (i, s) in (1..).zip(hub("studios")).filter(|(_, s)| s["state"] != "closes") {
            let id = of(s);
            if id > 0 && seen.insert(id) {
                let player = if player { player_name(i, s) } else { String::new() };
                let job = Job { player, ..self.job(id, s, &stuck) };
                if s["state"] == "held" { held.push(job) } else { running.push(job) }
            }
        }
        running
            .sort_by(|a, b| in_order(&a.game, &b.game).then((a.since, a.id).cmp(&(b.since, b.id))));

        let busy: HashSet<u64> = hub("studios").iter().map(of).collect();
        let whys: HashMap<u64, &str> =
            hub("waiting").iter().map(|w| (of(w), w["why"].as_str().unwrap_or(""))).collect();
        let (mut waiting, mut stale): (Vec<Waits>, _) = (vec![], false);
        for id in line {
            let call = self.call(id);
            if busy.contains(&id)
                || asking.iter().any(|a| a.0 == id)
                || !(old || whys.contains_key(&id) || now - call.sent > STALE)
                || (!whys.contains_key(&id) && self.answered_now(id))
            {
                continue;
            }
            // A call starts the hub itself: only a job that has waited 10 s says that nobody came.
            stale |= old && !paused && now - call.sent > STALE;
            let on = match whys.get(&id) {
                _ if paused => "until you resume".into(),
                Some(why) if player => lacks(why).replace("Studio", "Roblox Player"),
                Some(why) => lacks(why),
                None if player => "for the player's tool to start".into(),
                None => "for kit to start".into(),
            };
            let (chat, game) = self.named(&call.chat);
            let job = Waiting { id, title: call.title, chat, game, since: call.sent };
            match waiting.iter_mut().find(|w| w.on == on) {
                Some(w) => w.jobs.push(job),
                None => waiting.push(Waits { on, jobs: vec![job] }),
            }
        }
        let stale = stale.then(|| time(&said["at"]));

        // Who ran a moment ago and has left a result stays a little. (He stopped it: it just goes.)
        let mut ended = std::mem::take(&mut self.last.ended);
        if now - self.good < 5000 {
            for job in self.last.running.iter().filter(|j| running.iter().all(|r| r.id != j.id)) {
                if let Some(run) = self.day.last.iter().rev().find(|r| r.id == job.id) {
                    let run = Run { chat: job.chat.clone(), game: job.game.clone(), ..run.clone() };
                    let mut job = job.clone();
                    job.pictures.iter_mut().for_each(|p| p.film = 0);
                    job.pictures.retain(|p| !p.no_file());
                    ended.push(Ended { job, at: now, run });
                }
            }
        }
        ended.retain(|j| now - j.at < STAYS && running.iter().all(|r| r.id != j.job.id));
        ended.drain(..ended.len().saturating_sub(3));

        let finished = self.finished(&stuck);
        // While a job asks, kit writes every second: when it does not, nobody would hear a yes, also when nothing waits.
        let asks: Vec<Ask> =
            asking.iter().map(|(id, a)| self.ask(*id, a, &running, &finished, old)).collect();
        let games = self.games(&running, &asks, &stuck);
        let at = |t: i64| clock(t + zone);
        let nowhere = |title: String, text| Need { title, text, go: Go::Nowhere };
        let mut needs = vec![];
        if let Some(t) = stale {
            let since = if t > 0 { format!("since {}, ", at(t)) } else { "".into() };
            let who = if player { "The Roblox Player's tool" } else { "kit" };
            needs.push(nowhere(format!("{who} does not answer"), format!("{since}and jobs wait")));
        }
        for t in hub("trouble") {
            let say = text(&t["say"]);
            // Whatever has happened there, this helps; kit's own sentence is too long for the bar.
            let say = if say.starts_with(HIS_TURN) {
                "Open Roblox Studio and sign in with your usual account".into()
            } else {
                say
            };
            needs.push(nowhere(say, format!("since {}", at(time(&t["since"])))));
        }
        for a in &asks {
            let wants = match &*a.what {
                "publish" => "wants to publish".into(),
                "draft" => "wants to save a version on Roblox, not live".into(),
                "cloud" => "wants to run in Roblox's cloud".into(),
                other => format!("asks: {other}"),
            };
            let title = format!("{} {wants}", a.called);
            // What kit has seen itself goes before what the agent says.
            let text = match a.tests.failing.len() {
                0 if a.tests.any && !a.tests.silent => {
                    let far = if a.tests.running > 0 {
                        "Its jobs pass so far"
                    } else {
                        "None of its jobs fail"
                    };
                    far.into()
                }
                0 => a.say.clone(),
                1 => "1 of its jobs still fails".into(),
                n => format!("{n} of its jobs still fail"),
            };
            needs.push(Need { title, text, go: Go::Review(a.id) });
        }

        let sum = |k: &str| {
            let all = if stale.is_some() { &[][..] } else { hub("studios") };
            all.iter().map(|s| num(&s[k])).sum::<f64>()
        };
        let stays = hub("waiting").iter().find_map(|w| {
            let (n, _) = w["why"].as_str()?.split_once(" stay free")?;
            n.rsplit(' ').next()?.parse::<f64>().ok()
        });
        // This PC is measured once, for both.
        let load = if player {
            Load::default()
        } else {
            self.load(now, zone, (sum("gb"), sum("cpu")), stays)
        };
        let open = open
            .filter(|id| running.iter().all(|j| j.id != *id))
            .and_then(|id| self.open(id, finished.iter().chain(ended.iter().map(|e| &e.run))));

        let at_work = running.iter().chain(&held).map(|j| j.id);
        let in_line = waiting.iter().flat_map(|w| w.jobs.iter().map(|j| j.id));
        let ids: Vec<u64> = at_work.chain(in_line).chain(asks.iter().map(|a| a.id)).collect();
        let busy = ids.into_iter().map(|id| self.call(id).chat).collect();
        self.want(now, busy);
        Ok(Data {
            there: there(&self.home)?,
            player,
            error: String::new(),
            paused,
            stale,
            running,
            held,
            free,
            others: vec![],
            ended,
            waiting,
            needs,
            asks,
            finished,
            runs: self.day.runs,
            fails: self.day.fails,
            games,
            load,
            open,
            zone,
        })
    }

    fn dir(&self, id: u64) -> PathBuf {
        self.home.join("jobs").join(in_files(id).to_string())
    }

    fn call(&mut self, id: u64) -> Call {
        if let Some(c) = self.calls.get(&id) {
            return c.clone();
        }
        let v = json(&self.dir(id).join("call.json")).ok().flatten().filter(Value::is_object);
        let whole = v.is_some();
        let v = v.unwrap_or_default();
        let (title, chat) =
            (or(text(&v["title"]), &format!("Job {}", in_files(id))), text(&v["chat"]));
        let call = Call {
            key: key(&chat, &v, &title),
            title,
            chat,
            folder: folder(&v["cwd"]),
            sent: time(&v["sent"]),
            nth: num(&v["nth_job"]) as usize,
            steps: None,
        };
        if whole {
            if self.calls.len() > 2000 {
                self.calls.clear();
            }
            self.calls.insert(id, call.clone());
        }
        call
    }
    fn steps(&mut self, id: u64) -> Vec<String> {
        let call = self.call(id);
        if let Some(s) = call.steps {
            return s;
        }
        let Ok(code) = fs::read(self.dir(id).join("job.luau")) else { return vec![] };
        let steps = steps(&String::from_utf8_lossy(&code), call.nth);
        if let Some(c) = self.calls.get_mut(&id) {
            c.steps = Some(steps.clone());
        }
        steps
    }
    /// What the owner calls a chat and its project. A chat nobody knows has no name.
    fn named(&self, chat: &str) -> (String, String) {
        let n = lock(&self.names.0);
        n.chats
            .get(chat)
            .map_or(("".into(), OTHER.into()), |c| (c.title.clone(), or(c.game.clone(), OTHER)))
    }

    /// Who is open without a job. When it began is what the tool says, or when it was first seen so.
    fn free(&mut self, now: i64, players: &[Value]) -> Vec<Job> {
        let (had, mut all) = (std::mem::take(&mut self.free), vec![]);
        for (i, s) in (1..).zip(players) {
            let n = number(Some(time(&s["pid"])).filter(|n| *n > 0).unwrap_or(i), true);
            let id = PLAYER + n;
            let works = time(&s["job"]) > 0 || s["state"] == "closes";
            if works || n == 0 || self.free.contains_key(&id) {
                continue;
            }
            let said = Some(time(&s["since"])).filter(|t| *t > 0).unwrap_or(now);
            let since = had.get(&id).map_or(said, |t| said.min(*t));
            self.free.insert(id, since);
            all.push(Job {
                id,
                player: player_name(i, s),
                title: "Open, nothing to do".into(),
                game: FREE.into(),
                since,
                gb: round(num(&s["gb"]), 10.0),
                ..Default::default()
            });
        }
        all
    }
    fn job(&mut self, id: u64, s: &Value, stuck: &[(String, Stuck)]) -> Job {
        let (call, steps) = (self.call(id), self.steps(id));
        let (chat, game) = self.named(&call.chat);
        let does = match s["state"].as_str() {
            Some("starts") if self.player => "Roblox starts",
            Some("starts") => "Studio starts",
            Some("plays") => "plays",
            _ if self.player => "the game opens",
            _ => "the place opens",
        };
        let (at, of, does) = step(&or(text(&s["part"]), does));
        let before = self.day.jobs.get(&call.key).and_then(|p| p.run.picture.clone());
        let mut own = own_pictures(&self.dir(id));
        own.drain(..own.len().saturating_sub(2));
        // From its first picture on, not only once it "plays": that is said when the agent's helper answers, and in a public game there is none.
        // Never while its job measures frames: a look costs it some.
        if self.player && s["still"] != true {
            let film = time(&s["pid"]) as u32;
            own.iter_mut().for_each(|p| p.film = film);
            // `rbx` does not always get a picture made: who plays is filmed without one.
            if own.is_empty() && s["state"] == "plays" && s["still"] == false {
                own.push(Picture { at: time(&s["since"]), film, ..Default::default() });
            }
        }
        let before = before.filter(|p| p.path.exists()).map(|p| Picture { before: true, ..p });
        Job {
            id,
            title: call.title,
            chat,
            game,
            folder: call.folder,
            does,
            at,
            of,
            steps,
            since: Some(time(&s["since"])).filter(|t| *t > 0).unwrap_or(call.sent),
            player: String::new(),
            gb: round(num(&s["gb"]), 10.0),
            stuck: stuck.iter().find(|x| x.0 == call.key).map(|x| x.1.clone()),
            pictures: before.into_iter().chain(own).collect(),
            key: call.key,
        }
    }

    fn finished(&mut self, stuck: &[(String, Stuck)]) -> Arc<Vec<Run>> {
        let made = (
            self.day.file.clone(),
            self.day.zone,
            self.day.read,
            lock(&self.names.0).turn,
            stuck.to_vec(),
        );
        if made == self.made {
            return self.last.finished.clone();
        }
        let named = |p: &Past| {
            let ((chat, game), key) = (self.named(&p.chat), &p.run.key);
            let stuck = stuck.iter().find(|x| x.0 == *key).map(|x| x.1.clone());
            Run { chat, game, stuck, ..p.run.clone() }
        };
        let mut all: Vec<Run> = self.day.jobs.values().map(named).collect();
        all.sort_by_key(|r| Reverse((r.at, r.id)));
        self.made = made;
        Arc::new(all)
    }

    fn games(&self, running: &[Job], asks: &[Ask], stuck: &[(String, Stuck)]) -> Vec<Game> {
        fn of<'a>(
            all: &'a mut HashMap<String, (Game, HashSet<String>)>,
            name: String,
            chat: &str,
        ) -> &'a mut Game {
            let (g, chats) = all.entry(name).or_default();
            chats.insert(chat.into());
            g
        }
        let mut all = HashMap::new();
        let chat = |id: &u64| self.calls.get(id).map_or("", |c| &*c.chat);
        for (id, c) in &self.day.chats {
            let g = of(&mut all, self.named(id).1, id);
            (g.runs, g.ms) = (g.runs + c.done, g.ms + c.ms);
        }
        for j in running {
            of(&mut all, j.game.clone(), chat(&j.id)).running.push(j.id);
        }
        for a in asks {
            of(&mut all, a.game.clone(), chat(&a.id)).asks = Some(a.id);
        }
        // The one that failed most stands for its game.
        let mut worst: Vec<_> = stuck.iter().collect();
        worst.sort_by_key(|s| s.1.n);
        for (key, _) in worst {
            if let Some(p) = self.day.jobs.get(key) {
                of(&mut all, self.named(&p.chat).1, &p.chat).stuck = Some(key.clone());
            }
        }
        let names = lock(&self.names.0);
        let mut all: Vec<Game> = all
            .into_iter()
            .map(|(name, (g, chats))| {
                let todos = chats.iter().filter_map(|c| names.chats.get(c));
                let (done, all) = todos.fold((0, 0), |n, c| (n.0 + c.done, n.1 + c.all));
                Game { name, chats: chats.len(), done, all, ..g }
            })
            .collect();
        all.sort_by(|a, b| in_order(&a.name, &b.name));
        all
    }

    /// The owner's answer is a few seconds old: kit is about to take the job on, it does not wait in line.
    fn answered_now(&self, id: u64) -> bool {
        let new = |n| {
            let at = fs::metadata(self.dir(id).join(n)).and_then(|m| m.modified());
            at.is_ok_and(|t| t.elapsed().map_or(true, |e| e.as_millis() < STALE as u128))
        };
        self.asked.contains_key(&id) && (new("yes") || new("no"))
    }
    fn ask(&mut self, id: u64, a: &Value, running: &[Job], today: &[Run], silent: bool) -> Ask {
        let call = self.call(id);
        let (chat, game) = self.named(&call.chat);
        // By its folder, which is the exact one, in the game's spelling when both say the same.
        let plain =
            |t: &str| t.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
        let called = if plain(&game) == plain(&call.folder) { &game } else { &call.folder };
        let to = place(&a["place"]);
        let published = self.day.published.iter().rev().find(|p| p.0 == to);
        let since = published.map_or(0, |p| p.1);
        // To Windows Town and town are one folder.
        let same = |f: &str| f.eq_ignore_ascii_case(&call.folder);
        let mine: Vec<&Run> = today.iter().filter(|r| same(&r.folder)).collect();
        let mut shots: Vec<_> =
            mine.iter().filter_map(|r| Some((r.ok, r.title.clone(), r.picture.clone()?))).collect();
        // What still fails first, if that run took one, then the newest.
        shots.sort_by_key(|s| (s.0 || s.2.before, Reverse(s.2.at)));
        let shots = shots.into_iter().map(|s| (s.1, s.2));
        Ask {
            id,
            title: call.title,
            chat,
            called: called.clone(),
            game,
            what: text(&a["what"]),
            place: to,
            say: text(&a["say"]),
            file: text(&a["file"]),
            since: call.sent,
            published: published.map(|p| (p.1, p.2.clone())),
            tests: Tests {
                silent,
                any: !mine.is_empty(),
                failing: mine.iter().filter(|r| !r.ok).fold(vec![], |mut all, r| {
                    if !all.contains(&r.title) {
                        all.push(r.title.clone());
                    }
                    all
                }),
                good: mine.iter().filter(|r| r.ok && r.failed_at > since).count(),
                running: running.iter().filter(|j| same(&j.folder)).count(),
            },
            shots: shots.filter(|s| s.1.path.exists()).take(3).collect(),
        }
    }

    fn open<'a>(&mut self, id: u64, mut runs: impl Iterator<Item = &'a Run>) -> Option<Open> {
        let run = runs.find(|r| r.id == id)?;
        if self.opened == id
            && let Some(o) = self.last.open.as_ref().filter(|o| o.id == id)
        {
            return Some(o.clone());
        }
        let dir = self.dir(id);
        let answer = json(&dir.join("answer.json")).ok().flatten();
        self.opened = if answer.is_some() { id } else { 0 };
        let answer = answer.unwrap_or_default();
        let parts = list(&answer["parts"]);
        let said: Vec<&str> =
            parts.iter().filter_map(|p| p["value"].as_str()).filter(|v| !v.is_empty()).collect();
        let steps = if run.ok { vec![] } else { self.steps(id) };
        let mut pictures = own_pictures(&dir);
        pictures.drain(..pictures.len().saturating_sub(2));
        if pictures.is_empty() {
            pictures.extend(run.picture.clone().filter(|p| p.path.exists()));
        }
        Some(Open {
            id,
            broke: broke(parts, &steps),
            steps,
            printed: cut(&said.join("\n")),
            pictures,
        })
    }

    /// This PC every 10 s, a point a minute. `studios`: their GB and cores now.
    fn load(&mut self, now: i64, zone: i64, studios: (f64, f64), free: Option<f64>) -> Load {
        let mut l = self.last.load.clone();
        l.stay_free = free.unwrap_or(l.stay_free);
        if self.example.is_some() {
            // Made up as a whole: a PC of the size its hours were made for.
            let last = self.points.last().copied().unwrap_or_default();
            (l.total, l.used, l.cpu, l.cores) = (32.0, last[1], last[2], 16);
        } else if l.cpu < 0.0 || (now - self.measured).abs() >= 10_000 {
            if let Some(p) = pc() {
                self.measure(&mut l, p, now, studios);
            }
        }
        l.studios = round(studios.0.min(l.used), 10.0);
        l.studios_cpu = (studios.1 / l.cores.max(1) as f64 * 100.0).min(l.cpu.max(0.0)).round();
        l.bins = bins(&self.points, now, zone);
        l
    }
    fn measure(&mut self, l: &mut Load, p: Pc, now: i64, studios: (f64, f64)) {
        if let Some(b) = self.before.as_ref().filter(|b| p.all > b.all) {
            l.cpu = p.busy.saturating_sub(b.busy) as f64 / (p.all - b.all) as f64 * 100.0;
        }
        (l.total, l.used, l.cores, self.measured) = (p.total, p.total - p.free, p.cores, now);
        let share = studios.1 / p.cores.max(1) as f64 * 100.0;
        self.before = Some(p);
        let last = self.points.last().map_or(0, |p| p[0] as i64);
        if l.cpu < 0.0 || (now - last).abs() < MINUTE {
            return;
        }
        // A clock that was set back leaves no points in the future.
        self.points.retain(|p| (now - DAY..=now).contains(&(p[0] as i64)));
        self.points.push([now as f64, l.used, l.cpu, studios.0, share].map(|v| round(v, 100.0)));
        self.keep(l.stay_free);
    }

    /// The chats at work are asked every two minutes, the others of today every half hour.
    fn want(&mut self, now: i64, busy: Vec<String>) {
        if self.example.is_some() {
            return;
        }
        let mut rest: Vec<_> = self.day.chats.iter().map(|(id, c)| (Reverse(c.last), id)).collect();
        rest.sort();
        let all = busy.iter().map(|c| (c, 2)).chain(rest.into_iter().map(|c| (c.1, 30)));
        let (mut n, mut seen) = (lock(&self.names.0), HashSet::new());
        let old =
            |id: &str, min| n.chats.get(id).is_none_or(|c| (now - c.read).abs() > min * MINUTE);
        let queue: Vec<String> = all
            .filter(|(id, min)| seen.insert(*id) && is_chat(id) && old(id, *min))
            .map(|(id, _)| id.clone())
            .collect();
        // One queue for both folders: the player's chats come behind kit's.
        if !self.player {
            n.queue.clear();
        }
        for id in queue {
            if !n.queue.contains(&id) {
                n.queue.push_back(id);
            }
        }
        self.names.1.notify_one();
        if n.queue.is_empty() && n.turn != self.kept {
            drop(n);
            self.keep(self.last.load.stay_free);
        }
    }
    /// What outlives the window: the points of 24 hours, and the 80 chats that were read last.
    fn keep(&mut self, free: f64) {
        let n = lock(&self.names.0);
        let mut chats: Vec<_> = n.chats.iter().collect();
        chats.sort_by_key(|c| Reverse(c.1.read));
        chats.truncate(80);
        let chats: Vec<Value> = chats
            .into_iter()
            .map(|(id, c)| json!({ "id": id, "title": c.title, "game": c.game, "done": c.done, "all": c.all, "read": c.read }))
            .collect();
        self.kept = n.turn;
        drop(n);
        if let Some(file) = &self.own {
            // Not written now: the next minute writes it.
            let _ =
                write_whole(file, &json!({ "points": self.points, "free": free, "chats": chats }));
        }
    }

    fn read_example(&mut self) {
        let file = self.home.join("example.json");
        let stamp = fs::metadata(&file).ok().and_then(|m| Some((m.modified().ok()?, m.len())));
        if stamp.is_none() || stamp == self.example {
            return;
        }
        let Ok(Some(v)) = json(&file) else { return };
        let mut n = lock(&self.names.0);
        for (id, c) in v["chats"].as_object().into_iter().flatten() {
            let (title, game) = (text(&c["title"]), text(&c["project"]));
            let (done, all) = (num(&c["done"]) as usize, num(&c["all"]) as usize);
            n.chats.insert(id.clone(), Chat { title, game, done, all: all.max(done), read: 0 });
        }
        n.turn += 1;
        (self.points, self.own, self.example) = (points(&v["pc"]), None, stamp);
    }

    /// Reads once a second on a thread of its own, and the names on a second one. `tell` gets every reading.
    pub fn watch(self, zone: fn() -> i64, mut tell: impl FnMut(Data) + Send + 'static) -> Watch {
        let (watch, names) = (Watch::default(), self.names.clone());
        if !self.player && !self.home.join("example.json").exists() {
            let names = names.clone();
            std::thread::spawn(move || ask_names(&names, room_cli));
        }
        let (mut reader, look) = (self, watch.0.clone());
        std::thread::spawn(move || {
            let (mut done, mut l) = (0, lock(&look.0));
            loop {
                if l.hidden {
                    lock(&names.0).queue.clear();
                    l = look.1.wait_while(l, |l| l.hidden).unwrap_or_else(|e| e.into_inner());
                }
                let (turn, open) = (l.turn, l.open);
                drop(l);
                let mut data = reader.read(now(), zone(), open);
                if reader.player {
                    let pictures = reader.home.with_file_name("kit-games");
                    data.others = hidden().into_iter().filter_map(|g| game(&pictures, g)).collect();
                }
                l = lock(&look.0);
                // He has clicked meanwhile: this reading is from before, the next one comes at once.
                if l.turn == turn {
                    done = turn;
                    drop(l);
                    tell(data);
                    l = lock(&look.0);
                }
                let wait = look.1.wait_timeout_while(l, Duration::from_secs(1), |l| l.turn == done);
                l = wait.unwrap_or_else(|e| e.into_inner()).0;
            }
        });
        watch
    }
}

#[derive(Default)]
struct Look {
    open: Option<u64>,
    hidden: bool,
    /// Counts up with every change.
    turn: u64,
}
/// Tells the reading thread what the window needs. Each of these reads again at once.
#[derive(Clone, Default)]
pub struct Watch(Arc<(Mutex<Look>, Condvar)>);
impl Watch {
    fn set(&self, f: impl FnOnce(&mut Look)) {
        let mut l = lock(&self.0.0);
        f(&mut l);
        l.turn += 1;
        self.0.1.notify_one();
    }
    pub fn open(&self, job: Option<u64>) {
        self.set(|l| l.open = job);
    }
    /// Nobody looks at a hidden window: nothing is read.
    pub fn hide(&self, hidden: bool) {
        self.set(|l| l.hidden = hidden);
    }
    /// After a click that changed something in kit's folder.
    pub fn again(&self) {
        self.set(|_| ());
    }
}

// ---- What he clicks

/// The owner's yes or no, once, for exactly what he was shown: the hub gets its own copy of the fingerprint.
pub fn respond(home: &Path, job: u64, yes: bool, shown: &Ask) -> Result<(), String> {
    let dir = home.join("jobs").join(job.to_string());
    let asks = json(&dir.join("asks"))?;
    if answered(&dir)? {
        return Err("this was answered already".into());
    }
    let asks = asks.filter(Value::is_object).ok_or("the job no longer asks")?;
    if there(&dir.join("answer.json"))? {
        return Err("the job no longer asks".into());
    }
    let file = text(&asks["file"]);
    if file.is_empty()
        || file != shown.file
        || place(&asks["place"]) != shown.place
        || text(&asks["what"]) != shown.what
    {
        return Err("the job asks for something else now, look again".into());
    }
    // The question may be an old picture on a phone that slept; and a yes that nobody hears now would count later.
    let hub = json(&home.join("now.json"))?.unwrap_or_default();
    if yes && (now() - time(&hub["at"])).abs() > STALE {
        return Err("kit does not answer right now, so nothing was sent".into());
    }
    write_answer(&dir, yes, &file)
}
fn answered(dir: &Path) -> Result<bool, String> {
    Ok(there(&dir.join("yes"))? || there(&dir.join("no"))?)
}
/// Whole in one move, and never over an answer that is there. One file for both answers: a yes and a no at once, from
/// here and from the board, cannot both begin.
// shortcut: a PC that dies between these lines leaves the file, and that one question can only be stopped; take over an old one if it ever happens.
fn write_answer(dir: &Path, yes: bool, file: &str) -> Result<(), String> {
    let part = dir.join("answer.part");
    let failed = |e: std::io::Error| match e.kind() {
        ErrorKind::AlreadyExists => "this was answered already".into(),
        _ => format!("the answer could not be written: {e}"),
    };
    let mut f =
        File::options().write(true).create_new(true).open(&part).map_err(|e| match e.kind() {
            ErrorKind::AlreadyExists => "another answer is on its way, look again".into(),
            _ => failed(e),
        })?;
    let written = f.write_all(file.as_bytes());
    drop(f);
    let done = written.map_err(failed).and_then(|()| {
        if answered(dir)? {
            return Err("this was answered already".into());
        }
        fs::hard_link(&part, dir.join(if yes { "yes" } else { "no" })).map_err(failed)
    });
    let _ = fs::remove_file(&part);
    done
}

/// Tells `rbx` whom the owner looks at just now: that one is not slowed down between two jobs. Nobody else reads it, so a write that fails is none.
pub fn watches(player: &Path, pid: u32) {
    let _ = fs::write(player.join("watch"), pid.to_string());
}

pub fn pause(home: &Path, on: bool) -> Result<(), String> {
    let file = home.join("pause");
    let done = if on { fs::write(file, "") } else { fs::remove_file(file) };
    match done {
        Err(e) if on || e.kind() != ErrorKind::NotFound => {
            Err(format!("the pause could not be changed: {e}"))
        }
        _ => Ok(()),
    }
}

/// By the very program that runs the jobs, in the folder that he sees: another kit on this PC may keep another one.
/// Waits for it, so not on the window's thread.
pub fn stop(home: &Path, job: u64) -> Result<(), String> {
    let now = json(&home.join("now.json"))?.unwrap_or_default();
    let kit = now["exe"].as_str().filter(|p| Path::new(p).is_absolute());
    let none = if is_player(job) { "the Roblox Player's tool" } else { "kit" };
    let job = in_files(job);
    let kit = kit.ok_or(format!("{none} is not running"))?;
    let said = run(kit, &["stop", &format!("j{job}")], Some(home));
    // To kit a stopped job is a failed one, and `stop` ends as that job does: its answer tells the two apart.
    let answer = json(&home.join("jobs").join(job.to_string()).join("answer.json"));
    let stopped = answer.is_ok_and(|a| text(&a.unwrap_or_default()["why"]).starts_with("stopped"));
    if stopped { Ok(()) } else { said.map(|_| ()) }
}

// ---- Words

/// What the tool calls the `i`th of its players, else its number.
fn player_name(i: i64, s: &Value) -> String {
    or(text(&s["name"]), &format!("Player {i}"))
}
/// So begins kit's sentence when only the owner can help (src/studio.rs).
const HIS_TURN: &str = "login: the owner has to look at Roblox Studio";
/// What the line waits for, out of kit's words.
fn lacks(why: &str) -> String {
    let (n, unit) = why
        .split_once("needs ")
        .and_then(|(_, w)| w.split_once(' '))
        .filter(|(n, _)| n.parse::<f64>().is_ok())
        .unwrap_or_default();
    if unit.starts_with("GB") {
        "for memory".into()
    } else if !n.contains('.') && ["more Studio", "more Player"].iter().any(|u| unit.starts_with(u))
    {
        "for a free Studio".into()
    } else if why.starts_with(HIS_TURN) {
        "for you to sign in to Studio".into()
    } else if why.starts_with("the processor") {
        "for the processor".into()
    } else if why.starts_with("its Studio starts") {
        if why.contains("slow") { "for a Studio, Roblox is slow" } else { "for a Studio to start" }
            .into()
    } else if why.starts_with("waits for the first job") {
        // It can be another place: kit takes one big new place at a time.
        let same = why.contains("same place");
        if same { "for the same place" } else { "for the first job on a big new place" }.into()
    } else {
        format!("({why})")
    }
}

/// `3 of 5: click "Buy"`: where a job is, how many steps it has, what it does.
fn step(part: &str) -> (usize, usize, String) {
    let cut = || {
        let (n, what) = part.split_once(": ")?;
        let (at, of) = n.split_once(" of ")?;
        Some((at.parse().ok()?, of.parse().ok()?, say(what)))
    };
    cut()
        .filter(|s: &(usize, usize, String)| s.0 >= 1 && s.0 <= s.1)
        .unwrap_or_else(|| (0, 0, upper(part)))
}

/// The steps of the `nth` job of a text: its lines that begin with `--@`.
fn steps(code: &str, nth: usize) -> Vec<String> {
    let (mut all, mut named) = (vec![Vec::new()], false);
    for w in code
        .lines()
        .filter_map(|l| l.trim().strip_prefix("--@"))
        .map(str::trim)
        .filter(|w| !w.is_empty())
    {
        if ["job", "title", "name"].contains(&word(w)) {
            if named || !all[0].is_empty() {
                all.push(Vec::new());
            }
            named = true;
        } else {
            if let Some(steps) = all.last_mut() {
                steps.push(say(w))
            }
        }
    }
    let nth = if nth < all.len() { nth } else { 0 };
    all.swap_remove(nth)
}

fn word(t: &str) -> &str {
    &t[..t.find(|c: char| !c.is_alphanumeric()).unwrap_or(t.len())]
}
pub fn upper(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// At which step a job failed: its answer names it by number and by its words. 0: it does not say, or two steps read the same.
fn broke(parts: &[Value], steps: &[String]) -> usize {
    let bad = parts.iter().find(|p| p["error"].as_str().is_some_and(|e| !e.is_empty()));
    let Some(p) = bad else { return 0 };
    let (n, what) = (num(&p["n"]) as usize, say(&text(&p["what"])));
    if n > 0 && steps.get(n - 1) == Some(&what) {
        return n;
    }
    let mut same = (1..).zip(steps).filter(|s| *s.1 == what);
    match (same.next(), same.next()) {
        (Some((i, _)), None) => i,
        _ => 0,
    }
}

/// kit's words for a step, as a person says them (`SAY` in page.js).
fn say(t: &str) -> String {
    let (w, rest) = (word(t), t[word(t).len()..].trim());
    let bare = rest.strip_prefix('"').unwrap_or(rest);
    let bare = bare.strip_suffix('"').unwrap_or(bare);
    let mut words = rest.split_whitespace();
    let (one, two) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    match w {
        "edit" | "change" | "build" => "Edits the place".into(),
        "until" | "waituntil" | "waitfor" => "Waits for a check".into(),
        "server" | "run" | "play" | "lua" | "luau" | "code" | "script" | "exec" | "eval"
        | "assert" | "check" | "expect" | "print" | "return" => {
            // What it waits for is code: nothing to read for the owner.
            let waits = rest.starts_with("until ");
            if waits { "Waits for a check" } else { "Runs a check on the server" }.into()
        }
        "client" | "local" | "localscript" => {
            let player = one.strip_prefix("player=");
            let more = if player.is_some() { rest[one.len()..].trim_start() } else { rest };
            let who = player.unwrap_or("1");
            if more.starts_with("until ") {
                return "Waits for a check".into();
            }
            format!("Runs a check as player {who}")
        }
        "game" | "start" | "launch" => {
            let n = rest.split_whitespace().find_map(|p| p.strip_prefix("players=")?.parse().ok());
            match n.unwrap_or(1u32) {
                0 | 1 => "Starts the game".into(),
                n => format!("Starts the game with {n} players"),
            }
        }
        "key" | "press" | "hold" | "keypress" | "keydown" | "move" | "walk" if !rest.is_empty() => {
            match apart(two) {
                Some(t) => format!("Holds {one} for {t}"),
                None => format!("Presses {one}"),
            }
        }
        "type" | "input" | "text" if !rest.is_empty() => format!("Types “{bare}”"),
        "click" | "tap" | "button" if !rest.is_empty() => format!("Clicks “{bare}”"),
        "hover" | "mouse" if !rest.is_empty() => format!("Points at “{bare}”"),
        "wait" | "sleep" | "delay" | "pause" => {
            format!("Waits {}", apart(one).unwrap_or(one.into())).trim_end().into()
        }
        "shot" | "screenshot" | "screen" | "picture" | "image" | "photo" | "capture"
        | "snapshot" | "look" => "Takes a picture".into(),
        "noerrors" | "errors" | "error" | "log" | "logs" | "console" | "output" => {
            "Looks for errors".into()
        }
        "save" | "store" | "write" => "Saves the place".into(),
        "keep" | "stay" => "Keeps the game open".into(),
        "diff" | "compare" => "Compares two places".into(),
        "tree" | "list" | "ls" | "outline" | "contents" | "explorer" | "dump" | "read"
        | "source" | "sources" | "scripts" | "hierarchy" => "Reads the place".into(),
        "pull" | "sync" => "Takes the edits home".into(),
        "publish" | "upload" | "deploy" => {
            if rest.contains("draft") { "Saves a draft on Roblox" } else { "Publishes" }.into()
        }
        "cloud" => "Runs in Roblox's cloud".into(),
        "studio" | "tool" | "mcp" if !rest.is_empty() => format!("Uses {}", one.replace('_', " ")),
        _ => upper(t),
    }
}
/// A time as it is read: "5s" is "5 s", "200ms" is "200 ms".
fn apart(t: &str) -> Option<String> {
    let n = t.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let fine = !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    (fine && ["s", "ms"].contains(&&t[n.len()..])).then(|| format!("{n} {}", &t[n.len()..]))
}

/// The order of games: as a person counts ("Level 2" before "Level 10"), then what has no name, then free players.
pub fn in_order(a: &str, b: &str) -> Ordering {
    fn parts(t: &str) -> Vec<(String, u64)> {
        let (mut all, mut rest) = (vec![], &*t.to_lowercase());
        while !rest.is_empty() {
            let text = rest.find(|c: char| c.is_ascii_digit()).unwrap_or(rest.len());
            let (word, more) = rest.split_at(text);
            let n = more.find(|c: char| !c.is_ascii_digit()).unwrap_or(more.len());
            all.push((word.into(), more[..n].parse().unwrap_or(0)));
            rest = &more[n..];
        }
        all
    }
    let last = |t: &str| [OTHER, FREE].iter().position(|l| *l == t);
    (last(a).cmp(&last(b))).then_with(|| parts(a).cmp(&parts(b))).then_with(|| a.cmp(b))
}

/// Year-month-day of a local time in ms (days to a date: Howard Hinnant's `civil_from_days`).
pub fn date(local: i64) -> String {
    let z = local.div_euclid(24 * HOUR) + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{}-{m:02}-{d:02}", yoe + era * 400 + i64::from(m <= 2))
}

pub fn span(ms: i64) -> String {
    let s = (ms.max(0) + 500) / 1000;
    match s {
        0..60 => format!("{s} s"),
        60..3600 => format!("{} min", s / 60),
        _ => format!("{} h {:02} min", s / 3600, s % 3600 / 60),
    }
}
/// How long something runs, like a stopwatch: "0:43", "1:12".
pub fn watch(ms: i64) -> String {
    let s = (ms.max(0) + 500) / 1000;
    if s < 3600 { format!("{}:{:02}", s / 60, s % 60) } else { span(ms) }
}
pub fn hour(local: i64) -> String {
    let h = local.div_euclid(HOUR) % 24;
    format!("{} {}", if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "am" } else { "pm" })
}
pub fn clock(local: i64) -> String {
    hour(local).replacen(' ', &format!(":{:02} ", local.div_euclid(60_000) % 60), 1)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_live_says_of_its_switch() {
        let ok = |t: &str| {
            let g = guard(&Ok(t.into())).unwrap();
            (g.on, g.says, g.players)
        };
        let waits = r#"{"verdict":"OK","on":true,"state":"waiting","say":"x","players":[]}"#;
        assert_eq!(ok(waits), (Some(true), "Close Roblox once, then it works".into(), 0));
        let ready = r#"{"verdict":"OK","on":true,"state":"ready","players":[]}"#;
        assert_eq!(ok(ready), (Some(true), String::new(), 0));
        let ends = r#"{"verdict":"OK","on":false,"state":"ending","players":[1, 2]}"#;
        assert_eq!(ok(ends), (Some(false), "2 test players run".into(), 2));
        // An older one has no switch for windows.
        let window = |more: &str| {
            let t = format!(r#"{{"verdict":"OK","on":true,"players":[]{more}}}"#);
            guard(&Ok(t)).unwrap().window
        };
        assert_eq!(window(""), None);
        assert_eq!(window(r#","window":true"#), Some(true));
        assert_eq!(window(r#","window":false"#), Some(false));
        // Without an OK it is not known how it stands, whatever else is there.
        let why = |said| guard(&said).unwrap_err();
        assert_eq!(why(Err(r#"{"verdict":"BAD","why":"no","on":true}"#.into())), "no");
        assert_eq!(why(Err("no answer in 20 s".into())), "no answer in 20 s");
        assert_eq!(why(Ok("{\"verdict\":\"OK\"}".into())), "live: no answer to read");
    }
    #[test]
    fn only_a_link_or_a_number_is_taken_from_the_clipboard() {
        let private = "https://www.roblox.com/games/1/x?privateServerLinkCode=2&a=b c";
        for good in [private, "http://a", "roblox://placeId=1", "920587237"] {
            assert_eq!(link(&format!(" \r\n{good}\t\n")), Some(good));
        }
        let long = |n: usize| format!("https://{}", "ä".repeat(n - 8));
        assert!(link(&long(500)).is_some());
        for bad in [
            "",
            " \n",
            "hunter2",
            "correct horse https://a",
            "-1",
            "--as",
            "12 34",
            "12a",
            "file://a",
            "javascript:a",
            "https://a\nhunter2",
            "https://a\0b",
            &long(501),
            &long(600),
            &"1".repeat(501),
        ] {
            assert_eq!(link(bad), None, "{bad:?}");
        }
    }
    #[test]
    fn what_live_says_of_its_accounts() {
        let of = |more: &str| {
            guard(&Ok(format!(r#"{{"verdict":"OK","on":true,"players":[]{more}}}"#))).unwrap()
        };
        // An older one knows of none; that is not the same as having none.
        assert_eq!((of("").signing, of("").accounts), (false, None));
        assert_eq!(of(r#","signing_in":true,"accounts":[]"#).accounts, Some(vec![]));
        assert!(of(r#","signing_in":true,"accounts":[]"#).signing);
        let all = r#","signing_in":false,"accounts":[
            {"id":1,"name":"builder1","state":"playing","game":"Cool Puzzle Game","since":5000,"folder":"C:/AgentWork/tmp/pt26","works":true},
            {"id":2,"name":"b","state":"playing","game":"Hat\nTrade","since":5000,"folder":"C:\\x\\pt27\\","works":false},
            {"id":3,"name":"c","state":"starting","game":null,"since":null,"folder":"/a","works":true},
            {"id":4,"name":null,"state":"free","game":"Old","since":5000,"folder":"C:/old","works":false},
            {"id":5,"name":"e","state":"out","game":null,"since":null,"folder":null,"works":false},
            {"id":6,"name":"f","state":"signing in","game":null,"since":null,"folder":null,"works":false}]"#;
        let all = of(all).accounts.unwrap();
        let said: Vec<_> = all.iter().map(|a| (&*a.name, &*a.does, a.since, &*a.folder)).collect();
        let want = [
            ("builder1", "Playing Cool Puzzle Game", 5000, "pt26"),
            ("b", "Open in Hat Trade, nothing to do", 5000, "pt27"),
            ("c", "Starts", 0, "a"),
            ("Account 4", "Free", 0, ""),
            ("e", "Signed out", 0, ""),
            ("f", "Signing in", 0, ""),
        ];
        assert_eq!(said, want);
        let is: Vec<_> = all.iter().map(|a| (a.out, a.signing)).collect();
        assert_eq!(is[3..], [(false, false), (true, false), (false, true)]);
        let free: Vec<_> = all.iter().filter(|a| a.free).map(|a| a.id).collect();
        assert!(free == [4] && !all.iter().any(|a| a.joined));
        // Sent by a link. One that an agent works in is not his to take out, whatever is said.
        let sent = r#","accounts":[
            {"id":1,"state":"playing","game":"Slime Shop","works":false,"joined":true},
            {"id":2,"state":"playing","game":null,"works":false,"joined":true},
            {"id":3,"state":"playing","game":"Slime Shop","works":true,"joined":true},
            {"id":4,"state":"starting","game":null,"works":false,"joined":true},
            {"id":5,"state":"playing","game":"Slime Shop","works":false,"joined":false}]"#;
        let sent = of(sent).accounts.unwrap();
        let sent: Vec<_> = sent.iter().map(|a| (&*a.does, a.joined)).collect();
        let want = [
            ("In Slime Shop", true),
            ("In its game", true),
            ("Playing Slime Shop", false),
            ("Starts", false),
            ("Open in Slime Shop, nothing to do", false),
        ];
        assert_eq!(sent, want);
        // Odd ones: without a number there is no row, and nothing else breaks.
        let odd = r#","signing_in":"yes","accounts":[7,null,{"name":"x"},{"id":-1},{"id":"8"},
            {"id":9,"name":["x"],"state":"broken","game":4,"since":"now","folder":7,"works":"no"},
            {"id":10,"state":"playing","since":1e300,"works":true},{"id":11}]"#;
        let odd = of(odd);
        assert!(!odd.signing);
        let odd = odd.accounts.unwrap();
        assert!(odd[1].since <= now(), "what counts from it would run over");
        let said: Vec<_> = odd.iter().map(|a| (a.id, &*a.name, &*a.does, a.out)).collect();
        let want = [
            (9, "Account 9", "Broken", false),
            (10, "Account 10", "Playing", false),
            (11, "Account 11", "", false),
        ];
        assert_eq!(said, want);
        assert_eq!(of(r#","accounts":"none""#).accounts, None);
    }
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::sync::mpsc;

    /// 2026-12-25, 12:40 pm.
    const NOW: i64 = 1_798_202_400_000;

    /// A folder like kit's, gone with the test.
    struct Home(PathBuf);
    impl Drop for Home {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    impl Home {
        fn new() -> Self {
            static N: AtomicUsize = AtomicUsize::new(0);
            let name = format!("kit-data-{}-{}", std::process::id(), N.fetch_add(1, SeqCst));
            let dir = std::env::temp_dir().join(name);
            for d in ["line", "jobs", "days"] {
                fs::create_dir_all(dir.join(d)).unwrap();
            }
            Home(dir)
        }
        fn put(&self, file: &str, what: impl AsRef<[u8]>) {
            let file = self.0.join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, what).unwrap();
        }
        fn has(&self, file: &str) -> bool {
            self.0.join(file).exists()
        }
        fn job(&self, id: u64, sent: i64) {
            let call = json!({ "chat": "thr_a", "title": format!("job {id}"), "sent": sent, "cwd": "C:\\p\\Town" });
            self.put(&format!("jobs/{id}/call.json"), call.to_string());
            self.put(&format!("line/{id}"), "");
        }
        fn asks(&self, id: u64, place: u64, file: &str) -> Ask {
            self.job(id, NOW - 900_000);
            let a = json!({ "what": "publish", "place": place, "say": "all fine", "file": file });
            self.put(&format!("jobs/{id}/asks"), a.to_string());
            shown("publish", place, file)
        }
        fn says(&self, at: i64, studios: Value) {
            self.now(at, studios, json!([]));
        }
        fn now(&self, at: i64, studios: Value, waiting: Value) {
            let v = json!({ "at": at, "studios": studios, "waiting": waiting, "trouble": [] });
            self.put("now.json", v.to_string());
        }
        fn day(&self, lines: &[Value]) {
            self.put(&format!("days/{}.jsonl", date(NOW)), day(lines));
        }
        fn reader(&self) -> Reader {
            Reader::with(self.0.clone(), None)
        }
        fn read(&self) -> Data {
            self.reader().read(NOW, 0, None)
        }
        fn respond(&self, id: u64, yes: bool, shown: &Ask) -> Result<(), String> {
            respond(&self.0, id, yes, shown)
        }
    }
    fn shown(what: &str, place: u64, file: &str) -> Ask {
        let (what, place, file) = (what.into(), place.to_string(), file.into());
        Ask { what, place, file, ..Default::default() }
    }
    fn plays(id: u64) -> Value {
        json!([{ "state": "plays", "job": id, "since": NOW - 5000, "gb": 1, "cpu": 1 }])
    }
    /// Passed jobs of Town in chat thr_a, unless they say otherwise; the last one ended now.
    fn day(lines: &[Value]) -> String {
        let mut all = String::new();
        for (i, more) in lines.iter().enumerate() {
            let at = NOW - (lines.len() - 1 - i) as i64;
            let mut l = json!({ "job": i + 1, "chat": "thr_a", "title": "coins", "place": "Town.rbxl", "cwd": "C:/p/Town", "verdict": "OK", "sent": at, "began": at - 7, "ended": at });
            for (k, v) in more.as_object().unwrap() {
                l[k] = v.clone();
            }
            all += &format!("{l}\n");
        }
        all
    }
    fn is(e: Result<(), String>, part: &str) {
        assert!(e.as_ref().is_err_and(|e| e.contains(part)), "{part}: {e:?}");
    }

    // ---- board/core.test.ts

    #[test]
    fn an_old_now_json_while_jobs_wait_is_said_and_its_studios_are_not_shown() {
        let h = Home::new();
        h.job(1, NOW - 60_000);
        h.says(NOW - 2000, plays(1));
        let d = h.read();
        assert_eq!((d.stale, d.running.len(), d.waiting.len()), (None, 1, 0));
        h.says(NOW - 11_000, plays(1));
        let d = h.read();
        assert_eq!((d.stale, d.running.len(), d.waiting[0].jobs.len()), (Some(NOW - 11_000), 0, 1));
        assert_eq!(d.needs[0].text, "since 12:39 pm, and jobs wait");
        fs::remove_file(h.0.join("now.json")).unwrap();
        assert_eq!(h.read().stale, Some(0), "never written counts too");
        h.put("pause", "");
        let d = h.read();
        assert_eq!((d.stale, d.paused), (None, true), "his own pause is no trouble");
        assert_eq!(d.waiting[0].on, "until you resume");
    }

    #[test]
    fn nobody_works_and_nothing_waits_is_no_alarm_but_a_question_says_that_kit_is_silent() {
        let h = Home::new();
        h.says(NOW - 3_600_000, plays(1));
        h.job(2, NOW - 3000);
        h.asks(3, 5, "f");
        let d = h.read();
        assert_eq!((d.stale, d.running.len(), d.asks.len(), d.asks[0].id), (None, 0, 1, 3));
        assert!(d.asks[0].tests.silent, "nobody would hear a yes");
        h.says(NOW - 9000, json!([]));
        assert!(!h.read().asks[0].tests.silent);
    }

    #[test]
    fn a_job_the_hub_does_not_name_shows_as_waiting() {
        let h = Home::new();
        h.job(1, NOW - 60_000);
        h.job(2, NOW - 60_000);
        h.job(3, NOW - 3000);
        h.says(NOW, plays(1));
        let d = h.read();
        assert_eq!(d.waiting.iter().flat_map(|w| &w.jobs).map(|j| j.id).collect::<Vec<_>>(), [2]);
        assert_eq!(d.waiting[0].on, "for kit to start");
    }

    #[test]
    fn a_yes_counts_once_for_exactly_the_job_the_place_and_the_file_he_was_shown() {
        let h = Home::new();
        let s = h.asks(1, 5, "f1");
        h.asks(2, 6, "f1");
        h.says(now() - 11_000, json!([]));
        is(h.respond(1, true, &s), "does not answer");
        h.says(now(), json!([]));
        h.job(3, NOW);
        is(h.respond(2, true, &s), "something else");
        is(h.respond(1, true, &shown("publish", 5, "f0")), "something else");
        is(h.respond(1, true, &shown("cloud", 5, "f1")), "something else");
        is(h.respond(3, true, &s), "no longer asks");
        // A question without a fingerprint gets no answer, also when none was shown.
        h.asks(4, 5, "");
        is(h.respond(4, true, &shown("publish", 5, "")), "something else");
        assert!((1..5).all(|n| !h.has(&format!("jobs/{n}/yes"))), "nothing was written");
        assert_eq!(h.respond(1, true, &s), Ok(()));
        assert_eq!(fs::read_to_string(h.0.join("jobs/1/yes")).unwrap(), "f1");
        is(h.respond(1, false, &s), "already");
        is(h.respond(1, true, &s), "already");
        assert!(!h.has("jobs/1/no") && !h.has("jobs/1/answer.part"));
        assert_eq!(h.respond(2, false, &shown("publish", 6, "f1")), Ok(()));
        assert!(h.has("jobs/2/no") && !h.has("jobs/2/yes"));
    }

    #[test]
    fn a_yes_and_a_no_at_the_same_moment() {
        let h = Home::new();
        h.says(now(), json!([]));
        for id in 1..=40 {
            let s = &h.asks(id, 5, "f1");
            let fine = std::thread::scope(|t| {
                let all = [true, false, true].map(|yes| {
                    let h = &h;
                    t.spawn(move || h.respond(id, yes, s).is_ok())
                });
                all.into_iter().map(|t| t.join().unwrap() as usize).sum::<usize>()
            });
            let there = |f| h.has(&format!("jobs/{id}/{f}")) as usize;
            assert_eq!((fine, there("yes") + there("no"), there("answer.part")), (1, 1, 0));
        }
    }

    #[test]
    fn a_big_day_is_read_once_then_only_its_new_end_and_no_half_line() {
        let h = Home::new();
        let line = |id: usize| {
            let verdict = if id % 20 > 0 { "OK" } else { "FAIL" };
            json!({ "job": id, "chat": format!("thr_{}", id % 16), "title": format!("t{} é", id % 50), "verdict": verdict, "why": format!("line {id}"), "began": NOW - 8000, "ended": NOW }).to_string() + "\n"
        };
        let file = "days/2026-12-25.jsonl";
        h.put(file, (1..=30_000).map(line).collect::<String>());
        let mut r = h.reader();
        let runs = |r: &mut Reader| r.read(NOW, 0, None).runs[12];
        assert_eq!((runs(&mut r), r.last.fails[12]), (30_000, 1500));
        assert!(r.day.chats["thr_4"].fails.len() == 1, "numbers make no other mistake");
        let add = |t: &str| {
            let mut f = File::options().append(true).open(h.0.join(file)).unwrap();
            f.write_all(t.as_bytes()).unwrap();
        };
        // What was read is not read again: were it, its lines would be missing now.
        let mut f = File::options().write(true).open(h.0.join(file)).unwrap();
        f.write_all(&[b'x'; 9000]).unwrap();
        let (new, cut) = (line(30_001), 40);
        add(&new[..cut]);
        assert_eq!(runs(&mut r), 30_000);
        add(&(new[cut..].to_string() + "rubbish\n{}\n[]\n\n" + &line(30_002)));
        assert_eq!((runs(&mut r), runs(&mut r)), (30_002, 30_002));
        // Written anew and shorter: from its start again.
        h.put(file, line(7));
        assert_eq!(runs(&mut r), 1);
    }

    #[test]
    fn a_job_that_keeps_failing_is_fixed_only_by_the_same_job_in_the_same_place() {
        let h = Home::new();
        let fail = |min: i64| json!({ "verdict": "FAIL", "why": format!("got {min} coins\nmore"), "ended": NOW - min * MINUTE });
        let fails = [fail(50), fail(40), fail(29)];
        let of = |d: &Data| {
            let all = d.finished.iter().filter(|r| r.stuck.is_some());
            all.map(|r| r.title.clone()).collect::<Vec<_>>()
        };
        let stuck = |more: &[Value], r: &mut Reader| {
            h.day(&[&fails[..], more].concat());
            of(&r.read(NOW, 0, None))
        };
        let r = &mut h.reader();
        assert_eq!(stuck(&[json!({ "place": "Other.rbxl" })], r), ["coins"]);
        assert_eq!(r.last.needs, [], "nothing there is his to answer");
        let s = Some(Stuck { n: 3, since: NOW - 50 * MINUTE });
        assert_eq!(r.last.finished.iter().find(|r| r.id == 3).unwrap().stuck, s);
        h.put("jobs/9/call.json", r#"{"chat":"thr_a","title":"coins","place":"Town.rbxl"}"#);
        h.says(NOW, plays(9));
        assert_eq!(r.read(NOW, 0, None).running[0].stuck, s);
        assert!(of(&r.read(NOW + 32 * MINUTE, 0, None)).is_empty(), "over an hour ago");
        assert!(stuck(&[json!({})], &mut h.reader()).is_empty());
        // Another job of that chat failed later, once: it is not the one that keeps failing.
        let other =
            json!({ "title": "boats", "verdict": "FAIL", "why": "sank", "ended": NOW - MINUTE });
        assert_eq!(stuck(&[other], &mut h.reader()), ["coins"]);
        // Two times, or all within a few minutes, is no pattern yet.
        for few in [&fails[1..], &[fail(3), fail(2), fail(1)]] {
            h.day(few);
            assert!(of(&h.read()).is_empty());
        }
    }

    #[test]
    fn the_whole_day_is_counted_and_a_lost_job_is_no_run() {
        let h = Home::new();
        let mut all: Vec<Value> = (0..300).map(|i| json!({ "title": format!("t{i}") })).collect();
        all.extend([json!({ "verdict": "BROKEN" }), json!({ "verdict": "STOPPED" })]);
        h.day(&all);
        let d = h.read();
        assert_eq!(
            (d.finished.len(), d.finished[0].id, d.runs[12], d.fails[12]),
            (300, 300, 300, 0)
        );
        // The same moment is another hour elsewhere, and the hours follow the clock.
        let mut r = h.reader();
        assert_eq!(r.read(NOW, 0, None).runs[12], 300);
        assert_eq!(r.read(NOW, -2 * HOUR, None).runs[10], 300);
    }

    #[test]
    fn a_draft_is_not_published() {
        let h = Home::new();
        h.asks(9, 7, "f");
        h.day(&[
            json!({ "published": 7, "version": 45 }),
            json!({ "published": 7, "draft": true, "version": 46 }),
            json!({ "published": 8, "version": 3 }),
        ]);
        assert_eq!(h.read().asks[0].published, Some((NOW - 2, "version 45".into())));
    }

    #[test]
    fn a_job_says_what_it_does_or_that_it_plays() {
        let h = Home::new();
        h.job(1, NOW);
        let does = |s: Value| {
            h.says(NOW, json!([s]));
            let j = h.read().running.remove(0);
            (j.at, j.of, j.does)
        };
        let is = |at, of, t: &str| (at, of, t.to_string());
        assert_eq!(does(json!({ "job": 1, "state": "plays" })), is(0, 0, "Plays"));
        let part = json!({ "job": 1, "state": "plays", "part": "3 of 5: click \"Buy\"" });
        assert_eq!(does(part), is(3, 5, "Clicks “Buy”"));
        assert_eq!(does(json!({ "job": 1, "state": "starts" })), is(0, 0, "Studio starts"));
        assert_eq!(does(json!({ "job": 1, "state": "opens" })), is(0, 0, "The place opens"));
    }

    #[test]
    fn a_line_too_long_to_read_is_skipped_and_the_day_goes_on_behind_it() {
        let h = Home::new();
        let good = day(&[json!({})]);
        let mut all = good.clone() + &"x".repeat(2_500_000);
        let mut r = h.reader();
        for (text, n) in [("", 1), ("yy\n", 1), (&*good, 2)] {
            all += text;
            h.put("days/2026-12-25.jsonl", &all);
            assert_eq!(r.read(NOW, 0, None).runs[12], n);
        }
    }

    #[test]
    fn a_job_that_ran_three_times_is_one_row() {
        let h = Home::new();
        h.day(&[
            json!({ "cwd": "C:\\Repos\\Town", "picture": "C:/a.jpg" }),
            json!({ "verdict": "FAIL", "why": "no coins", "cwd": "C:/Repos/Town/" }),
            json!({ "picture": "//pc/share/a.jpg" }),
            json!({ "title": "other", "cwd": "C:/Repos/Hat" }),
        ]);
        let d = h.read();
        let (other, coins) = (&d.finished[0], &d.finished[1]);
        assert_eq!((coins.n, coins.failed, coins.failed_at, coins.ok), (3, 1, NOW - 2, true));
        assert_eq!((coins.id, other.n, coins.ms), (3, 1, 7));
        assert_eq!((&*coins.folder, &*other.folder), ("Town", "Hat"));
        let old = Picture { path: "C:/a.jpg".into(), at: NOW - 3, before: true, film: 0 };
        assert_eq!(coins.picture, Some(old), "its last one, and none of another PC");
        assert_eq!((d.games.len(), d.games[0].runs, d.games[0].ms), (1, 4, 28));
    }

    // ---- What the window adds

    #[test]
    fn half_written_files_keep_what_was_known() {
        let h = Home::new();
        let mut r = h.reader();
        assert_eq!((r.read(NOW, 0, None).running, &*r.last.error), (vec![], ""), "kit is new");
        let studios = json!([{ "job": 7, "part": "3 of 5: x", "since": 5 }, { "job": 8 }, { "state": "empty" }, null, 4]);
        h.says(NOW, studios);
        h.asks(9, 5, "f");
        h.put("jobs/7/call.json", r#"{"title":"Cars"#);
        let d = r.read(NOW, 0, None);
        let titles: Vec<_> = d.running.iter().map(|j| &*j.title).collect();
        assert_eq!((titles, d.asks.len()), (vec!["Job 8", "Job 7"], 1));
        h.put("jobs/7/call.json", r#"{"title":"Cars stop"}"#);
        h.put("jobs/7/job.luau", b"--@ job Cars\n--@ game players=2\nx(\xff)\n --@ key W 5s\n");
        h.put("jobs/9/asks", r#"{"what":"pub"#);
        let d = r.read(NOW, 0, None);
        assert_eq!(d.running[1].title, "Cars stop");
        assert_eq!(d.running[1].steps, ["Starts the game with 2 players", "Holds W for 5 s"]);
        assert_eq!((d.asks.len(), d.waiting.len()), (1, 0), "the question stays");
        // Half of now.json: all stays as it was; from 5 s on it is said, and the tests count as old.
        h.put("now.json", r#"{"studios":[{"jo"#);
        let same = r.read(NOW + 5000, 0, None);
        assert_eq!(same, d);
        for _ in 0..2 {
            let d = r.read(NOW + 5001, 0, None);
            assert_eq!((&*d.error, d.running.len()), ("now.json is not whole", 2));
            assert_eq!((&*d.needs[0].title, d.needs.len()), ("kit's folder cannot be read", 2));
            assert!(d.asks[0].tests.silent);
        }
        h.says(NOW, json!([]));
        let d = r.read(NOW, 0, None);
        assert_eq!((&*d.error, d.running.len(), d.needs.len()), ("", 0, 1));
        for rubbish in [
            "[]",
            "null",
            "7",
            r#"{"at":"x","studios":{},"waiting":[[],{"job":-1}],"trouble":[4]}"#,
        ] {
            h.put("now.json", rubbish);
            r.read(NOW, 0, Some(7));
        }
    }

    #[test]
    fn a_folder_that_cannot_be_read_is_said_at_once_when_nothing_is_known() {
        let h = Home::new();
        fs::create_dir(h.0.join("now.json")).unwrap();
        assert!(h.read().error.starts_with("now.json: "));
        // Nor is a day that cannot be read an empty one.
        let h = Home::new();
        fs::create_dir(h.0.join("days/2026-12-25.jsonl")).unwrap();
        assert!(h.read().error.starts_with("today's file: "));
    }

    #[test]
    fn who_has_ended_stays_a_moment_with_the_result_of_that_very_run() {
        let h = Home::new();
        for id in 1..=3 {
            h.job(id, NOW - 9000);
        }
        let three = json!([{ "job": 1, "state": "plays" }, { "job": 2, "state": "plays" }, { "job": 3, "state": "held" }]);
        h.says(NOW, three);
        let mut r = h.reader();
        let d = r.read(NOW, 0, None);
        assert_eq!((d.running.len(), d.held.len(), d.held[0].id), (2, 1, 3));
        // Job 1 failed, and the next run of the same job has passed in the same second. Job 2 was stopped.
        h.says(NOW, json!([]));
        h.day(&[
            json!({ "why": "no coins", "verdict": "FAIL" }),
            json!({ "job": 8 }),
            json!({ "job": 2, "verdict": "STOPPED" }),
        ]);
        let d = r.read(NOW + 1000, 0, Some(1));
        assert_eq!(d.ended.len(), 1);
        let e = &d.ended[0];
        assert_eq!((e.job.id, e.at, e.run.ok, &*e.run.why), (1, NOW + 1000, false, "no coins"));
        assert_eq!((d.finished[0].id, d.finished[0].ok), (8, true));
        assert_eq!(d.open.unwrap().id, 1);
        assert_eq!(r.read(NOW + 3499, 0, None).ended.len(), 1);
        assert_eq!(r.read(NOW + 3500, 0, None).ended, []);
        // The window was hidden meanwhile: nobody wants to see what ended then.
        h.says(NOW + 4000, plays(1));
        r.read(NOW + 4000, 0, None);
        h.says(NOW + 9500, json!([]));
        assert_eq!(r.read(NOW + 9500, 0, None).ended, []);
    }

    #[test]
    fn a_question_brings_its_facts() {
        let h = Home::new();
        h.asks(9, 7, "f");
        for f in ["a", "b", "c", "d"] {
            h.put(&format!("{f}.png"), "");
        }
        let pic = |f: &str| h.0.join(f).to_string_lossy().into_owned();
        let bad = |t: &str, more: Value| {
            let mut v = json!({ "title": t, "verdict": "FAIL", "why": "x" });
            v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            v
        };
        h.day(&[
            bad("old", json!({ "picture": pic("a.png") })),
            bad("old", json!({ "chat": "thr_b" })),
            bad("was", json!({})),
            json!({ "title": "was", "published": 7 }),
            bad("new", json!({ "picture": pic("b.png") })),
            json!({ "title": "new", "picture": pic("c.png") }),
            json!({ "title": "gone", "picture": pic("gone.png") }),
            bad("hats", json!({ "cwd": "C:/p/Hats" })),
        ]);
        h.says(NOW, json!([{ "job": 1, "state": "plays" }]));
        h.put("jobs/1/call.json", r#"{"cwd":"D:/other/Town"}"#);
        let r = h.reader();
        lock(&r.names.0)
            .chats
            .insert("thr_a".into(), Chat { game: "TOWN!".into(), ..Default::default() });
        let mut r = r;
        let d = r.read(NOW, 0, None);
        let a = &d.asks[0];
        assert_eq!(
            (&*a.called, &*a.place, a.published.as_ref().unwrap().1.as_str()),
            ("TOWN!", "7", "")
        );
        let failing = vec!["old".to_string()]; // before the last publish, and still
        assert_eq!(a.tests, Tests { silent: false, any: true, failing, good: 1, running: 1 });
        // What still fails before what is newer.
        assert_eq!(a.shots.iter().map(|s| &*s.0).collect::<Vec<_>>(), ["old", "new"]);
        assert_eq!(
            (&*d.needs[0].title, &*d.needs[0].text),
            ("TOWN! wants to publish", "1 of its jobs still fails")
        );
        assert_eq!((d.needs[0].go.clone(), d.games[0].asks), (Go::Review(9), Some(9)));
    }

    #[test]
    fn an_open_job_shows_what_its_folder_holds() {
        let h = Home::new();
        h.put("jobs/1/call.json", "{}");
        h.put("jobs/1/job.luau", "--@ game\n--@ click \"Buy\"\n--@ shot a\n");
        h.day(&[json!({ "verdict": "FAIL", "why": "no button" })]);
        let mut r = h.reader();
        assert_eq!(r.read(NOW, 0, Some(5)).open, None);
        assert_eq!(r.read(NOW, 0, Some(1)).open.unwrap().printed, "");
        let answer = json!({ "parts": [{ "n": 1, "value": "a", "error": null }, { "n": 7, "what": "click \"Buy\"", "value": null, "error": "no button" }, { "value": "b" }] });
        h.put("jobs/1/answer.json", answer.to_string());
        for f in ["1-a.png", "2-b.JPG", "3-c.png", "4.txt"] {
            h.put(&format!("jobs/1/{f}"), "");
            std::thread::sleep(Duration::from_millis(5)); // each its own time
        }
        let o = r.read(NOW, 0, Some(1)).open.unwrap();
        assert_eq!((&*o.printed, o.broke, o.steps.len()), ("a\nb", 2, 3));
        let names: Vec<_> = o.pictures.iter().map(|p| p.path.file_name().unwrap()).collect();
        assert_eq!(names, ["2-b.JPG", "3-c.png"]);
        fs::remove_dir_all(h.0.join("jobs/1")).unwrap();
        assert_eq!(r.read(NOW, 0, Some(1)).open, Some(o), "kit has swept its folder");
        let two = ["Waits 1 s".to_string(), "Waits 1 s".into()];
        assert_eq!(broke(&[json!({ "n": 9, "what": "wait 1s", "error": "x" })], &two), 0);
    }

    #[test]
    fn an_example_brings_its_names_and_hours() {
        let h = Home::new();
        let e = json!({ "chats": { "thr_a": { "title": "Lights", "project": "City", "done": 3, "all": 5 } }, "pc": [[NOW - 60_000, 20, 40, 3, 12]] });
        h.put("example.json", e.to_string());
        h.job(1, NOW);
        h.says(NOW, plays(1));
        let mut r = Reader::new(h.0.clone());
        let d = r.read(NOW, 0, None);
        assert_eq!((&*d.running[0].chat, &*d.running[0].game), ("Lights", "City"));
        assert_eq!((d.games[0].done, d.games[0].all, d.games[0].running.len()), (3, 5, 1));
        assert_eq!((d.load.used, d.load.studios, d.load.bins.len()), (20.0, 1.0, 1));
        h.put("example.json", r#"{"chats":{"c"#);
        assert_eq!(r.read(NOW, 0, None).running[0].game, "City");
        assert!(lock(&r.names.0).queue.is_empty() && r.own.is_none());
    }

    #[test]
    fn names_come_one_after_the_other_and_never_hold_up_a_reading() {
        let h = Home::new();
        h.job(1, NOW);
        h.says(NOW, plays(1));
        h.day(&[
            json!({ "chat": "thr_b" }),
            json!({ "chat": "thr_c&calc" }),
            json!({ "chat": "" }),
        ]);
        let mut r = h.reader();
        let at = now(); // the names' thread looks at the real clock
        let queue = |r: &Reader| lock(&r.names.0).queue.iter().cloned().collect::<Vec<_>>();
        r.read(NOW, 0, None);
        assert_eq!(queue(&r), ["thr_a", "thr_b"], "at work first, and only a chat's number");
        let (said, heard) = mpsc::channel();
        let (go, wait) = mpsc::channel::<()>();
        let names = r.names.clone();
        std::thread::spawn(move || {
            ask_names(&names, move |args| {
                said.send(args.join(" ")).unwrap();
                wait.recv().map_err(|_| "over")?;
                match args[..2] {
                    ["thread", "show"] if args[2] == "thr_b" => Err("no such chat".into()),
                    ["thread", "show"] => {
                        Ok(json!({ "thread": { "title": "Lights", "projectId": "p1" } }))
                    }
                    ["project", "list"] => Ok(json!([{ "id": "p1", "name": "City" }, 4])),
                    _ => {
                        Ok(json!({ "todos": [{ "status": "completed" }, { "status": "pending" }] }))
                    }
                }
            });
        });
        let next = || heard.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(next(), "thread show thr_a --json");
        assert_eq!(r.read(NOW, 0, None).running[0].game, OTHER, "it does not wait for the answer");
        for then in [
            "project list --json",
            "composer todos get --thread thr_a --json",
            "thread show thr_b --json",
        ] {
            go.send(()).unwrap();
            assert_eq!(next(), then);
        }
        r.want(at, vec!["thr_a".into()]);
        assert_eq!(queue(&r), ["thr_b"], "thr_a is known for two minutes");
        go.send(()).unwrap();
        // It asks for thr_b once: no other question comes until it is old.
        assert!(heard.recv_timeout(Duration::from_millis(100)).is_err());
        assert_eq!(r.named("thr_a"), ("Lights".into(), "City".into()));
        let g = &r.read(NOW, 0, None).games[0];
        assert_eq!((&*g.name, g.done, g.all, g.running.len()), ("City", 1, 2, 1));
        r.want(at + 3 * MINUTE, vec!["thr_a".into()]);
        assert_eq!(next(), "thread show thr_a --json");
    }

    #[test]
    fn this_pc_is_measured_and_kept_in_a_file_of_its_own() {
        let h = Home::new();
        let own = h.0.join("mine/known.json");
        let mut r = Reader::with(h.0.clone(), Some(own.clone()));
        let pc = |busy, all| Pc { total: 32.0, free: 10.0, busy, all, cores: 16 };
        let mut l = r.last.load.clone();
        assert!(l.cpu < 0.0);
        r.measure(&mut l, pc(100, 1000), NOW, (4.0, 8.0));
        assert!(l.cpu < 0.0 && r.points.is_empty() && l.used == 22.0);
        r.measure(&mut l, pc(150, 1200), NOW + 1000, (4.0, 8.0));
        assert_eq!(
            (l.cpu, &r.points[..]),
            (25.0, &[[NOW as f64 + 1000.0, 22.0, 25.0, 4.0, 50.0]][..])
        );
        r.measure(&mut l, pc(160, 1300), NOW + 11_000, (4.0, 8.0));
        assert_eq!((l.cpu, r.points.len()), (10.0, 1), "a point a minute");
        h.now(NOW, json!([]), json!([{ "job": 1, "why": "needs 9 GB of memory, 2.1 to give and 2.5 stay free; 3 at work" }]));
        assert_eq!(r.read(NOW, 0, None).load.stay_free, 2.5);
        let chat = Chat { title: "Lights".into(), game: "City".into(), done: 1, all: 2, read: NOW };
        lock(&r.names.0).chats.insert("thr_a".into(), chat);
        r.measure(&mut l, pc(170, 1400), NOW + DAY + 2000, (4.0, 8.0));
        r.keep(2.5);
        let r = Reader::with(h.0.clone(), Some(own.clone()));
        assert_eq!(
            (r.points.len(), r.last.load.stay_free, r.named("thr_a").1.as_str()),
            (1, 2.5, "City")
        );
        assert!(!own.with_extension("part").exists());
        fs::write(&own, r#"{"points":[[1,"#).unwrap();
        assert!(Reader::with(h.0.clone(), Some(own)).points.is_empty());
    }

    #[test]
    fn the_graph_has_means_of_five_minutes_of_today() {
        let p = |min: i64, used: f64| [(NOW + min * MINUTE) as f64, used, 40.0, 30.0, 12.0];
        // Yesterday, 12:00 (two), a gap, 12:30, the step that runs, the future.
        let all = [p(-800, 9.0), p(-40, 20.0), p(-38, 22.0), p(-10, 24.0), p(0, 1.0), p(5, 1.0)];
        let b = bins(&all, NOW, 0);
        let is: Vec<_> = b.iter().map(|b| ((b.at - NOW) / MINUTE, b.used, b.studios)).collect();
        assert_eq!(is, [(-40, 21.0, 21.0), (-10, 24.0, 24.0)], "never more than all");
        assert_eq!(bins(&[p(0, 20.0)], NOW, 0).len(), 1, "a new graph begins at once");
        assert_eq!(bins(&[], NOW, 0), []);
    }

    #[test]
    fn a_hidden_window_reads_nothing_and_a_click_reads_at_once() {
        let h = Home::new();
        h.day(&[json!({})]);
        let (tell, told) = mpsc::channel();
        // Its own clock: the day of the example is not today.
        let w = h.reader().watch(|| NOW - now(), move |d| drop(tell.send(d)));
        let next = |ms| told.recv_timeout(Duration::from_millis(ms));
        assert!(!next(5000).unwrap().paused);
        w.hide(true);
        while next(50).is_ok() {}
        pause(&h.0, true).unwrap();
        assert!(next(1300).is_err());
        w.hide(false);
        assert!(next(900).unwrap().paused);
        w.open(Some(1));
        assert_eq!(next(900).unwrap().open.map(|o| o.id), Some(1));
        pause(&h.0, false).unwrap();
        w.again();
        assert!(!next(900).unwrap().paused);
        assert!(next(1500).is_ok(), "and once a second by itself");
        w.hide(true);
    }

    // ---- The clicks

    #[test]
    fn an_answer_begun_by_another_is_left_alone() {
        let h = Home::new();
        let s = h.asks(1, 5, "f1");
        h.says(now(), json!([]));
        h.put("jobs/1/answer.part", "his");
        is(h.respond(1, true, &s), "another answer is on its way");
        assert!(!h.has("jobs/1/yes"));
        assert_eq!(fs::read_to_string(h.0.join("jobs/1/answer.part")).unwrap(), "his");
        // Another one ended between our look and our file.
        let dir = h.0.join("jobs/1");
        fs::remove_file(dir.join("answer.part")).unwrap();
        fs::write(dir.join("no"), "f1").unwrap();
        is(write_answer(&dir, true, "f1"), "already");
        assert!(!h.has("jobs/1/yes") && !h.has("jobs/1/answer.part"));
        // It is there, though nobody could see it: it is never written over.
        #[cfg(unix)]
        {
            h.asks(2, 5, "f1");
            let yes = h.0.join("jobs/2/yes");
            std::os::unix::fs::symlink("nowhere", &yes).unwrap();
            is(h.respond(2, true, &s), "already");
            assert!(
                fs::symlink_metadata(yes).unwrap().is_symlink() && !h.has("jobs/2/answer.part")
            );
        }
    }

    #[test]
    fn a_job_that_is_over_takes_no_answer() {
        let h = Home::new();
        let s = h.asks(1, 5, "f1");
        h.put("jobs/1/answer.json", "{}");
        is(h.respond(1, true, &s), "no longer asks");
        h.put("jobs/1/no", "f1");
        is(h.respond(1, true, &s), "answered already");
        assert!(!h.has("jobs/1/yes"));
        h.asks(2, 5, "f1");
        h.put("jobs/2/asks", r#"{"what":"publish","place":5,"file":"f1""#);
        is(h.respond(2, true, &s), "not whole");
        is(h.respond(99, true, &s), "no longer asks");
    }

    #[test]
    fn pause_and_stop() {
        let h = Home::new();
        for on in [true, true, false, false] {
            pause(&h.0, on).unwrap();
            assert_eq!(h.has("pause"), on);
        }
        is(stop(&h.0, 7), "kit is not running");
        h.put("now.json", r#"{"exe":"example"}"#);
        is(stop(&h.0, 7), "kit is not running");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let kit = h.0.join("kit");
            h.put(
                "kit",
                "#!/bin/sh\n[ \"$*\" = 'stop j7' ] && [ -f \"$KIT_HOME/now.json\" ] || { echo no such job >&2; exit 1; }\n",
            );
            fs::set_permissions(&kit, fs::Permissions::from_mode(0o755)).unwrap();
            h.put("now.json", json!({ "exe": kit }).to_string());
            assert_eq!(stop(&h.0, 7), Ok(()));
            assert_eq!(stop(&h.0, 8), Err("no such job".into()));
            h.put("jobs/8/answer.json", r#"{"verdict":"FAIL","why":"stopped. line 3: sent"}"#);
            assert_eq!(stop(&h.0, 8), Ok(()));
        }
    }

    #[test]
    fn job_7_of_kit_and_job_7_of_the_roblox_player_never_mix() {
        let (kit, player) = (Home::new(), Home::new());
        for (h, title, step) in [(&kit, "coins", "Clicks"), (&player, "harbour", "walks")] {
            let of = json!({ "job": 7, "title": title, "picture": h.0.join("jobs/7/a.png") });
            h.day(&[of]);
            h.put("jobs/7/call.json", json!({ "title": title, "chat": "thr_a" }).to_string());
            h.put("jobs/7/job.luau", format!("--@ {step}\n"));
            h.put("jobs/7/a.png", "");
            h.put("jobs/7/answer.json", json!({ "parts": [{ "value": title }] }).to_string());
        }
        let mut a = kit.reader();
        let mut b = a.player(player.0.clone());
        let (k, p) = (number(7, false), number(7, true));
        assert_eq!((k, is_player(k), is_player(p), in_files(p)), (7, false, true, 7));
        // Whoever has the number finds only his own: his run, what it printed and its picture.
        for (id, title, home) in [(k, "coins", &kit), (p, "harbour", &player)] {
            let (x, y) = (a.read(NOW, 0, Some(id)), b.read(NOW, 0, Some(id)));
            assert_eq!((x.player, y.player), (false, true));
            assert_eq!((x.finished[0].id, y.finished[0].id), (k, p));
            assert_ne!(x.open.is_some(), y.open.is_some());
            let open = x.open.or(y.open).unwrap();
            assert_eq!((open.id, &*open.printed), (id, title));
            assert!(open.pictures.iter().all(|p| p.path.starts_with(&home.0)));
        }
        // Both run it at the same time.
        for (h, r, id) in [(&kit, &mut a, k), (&player, &mut b, p)] {
            h.says(NOW, plays(7));
            let d = r.read(NOW, 0, None);
            assert_eq!((d.running.len(), d.running[0].id), (1, id));
            assert!(d.running[0].pictures.iter().all(|p| p.path.starts_with(&h.0)));
        }
        // Each is stopped by the program of its own folder, under the number in its files.
        #[cfg(windows)]
        for (h, other, id) in [(&player, &kit, p), (&kit, &player, k)] {
            h.put("tool.cmd", "@echo %*>\"%KIT_HOME%\\told\"\r\n");
            h.put("now.json", json!({ "exe": h.0.join("tool.cmd") }).to_string());
            let _ = fs::remove_file(other.0.join("told"));
            assert_eq!(stop(&h.0, id), Ok(()));
            assert_eq!(fs::read_to_string(h.0.join("told")).unwrap().trim(), "stop j7");
            assert!(!other.has("told"));
        }
        // No number of a file reaches into the other's.
        let far = number(p as i64, false);
        assert_eq!((far, number(-1, true), number(0, true), number(i64::MAX, true)), (0, 0, 0, 0));
    }

    #[test]
    fn a_folder_that_is_gone_says_nothing_any_more() {
        let h = Home::new();
        let fail =
            |id: u64, at| json!({ "job": id, "ended": at, "verdict": "FAIL", "why": "same" });
        h.day(&[fail(1, NOW - 9000), fail(2, NOW - 6000), fail(3, NOW - 3000)]);
        let mut r = h.reader().player(h.0.clone());
        assert!(!r.read(NOW, 0, None).finished.is_empty());
        fs::remove_file(h.0.join(format!("days/{}.jsonl", date(NOW)))).unwrap();
        let d = r.read(NOW + 1000, 0, None);
        assert!(d.finished.is_empty() && d.needs.is_empty());
    }

    #[test]
    fn a_client_is_filmed_from_its_first_picture_on_but_not_while_it_measures() {
        let h = Home::new();
        h.asks(3, 5, "f");
        fs::write(h.0.join("jobs/3/a.jpg"), [0xff, 0xd8, 0xff]).unwrap();
        let film = |more: Value, player: bool| {
            let mut s = json!({ "pid": 41, "job": 3, "since": NOW });
            s.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            h.now(NOW, json!([s]), json!([]));
            let r = h.reader();
            let mut r = if player { r.player(h.0.clone()) } else { r };
            r.read(NOW, 0, None).running[0].pictures[0].film
        };
        assert_eq!(film(json!({ "state": "plays" }), true), 41);
        assert_eq!(film(json!({ "state": "plays", "still": false }), true), 41);
        assert_eq!(film(json!({ "state": "plays", "still": true }), true), 0);
        assert_eq!(film(json!({ "state": "starts" }), true), 41, "a public game never says plays");
        assert_eq!(film(json!({ "state": "starts", "still": true }), true), 0);
        assert_eq!(film(json!({ "state": "plays" }), false), 0, "a Studio has no window");
        // Without a file only who plays, and where `rbx` says that nothing is measured.
        fs::remove_file(h.0.join("jobs/3/a.jpg")).unwrap();
        for (state, still, there) in [
            ("plays", json!(false), 1),
            ("starts", json!(false), 0),
            ("plays", json!(true), 0),
            ("plays", json!(null), 0),
        ] {
            let s = json!({ "pid": 41, "job": 3, "since": NOW, "state": state, "still": still });
            h.now(NOW, json!([s]), json!([]));
            let all = h.reader().player(h.0.clone()).read(NOW, 0, None).running[0].pictures.clone();
            assert_eq!(all.len(), there, "{state} {still}");
            assert!(all.iter().all(|p| p.no_file() && p.film == 41));
        }
    }

    #[test]
    fn a_game_is_known_by_the_folder_its_shop_put_it_in() {
        let steam = r"E:\SteamLibrary\steamapps\common\Portal 2\portal2.exe";
        assert_eq!(bought(steam), Some(("Portal 2", "Steam")));
        let xbox = r"C:\XboxGames\Forza Horizon 5\Content\game.exe";
        assert_eq!(bought(xbox), Some(("Forza Horizon 5", "Xbox")));
        for other in [
            r"C:\Program Files\Ardia\Ardia.exe",
            r"C:\Steam\steamapps\common\loose.exe",
            r"C:\Program Files (x86)\Epic Games\Launcher\Portal\EpicGamesLauncher.exe",
            "",
        ] {
            assert_eq!(bought(other), None);
        }
        let h = Home::new();
        let g = |since| game(&h.0, (41, steam.into(), since, false)).unwrap();
        let film = game(&h.0, (41, steam.into(), NOW, true)).unwrap().pictures;
        assert!(film[0].no_file() && film[0].film == 41);
        assert!(is_game(g(NOW).id) && !is_free(g(NOW).id) && g(NOW).pictures.is_empty());
        fs::write(h.0.join("41.jpg"), [0xff, 0xd8, 0xff]).unwrap();
        assert_eq!(g(now() - 60_000).pictures.len(), 1);
        assert!(g(now() + 60_000).pictures.is_empty(), "of the program that had its number before");
        assert!(!is_game(number(41, true)) && is_free(PLAYER + number(41, true)));
    }

    #[test]
    fn a_player_without_a_job_is_there_and_asks_nothing() {
        let h = Home::new();
        let free = |since| json!({ "pid": 40, "name": "Player 3", "state": "empty", "since": since, "gb": 0.84 });
        h.asks(3, 5, "f");
        h.job(4, NOW - 60_000);
        let busy = json!({ "pid": 41, "state": "plays", "job": 3, "part": "2 of 3: walks to the shop", "since": NOW });
        let nameless = json!({ "pid": 42, "state": "empty" });
        let all =
            json!([free(NOW - 9000), busy, nameless, { "pid": 43, "state": "closes" }, free(1)]);
        let why = json!([{ "job": 4, "why": "needs 1 more Player, 0 to give" }]);
        h.now(NOW, all, why);
        let mut r = h.reader().player(h.0.clone());
        let d = r.read(NOW, 0, None);
        let names: Vec<_> = d.free.iter().map(|j| (&*j.player, j.since, j.gb)).collect();
        assert_eq!(names, [("Player 3", NOW - 9000, 0.8), ("Player 3", NOW, 0.0)]);
        assert_eq!((&*d.running[0].does, d.running[0].at), ("Walks to the shop", 2));
        assert_eq!(d.running[0].player, "Player 2", "nameless: by its place");
        assert_eq!((d.asks.len(), d.needs.len()), (0, 0), "a publish goes through kit alone");
        assert_eq!(d.waiting[0].on, "for a free Roblox Player");
        // A tool that says "now" every second does not turn his clock back; who worked meanwhile begins again.
        h.says(NOW + 5000, json!([free(NOW + 5000)]));
        assert_eq!(r.read(NOW + 5000, 0, None).free[0].since, NOW - 9000);
        h.says(NOW + 6000, json!([]));
        r.read(NOW + 6000, 0, None);
        h.says(NOW + 7000, json!([free(NOW + 7000)]));
        assert_eq!(r.read(NOW + 7000, 0, None).free[0].since, NOW + 7000);
    }

    #[test]
    fn words() {
        for (why, is) in [
            (
                "needs 1 more Studio, 0 to give: Studio lets this PC open 12 at most",
                "for a free Studio",
            ),
            ("needs 1.3 GB of memory, 0.4 to give", "for memory"),
            ("the processor is full: 9 Studios burn 14.2 of 16", "for the processor"),
            ("its Studio starts", "for a Studio to start"),
            ("its Studio starts, Roblox is slow", "for a Studio, Roblox is slow"),
            ("waits for the first job on the same place", "for the same place"),
            (
                "waits for the first job on a big place that kit has not seen yet: j7",
                "for the first job on a big new place",
            ),
            (
                "login: the owner has to look at Roblox Studio: nobody is signed in there. Open it",
                "for you to sign in to Studio",
            ),
            ("needs a hand", "(needs a hand)"),
        ] {
            assert_eq!(lacks(why), is);
        }
        for (step, is) in [
            ("client player=2 until x.Value max=3s", "Waits for a check"),
            ("client player=2", "Runs a check as player 2"),
            ("server until y", "Waits for a check"),
            ("game players=0", "Starts the game"),
            ("game", "Starts the game"),
            ("key W 200ms", "Holds W for 200 ms"),
            ("key W", "Presses W"),
            ("wait 5s", "Waits 5 s"),
            ("wait", "Waits"),
            ("click \"\"Buy\"\"", "Clicks “\"Buy\"”"),
            ("tool run_script x", "Uses run script"),
            ("publish draft", "Saves a draft on Roblox"),
            ("éa b", "Éa b"),
            ("", ""),
        ] {
            assert_eq!(say(step), is);
        }
        assert_eq!(step("9 of 5: game").1, 0);
        assert_eq!(steps("--@ job a\n--@ game\n--@ job b\n--@ shot x\n", 1), ["Takes a picture"]);
        assert_eq!(
            (span(59_400), span(60_000), span(3_720_000)),
            ("59 s".into(), "1 min".into(), "1 h 02 min".into())
        );
        assert_eq!((clock(0), clock(13 * HOUR + 300_000)), ("12:00 am".into(), "1:05 pm".into()));
        let mut games = ["Other", "town", "Level 10", "Level 2", "City"];
        games.sort_by(|a, b| in_order(a, b));
        assert_eq!(games, ["City", "Level 2", "Level 10", "town", "Other"]);
        assert_eq!(cut(&"é".repeat(20_001)).len(), 40_000 + "\nCut here".len());
    }
}
