//! The iPhone's way in: this program serves its own page as a web app, behind a login, to this PC only.
//! Tailscale's `serve` stands before it and brings https (phone.md). Off until the owner switches it on.
use crate::data;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const HEAD: usize = 8 << 10;
const BODY: usize = 4 << 10;
/// Requests at a time. The next one waits at the door, it is not turned away.
const MOST: usize = 16;
const ARRIVE: Duration = Duration::from_secs(10);
/// A big picture over a slow net takes longer than a request.
const LEAVE: Duration = Duration::from_secs(60);
const MINUTE: i64 = 60_000;
const KEEP: i64 = 180 * 24 * 60 * MINUTE;
const TRIES: u32 = 5;

type Answer = Result<Value, String>;
fn say(e: impl ToString) -> String {
    e.to_string()
}
/// The window must not end because one request did.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// ---- What the window calls

/// Dropping it ends it.
pub struct Phone {
    all: Arc<All>,
    port: u16,
    door: Option<JoinHandle<()>>,
}
/// A phone that is signed in. `id` is also when it signed in.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub id: u64,
    pub name: String,
    pub last: i64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub port: u16,
    pub origin: String,
    /// Without https the phone may only look.
    pub https: bool,
    /// The code that is valid now, and until when. It goes when it is used, old or tried too often.
    pub code: Option<(String, i64)>,
}

/// `origin`: what the phone opens, `https://pc.name.ts.net`.
pub fn start(home: PathBuf, port: u16, origin: &str) -> Result<Phone, String> {
    let own = std::env::var_os("LOCALAPPDATA").filter(|d| !d.is_empty());
    let store = PathBuf::from(own.ok_or("LOCALAPPDATA is not set")?).join("studio-kit");
    let clock = || {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        t.map_or(0, |d| d.as_millis() as i64)
    };
    let player = data::player_home(&home);
    start_in(store, home, player, port, origin, ARRIVE, Box::new(clock))
}

fn start_in(
    store: PathBuf,
    home: PathBuf,
    player: PathBuf,
    port: u16,
    origin: &str,
    wait: Duration,
    clock: Clock,
) -> Result<Phone, String> {
    let origin = origin.trim_end_matches('/').to_lowercase();
    let host = origin.strip_prefix("https://").or_else(|| origin.strip_prefix("http://"));
    let host = host.filter(|h| {
        !h.is_empty() && h.bytes().all(|b| b.is_ascii_alphanumeric() || b"-.:".contains(&b))
    });
    let host = host.ok_or("the address must look like https://pc.name.ts.net")?.to_string();
    // The page forbids everything itself; on the phone the server says it, as it also allows the web app's own files.
    let cut = PAGE.split_once("<meta http-equiv=\"Content-Security-Policy\"");
    let (top, rest) = cut.and_then(|(a, b)| Some((a, b.split_once('>')?.1))).ok_or("no page")?;
    let page = format!("{top}{}{rest}", include_str!("../phone/head.html"));

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(|e| match e.kind() {
        ErrorKind::AddrInUse => {
            format!("another program is in the way (port {port}): is kit & rbx interface open twice?")
        }
        _ => say(e),
    })?;
    let port = listener.local_addr().map_err(say)?.port();
    let all = Arc::new(All {
        who: Mutex::new(Who { phones: load(&store)?, code: None, once: vec![] }),
        rules: (rules(&page)?, rules(CODE)?),
        https: origin.starts_with("https://"),
        stop: AtomicBool::new(false),
        waits: Mutex::default(),
        busy: Mutex::new(0),
        free: Condvar::new(),
        store,
        home,
        player,
        origin,
        host,
        page,
        wait,
        clock,
    });
    let a = all.clone();
    let door = thread::Builder::new().spawn(move || a.door(listener)).map_err(say)?;
    Ok(Phone { all, port, door: Some(door) })
}

impl Phone {
    /// A new code; the one before it is dead.
    pub fn code(&self) -> Result<(String, i64), String> {
        let [a, b, c, d, ..] = random()?;
        let text = format!("{:06}", u32::from_le_bytes([a, b, c, d]) % 1_000_000);
        let until = (self.all.clock)() + 3 * MINUTE;
        lock(&self.all.who).code = Some(Code { text: text.clone(), until, left: TRIES });
        Ok((text, until))
    }
    pub fn phones(&self) -> Vec<Seen> {
        lock(&self.all.who).phones.iter().map(|p| p.seen.clone()).collect()
    }
    /// Out at once, and after a new start too: a full disk still takes the removal of the whole list, and the others
    /// are written again within ten minutes. An error: it did not take that either.
    pub fn forget(&self, id: u64) -> Result<(), String> {
        let mut who = lock(&self.all.who);
        who.phones.retain(|p| p.seen.id != id);
        save(&self.all.store, &who.phones)
            .or_else(|_| fs::remove_file(self.all.store.join("phones.json")).map_err(say))
    }
    pub fn state(&self) -> State {
        let (all, now) = (&self.all, (self.all.clock)());
        let code =
            lock(&all.who).code.as_ref().filter(|c| c.good(now)).map(|c| (c.text.clone(), c.until));
        State { port: self.port, origin: all.origin.clone(), https: all.https, code }
    }
}
impl Drop for Phone {
    fn drop(&mut self) {
        self.all.stop.store(true, SeqCst);
        drop(lock(&self.all.busy)); // the door either waits by now, or sees `stop`
        self.all.free.notify_all();
        // The door stands in `accept`: one more guest wakes it. Not woken, it is not waited for.
        let door = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
        if TcpStream::connect_timeout(&door, Duration::from_secs(1)).is_ok() {
            let _ = self.door.take().map(JoinHandle::join);
        }
    }
}

// ---- Who is signed in

type Sent = (u64, HashMap<String, Value>);
type Clock = Box<dyn Fn() -> i64 + Send + Sync>;
struct Code {
    text: String,
    until: i64,
    left: u32,
}
impl Code {
    fn good(&self, now: i64) -> bool {
        self.left > 0 && within(self.until, 3 * MINUTE, now)
    }
}
/// Neither over, nor made longer by a clock that was set back.
fn within(until: i64, long: i64, now: i64) -> bool {
    (until - long..=until).contains(&now)
}
struct Known {
    seen: Seen,
    /// SHA-256 of its secret, in hex. The secret itself is only on the phone.
    hash: String,
}
/// Good for one change, by this phone, for 30 s.
struct Once {
    value: String,
    phone: u64,
    until: i64,
}
struct Who {
    phones: Vec<Known>,
    code: Option<Code>,
    once: Vec<Once>,
}

/// No file, or a damaged one: nobody is signed in. One that cannot be read stops the start, else the next save would empty it.
fn load(store: &Path) -> Result<Vec<Known>, String> {
    let all: Value = match fs::read(store.join("phones.json")) {
        Ok(b) => serde_json::from_slice(&b).unwrap_or_default(),
        Err(e) if e.kind() == ErrorKind::NotFound => Value::Null,
        Err(e) => return Err(format!("phones.json: {e}")),
    };
    let one = |p: &Value| {
        let hash = p["hash"].as_str().filter(|h| h.len() == 64)?.to_string();
        let name = p["name"].as_str()?.to_string();
        Some(Known { seen: Seen { id: p["id"].as_u64()?, name, last: p["last"].as_i64()? }, hash })
    };
    Ok(all.as_array().into_iter().flatten().filter_map(one).collect())
}
fn save(store: &Path, phones: &[Known]) -> Result<(), String> {
    let one = |p: &Known| json!({ "id": p.seen.id, "name": p.seen.name, "last": p.seen.last, "hash": p.hash });
    let (part, all) = (store.join("phones.part"), phones.iter().map(one).collect::<Value>());
    fs::create_dir_all(store).map_err(say)?;
    fs::write(&part, all.to_string()).map_err(say)?;
    fs::rename(part, store.join("phones.json")).map_err(say)
}

/// Takes as long for a wrong one as for a right one.
fn same(a: &str, b: &str) -> bool {
    let differ = a.bytes().zip(b.bytes()).fold(0, |n, (x, y)| std::hint::black_box(n | (x ^ y)));
    a.len() == b.len() && differ == 0
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(windows)]
fn random() -> Result<[u8; 32], String> {
    use windows::Win32::Security::Cryptography::*;
    let mut out = [0; 32];
    let done = unsafe { BCryptGenRandom(None, &mut out, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    done.ok().map_err(say).map(|()| out)
}
#[cfg(windows)]
fn sha256(text: &str) -> Result<[u8; 32], String> {
    use windows::Win32::Security::Cryptography::*;
    let mut out = [0; 32];
    let done = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, text.as_bytes(), &mut out) };
    done.ok().map_err(say).map(|()| out)
}
#[cfg(not(windows))]
fn random() -> Result<[u8; 32], String> {
    let mut out = [0; 32];
    File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut out)).map_err(say)?;
    Ok(out)
}
/// Only for the tests on Linux: no SHA-256 at all, but another text gives another one.
#[cfg(not(windows))]
fn sha256(text: &str) -> Result<[u8; 32], String> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut out = [0; 32];
    for (i, eight) in out.chunks_mut(8).enumerate() {
        let mut h = DefaultHasher::new();
        (i, text).hash(&mut h);
        eight.copy_from_slice(&h.finish().to_le_bytes());
    }
    Ok(out)
}

// ---- The server

struct All {
    home: PathBuf,
    /// The folder of the Roblox Player's tool (player.md): what the page calls `player/`.
    player: PathBuf,
    store: PathBuf,
    origin: String,
    host: String,
    https: bool,
    page: String,
    /// What the page and the code page may load and run.
    rules: (String, String),
    wait: Duration,
    clock: Clock,
    stop: AtomicBool,
    /// For each phone the number of its last question, which is also the mark of the answer, and what it has since then.
    waits: Mutex<HashMap<u64, Sent>>,
    busy: Mutex<usize>,
    free: Condvar,
    who: Mutex<Who>,
}

const PAGE: &str = include_str!(concat!(env!("OUT_DIR"), "/page.html"));
const CODE: &str = include_str!("../phone/code.html");
const ICON: &[u8] = include_bytes!("../phone/icon.png");

/// Only this very script runs.
fn rules(page: &str) -> Result<String, String> {
    let script = page.find("<script").and_then(|i| page[i..].split_once('>'));
    let script = script.and_then(|(_, s)| Some(&s[..s.rfind("</script>")?])).ok_or("no script")?;
    let hash = base64(&sha256(script)?);
    Ok(format!(
        "default-src 'none'; script-src 'self' 'sha256-{hash}'; style-src 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; manifest-src 'self'; worker-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'"
    ))
}

/// A whole request; whatever is not plain is none.
struct Ask {
    post: bool,
    path: String,
    more: HashMap<String, String>,
    body: String,
}
impl Ask {
    fn is(&self, name: &str) -> &str {
        self.more.get(name).map_or("", |v| v)
    }
}
struct Reply {
    status: u16,
    kind: &'static str,
    /// Whole header lines.
    more: String,
    body: Vec<u8>,
}
fn reply(status: u16, kind: &'static str, body: impl Into<Vec<u8>>) -> Reply {
    Reply { status, kind, more: String::new(), body: body.into() }
}
fn no(status: u16) -> Reply {
    reply(status, "text/plain", "")
}

/// Reads one request until `until`. An error is the status to refuse it with.
fn arrive(s: &mut TcpStream, until: Instant) -> Result<Ask, u16> {
    let mut got = Vec::new();
    let mut more = |got: &mut Vec<u8>| {
        let (left, mut some) = (until.saturating_duration_since(Instant::now()), [0; 2048]);
        s.set_read_timeout(Some(left)).map_err(|_| 408u16)?; // none left is an error too
        match s.read(&mut some) {
            Ok(n) if n > 0 => got.extend_from_slice(&some[..n]),
            _ => return Err(408u16),
        }
        Ok(())
    };
    let end = loop {
        match got.windows(4).position(|w| w == b"\r\n\r\n") {
            Some(end) if end <= HEAD => break end,
            None if got.len() <= HEAD => more(&mut got)?,
            _ => return Err(431),
        }
    };
    let head = String::from_utf8(got[..end].to_vec()).map_err(|_| 400u16)?;
    let mut lines = head.split("\r\n");
    let first: Vec<_> = lines.next().unwrap_or("").split(' ').collect();
    let (post, path) = match first[..] {
        [how @ ("GET" | "POST"), path, "HTTP/1.1"] => (how == "POST", path.to_string()),
        _ => return Err(400),
    };
    let mut named = HashMap::new();
    for line in lines {
        let (name, value) = line.split_once(':').ok_or(400u16)?;
        let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
        if name.is_empty()
            || !name.bytes().all(plain)
            || value.chars().any(|c| c.is_control() && c != '\t')
        {
            return Err(400);
        }
        let name = name.to_ascii_lowercase();
        // Said twice, two readers could take a different one of them. What nobody reads here may be there twice.
        let ours = ["host", "origin", "cookie", "x-once", "content-length", "transfer-encoding"];
        let ours = ours.contains(&&*name);
        if named.insert(name, value.trim().to_string()).is_some() && ours {
            return Err(400);
        }
    }
    let long = named.get("content-length").map_or("0", |v| v);
    if named.contains_key("transfer-encoding")
        || long.is_empty()
        || !long.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(400);
    }
    let long = long.parse::<usize>().ok().filter(|n| *n <= BODY).ok_or(413u16)?;
    let begin = end + 4;
    while got.len() < begin + long {
        more(&mut got)?;
    }
    // One request a connection: whatever follows it was hidden behind it.
    if got.len() > begin + long || (!post && long > 0) {
        return Err(400);
    }
    let body = String::from_utf8(got.split_off(begin)).map_err(|_| 400u16)?;
    Ok(Ask { post, path, more: named, body })
}

impl All {
    fn stopped(&self) -> bool {
        self.stop.load(SeqCst)
    }

    fn door(self: Arc<Self>, listener: TcpListener) {
        for guest in listener.incoming() {
            let mut n = lock(&self.busy);
            while *n >= MOST && !self.stopped() {
                n = self.free.wait(n).unwrap_or_else(|e| e.into_inner());
            }
            if self.stopped() {
                return;
            }
            let Ok(guest) = guest else {
                drop(n);
                thread::sleep(Duration::from_millis(50));
                continue;
            };
            *n += 1;
            drop(n);
            let a = self.clone();
            let went = thread::Builder::new().spawn(move || {
                a.meet(guest);
                a.left();
            });
            if went.is_err() {
                self.left();
            }
        }
    }
    fn left(&self) {
        *lock(&self.busy) -= 1;
        self.free.notify_all();
    }

    fn meet(&self, mut s: TcpStream) {
        let asked = arrive(&mut s, Instant::now() + self.wait);
        if self.stopped() {
            return;
        }
        let r = asked.map_or_else(no, |a| self.answer(&a));
        let mut out = format!(
            "HTTP/1.1 {} -\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\n{}\r\n",
            r.status, r.kind, r.body.len(), r.more
        ).into_bytes();
        out.extend(r.body);
        let until = Instant::now() + LEAVE;
        let mut left = &out[..];
        while !left.is_empty() {
            let time = until.saturating_duration_since(Instant::now());
            if s.set_write_timeout(Some(time)).is_err() {
                return;
            }
            match s.write(&left[..left.len().min(64 << 10)]) {
                Ok(n) if n > 0 => left = &left[n..],
                _ => return,
            }
        }
    }

    fn answer(&self, a: &Ask) -> Reply {
        // Another name that leads here (a foreign page can point its own at this PC), or Tailscale's door to the whole internet.
        if a.is("host") != self.host || a.more.contains_key("tailscale-funnel-request") {
            return no(421);
        }
        if a.post && a.is("origin") != self.origin {
            return no(403);
        }
        if a.post && a.path == "/pair" {
            return self.sign_in(a);
        }
        let Some((phone, secret)) = self.known(a) else {
            return match (a.post, &*a.path) {
                (false, "/") => self.html(CODE.into(), &self.rules.1),
                // The fox stands on the code page too.
                (false, "/icon.png") => reply(200, "image/png", ICON),
                _ => no(401),
            };
        };
        let now = (self.clock)();
        let day = day(now);
        let mut r = match (a.post, &*a.path) {
            (false, "/") => {
                let mut r = self.html(
                    self.page.replacen("0 0000-00-00", &format!("{now} {day}"), 1),
                    &self.rules.0,
                );
                r.more += &self.cookie(&secret); // 180 more days
                r
            }
            (false, "/sw.js") => reply(200, "text/javascript", include_str!("../phone/sw.js")),
            (false, "/icon.png") => reply(200, "image/png", ICON),
            (false, "/manifest.webmanifest") => reply(
                200,
                "application/manifest+json",
                include_str!("../phone/manifest.webmanifest"),
            ),
            (true, "/ask") => match serde_json::from_str(&a.body) {
                Ok(Value::Array(all)) => {
                    said(all_of([&self.home, &self.player], &self.store, &all, &day, 60 << 20))
                }
                _ => no(400),
            },
            (true, "/wait") => self.wait(phone, a.body.parse().unwrap_or(0)),
            // Without https the login travels readable: whoever listens in could publish.
            (true, "/once" | "/do") if !self.https => no(403),
            (true, "/once") => self.once(phone),
            (true, "/do") if !self.fresh(phone, a.is("x-once")) => no(403),
            (true, "/do") => match serde_json::from_str(&a.body) {
                Ok(q) => said(told(change([&self.home, &self.player], &q))),
                Err(_) => no(400),
            },
            _ => no(404),
        };
        let now = (self.clock)(); // a question has waited meanwhile
        r.more += &format!("X-Now: {now} {}\r\n", self::day(now));
        r
    }

    /// What the page reads each second: only what this phone does not have, as soon as something is new, or after seven looks, 5 s. Not the last mark (a new page, a new program, an answer that was lost): everything, at once.
    fn wait(&self, phone: u64, mark: u64) -> Reply {
        let (mut waits, end) = (lock(&self.waits), Instant::now() + Duration::from_millis(4_900));
        let (last, had) = waits.entry(phone).or_default();
        had.retain(|_, _| mark == *last);
        let mut rest = Duration::from_millis(if had.is_empty() { 0 } else { 700 });
        *last = (*last + 1).max((self.clock)() as u64); // never one of the program before
        let (mine, mut asks) = (*last, true);
        drop(waits);
        loop {
            thread::sleep(rest); // a newer question sets this one free with the next look
            let mut new = self.looks(asks);
            let mut waits = lock(&self.waits);
            let (last, had) = waits.entry(phone).or_default();
            let known = lock(&self.who).phones.iter().any(|p| p.seen.id == phone);
            if *last != mine || !known || self.stopped() {
                return no(409);
            }
            new.retain(|key, a| had.get(key) != Some(a));
            let left = end.saturating_duration_since(Instant::now());
            // `still` tells what is new in now.json: it and the PC's numbers move all the time.
            if left.is_zero() || new.keys().any(|k| !k.ends_with("now.json") && k != "pc") {
                had.extend(new.clone());
                new.retain(|key, _| !key.starts_with("still"));
                return said(json!({ "mark": mine, "set": new }));
            }
            (asks, rest) = (!asks, left.min(Duration::from_millis(700)));
        }
    }
    /// By what the page would ask for (host.js). `asks`: the questions of the jobs too.
    fn looks(&self, asks: bool) -> HashMap<String, Value> {
        let (now, homes, mut all) = ((self.clock)(), [&*self.home, &*self.player], HashMap::new());
        let day = day(now);
        let look = |all: &mut HashMap<_, _>, what: &str, path: String| {
            let q = json!({ "what": what, "path": path, "from": 0, "most": 4_000_000 });
            let a = told(read(homes, &self.store, &q, &day));
            all.insert(format!("{what} {path}").trim_end().to_string(), a.clone());
            a
        };
        for tool in ["", "player/"] {
            let path = format!("{tool}now.json");
            let (home, name) = whose(homes, &path);
            let text = shown(home, name).and_then(|f| fs::read(f).map_err(say));
            all.insert(format!("still {tool}"), still(text.as_deref().unwrap_or_default(), now));
            all.insert(format!("read {path}"), told(text.map(|t| base64(&t).into())));
            look(&mut all, "stat", format!("{tool}pause"));
            let line = look(&mut all, "list", format!("{tool}line"));
            // After the line: who has just left it has his answer in there.
            look(&mut all, "stat", format!("{tool}days/{day}.jsonl"));
            for job in line["ok"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                let job = format!("{tool}jobs/{job}");
                if asks && look(&mut all, "read", format!("{job}/asks"))["ok"].is_string() {
                    look(&mut all, "stat", format!("{job}/yes"));
                    look(&mut all, "stat", format!("{job}/no"));
                }
            }
        }
        look(&mut all, "pc", String::new());
        all
    }

    fn html(&self, page: String, rules: &str) -> Reply {
        let mut r = reply(200, "text/html; charset=utf-8", page);
        r.more = format!("Content-Security-Policy: {rules}\r\n");
        r
    }
    fn cookie(&self, secret: &str) -> String {
        let (secure, age) = (if self.https { "; Secure" } else { "" }, KEEP / 1000);
        format!(
            "Set-Cookie: kit={secret}; Path=/; Max-Age={age}; HttpOnly; SameSite=Strict{secure}\r\n"
        )
    }

    fn sign_in(&self, a: &Ask) -> Reply {
        let sorry = |text: &str| reply(403, "text/plain", text);
        let q: Value = serde_json::from_str(&a.body).unwrap_or_default();
        let (now, mut who) = ((self.clock)(), lock(&self.who));
        let Some(code) = who.code.as_mut().filter(|c| c.good(now)) else {
            return sorry("No code is valid now. Ask the PC for a new one.");
        };
        code.left -= 1;
        if !same(q["code"].as_str().unwrap_or(""), &code.text) {
            return sorry(if code.left > 0 {
                "That is not the code."
            } else {
                "Too many tries. Ask the PC for a new code."
            });
        }
        who.code = None;
        let made = random().and_then(|r| Ok((hex(&r), hex(&sha256(&hex(&r))?))));
        let Ok((secret, hash)) = made else { return no(500) };
        let agent = a.is("user-agent");
        let what = ["iPhone", "iPad", "Android"].into_iter().find(|n| agent.contains(n));
        let place = if q["app"] == true { "Home Screen" } else { "browser" };
        let id = who
            .phones
            .iter()
            .map(|p| p.seen.id.saturating_add(1))
            .fold(now.max(1) as u64, u64::max);
        let name = format!("{}, {place}", what.unwrap_or("Computer"));
        who.phones.retain(|p| now.saturating_sub(p.seen.last) <= KEEP);
        who.phones.push(Known { seen: Seen { id, name, last: now }, hash });
        if save(&self.store, &who.phones).is_err() {
            who.phones.pop();
            return no(500);
        }
        let mut r = said(Value::Null);
        r.more = self.cookie(&secret);
        r
    }

    /// Which phone this is, by the secret in its cookie.
    fn known(&self, a: &Ask) -> Option<(u64, String)> {
        let secret = a.is("cookie").split("; ").find_map(|c| c.strip_prefix("kit="))?;
        let hash = hex(&sha256(secret).ok()?);
        let (now, mut who) = ((self.clock)(), lock(&self.who));
        let p = who.phones.iter_mut().find(|p| same(&p.hash, &hash))?;
        let before = p.seen.last;
        if now.saturating_sub(before) > KEEP {
            return None;
        }
        p.seen.last = now;
        let id = p.seen.id;
        if now / (10 * MINUTE) != before / (10 * MINUTE) {
            let _ = save(&self.store, &who.phones); // the next one tries again
        }
        Some((id, secret.to_string()))
    }

    fn once(&self, phone: u64) -> Reply {
        let Ok(value) = random().map(|r| hex(&r)) else { return no(500) };
        let (now, mut who) = ((self.clock)(), lock(&self.who));
        who.once.retain(|o| within(o.until, MINUTE / 2, now));
        who.once.truncate(63); // a phone that only asks for them fills nothing
        who.once.push(Once { value: value.clone(), phone, until: now + MINUTE / 2 });
        said(value.into())
    }
    /// Used up by this look, whatever comes of it.
    fn fresh(&self, phone: u64, value: &str) -> bool {
        let (now, mut who) = ((self.clock)(), lock(&self.who));
        let Some(i) = who.once.iter().position(|o| same(&o.value, value)) else { return false };
        let o = who.once.swap_remove(i);
        o.phone == phone && within(o.until, MINUTE / 2, now)
    }
}

/// `now.json` without what moves all the time (a job that waits for memory says how much there is), and whether the hub still writes it.
fn still(now_json: &[u8], now: i64) -> Value {
    let mut v: Value = serde_json::from_slice(now_json).unwrap_or_default();
    let fresh = v["at"].as_i64().is_some_and(|at| (now - at).abs() < 10_000);
    let mut each = |list: &str, f: fn(&mut Value)| {
        v.get_mut(list).and_then(Value::as_array_mut).into_iter().flatten().for_each(f);
    };
    each("studios", |s| drop(s.as_object_mut().map(|s| (s.remove("gb"), s.remove("cpu")))));
    each("trouble", |t| drop(t.as_object_mut().map(|t| t.remove("since"))));
    each("waiting", |w| {
        if let Some(Value::String(why)) = w.get_mut("why") {
            why.retain(|c| !c.is_ascii_digit() && c != '.');
        }
    });
    json!([fresh, v["studios"], v["waiting"], v["trouble"]])
}

fn said(v: Value) -> Reply {
    reply(200, "application/json", v.to_string())
}
fn told(a: Answer) -> Value {
    a.map_or_else(|e| json!({ "error": e }), |ok| json!({ "ok": ok }))
}

/// Which day it is here: the phone may be in another time zone. kit names its files by this one.
fn day(now: i64) -> String {
    #[cfg(windows)]
    let now = now + crate::win::zone();
    data::date(now)
}

// ---- What a phone may read

/// Files are read whole: `left` bytes, so that one small request does not ask for all of the memory.
fn all_of(homes: [&Path; 2], store: &Path, all: &[Value], day: &str, mut left: usize) -> Value {
    let one = |q| {
        let a = if left > 0 { read(homes, store, q, day) } else { Err("too much at once".into()) };
        left = left.saturating_sub(a.as_ref().ok().and_then(Value::as_str).map_or(0, str::len));
        told(a)
    };
    all.iter().map(one).collect()
}

/// Which folder a path means, kit's or the player's, and the path inside it. The same rules hold for both.
fn whose<'a>([kit, player]: [&'a Path; 2], path: &'a str) -> (&'a Path, &'a str) {
    path.strip_prefix("player/").map_or((kit, path), |rest| (player, rest))
}

fn read(homes: [&Path; 2], store: &Path, q: &Value, day: &str) -> Answer {
    let text = |k: &str| q[k].as_str().ok_or(format!("no {k}"));
    let file = || {
        let (home, path) = whose(homes, text("path")?);
        shown(home, path)
    };
    match text("what")? {
        "list" => {
            let all = fs::read_dir(file()?).map_err(say)?.flatten();
            Ok(all.map(|f| f.file_name().to_string_lossy().into_owned()).collect())
        }
        "stat" => {
            let size = fs::metadata(file()?).map_err(say)?.len();
            Ok(json!({ "size": size }))
        }
        "read" => {
            let (from, most) =
                (q["from"].as_u64().ok_or("no from")?, q["most"].as_u64().ok_or("no most")?);
            let mut file = File::open(file()?).map_err(say)?;
            let mut out = vec![];
            file.seek(SeekFrom::Start(from)).map_err(say)?;
            file.take(most.min(4_000_000)).read_to_end(&mut out).map_err(say)?;
            Ok(base64(&out).into())
        }
        "picture" => {
            let (home, path) = whose(homes, text("path")?);
            picture(home, path, day)
        }
        "pc" => {
            let p = data::pc().ok_or("Windows does not say")?;
            Ok(
                json!({ "total": p.total, "free": p.free, "busy": p.busy, "all": p.all, "cores": p.cores }),
            )
        }
        // The PC's own graph: the phone sleeps, the PC does not. The names of the chats in that file stay here.
        "hours" => {
            let known = fs::read(store.join("known.json")).map_err(say)?;
            let mut known: Value = serde_json::from_slice(&known).map_err(|e| e.to_string())?;
            Ok(known["points"].take())
        }
        "chat" => {
            let id = text("chat")?;
            let fine = |r: &str| !r.is_empty() && r.bytes().all(|b| b.is_ascii_alphanumeric());
            if !id.strip_prefix("thr_").is_some_and(fine) {
                return Err("no chat's number".into());
            }
            let chat = data::room_cli(&["thread", "show", id, "--json"])?;
            // A chat without a list is a chat all the same.
            let todos = data::room_cli(&["composer", "todos", "get", "--thread", id, "--json"]);
            let todos = todos.unwrap_or_default()["todos"].as_array().cloned().unwrap_or_default();
            let chat = &chat["thread"];
            Ok(json!({ "title": chat["title"], "project": chat["projectId"], "todos": todos }))
        }
        "projects" => {
            let all = data::room_cli(&["project", "list", "--json"])?;
            let named = |p: &Value| Some((p["id"].as_str()?.to_owned(), p["name"].clone()));
            Ok(Value::Object(all.as_array().into_iter().flatten().filter_map(named).collect()))
        }
        _ => Err("not for the phone".into()),
    }
}

/// The names in kit's folder that the page reads, and nothing else in there; no link either, wherever it leads.
fn shown(home: &Path, path: &str) -> Result<PathBuf, String> {
    let job = |n: &str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    let kind = |f: &str, all: &[&str]| {
        f.rsplit_once('.').is_some_and(|(_, k)| all.contains(&&*k.to_lowercase()))
    };
    let fine = match path.split('/').collect::<Vec<_>>()[..] {
        ["now.json" | "pause" | "line" | "days" | "jobs"] => true,
        ["days", f] => kind(f, &["jsonl"]),
        ["jobs", n] => job(n),
        ["jobs", n, "call.json" | "answer.json" | "asks" | "yes" | "no" | "tries" | "job.luau"] => {
            job(n)
        }
        ["jobs", n, f] => job(n) && kind(f, &["png", "jpg", "jpeg"]),
        _ => false,
    };
    if !fine || path.contains('\\') {
        return Err("not for the phone".into());
    }
    let real = fs::canonicalize(inside(home, path)?).map_err(say)?;
    if real == fs::canonicalize(home).map_err(say)?.join(path) {
        Ok(real)
    } else {
        Err("not for the phone".into())
    }
}

/// A path in kit's folder and nowhere else. The hub's token is nobody's to read; "token." and "token " are the same file to Windows.
fn inside(home: &Path, path: &str) -> Result<PathBuf, String> {
    let fine = Path::new(path).components().all(|c| match c {
        Component::Normal(name) => {
            let name = name.to_string_lossy();
            !name.contains(':') && !name.trim_end_matches(['.', ' ']).eq_ignore_ascii_case("token")
        }
        _ => false,
    });
    if fine { Ok(home.join(path)) } else { Err("not in kit's folder".into()) }
}

fn picture(home: &Path, name: &str, day: &str) -> Answer {
    // A job may put its pictures anywhere on this PC: such a one only if kit's own list of today names it, or a phone
    // could ask for every picture there is. Never one on another PC: Windows would send that one a sign-in.
    let here =
        if cfg!(windows) { name.as_bytes().get(1) == Some(&b':') } else { name.starts_with('/') };
    let file = if here {
        let today = fs::read(shown(home, &format!("days/{day}.jsonl"))?).map_err(say)?;
        let names = |l: &[u8]| {
            serde_json::from_slice::<Value>(l).is_ok_and(|v| v["picture"].as_str() == Some(name))
        };
        if !today.split(|b| *b == b'\n').any(names) {
            return Err("no picture".into());
        }
        PathBuf::from(name)
    } else {
        shown(home, name)?
    };
    let kind = file.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    if !["jpg", "jpeg", "png"].contains(&&*kind) || !fs::metadata(&file).is_ok_and(|m| m.is_file())
    {
        return Err("no picture".into());
    }
    // Its first bytes and its size say the same as its name, or the phone gets nothing of it.
    let (mut file, mut out) = (File::open(file).map_err(say)?, vec![]);
    (&mut file).take(3).read_to_end(&mut out).map_err(say)?;
    let real = out == [0xff, 0xd8, 0xff] || out == *b"\x89PN";
    if !real || file.metadata().map_err(say)?.len() > 40 << 20 {
        return Err("no picture".into());
    }
    file.take(40 << 20).read_to_end(&mut out).map_err(say)?;
    Ok(base64(&out).into())
}

fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let n = three.iter().fold(0, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - three.len()));
        for i in 0..4 {
            out.push(if i <= three.len() {
                ABC[(n >> (18 - 6 * i) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    out
}

// ---- What a phone may change: these three, each whole in one request

/// `"in": "player"` means the player's tool. It is paused and stopped like kit, but asks nothing: a yes or no is for kit alone.
fn change([kit, player]: [&Path; 2], q: &Value) -> Answer {
    let (home, theirs) = match (&q["in"], q["what"].as_str()) {
        (Value::Null, _) => (kit, false),
        (Value::String(tool), Some("pause" | "stop")) if tool == "player" => (player, true),
        _ => return Err("not for the phone".into()),
    };
    let job = || {
        let n = q["job"].as_i64().map(|n| data::number(n, theirs)).filter(|n| *n > 0);
        n.ok_or("no job".to_string())
    };
    let text = |k: &str| q[k].as_str().map(String::from).ok_or(format!("no {k}"));
    match q["what"].as_str().unwrap_or("") {
        "answer" => {
            // kit writes the place as a number; `respond` compares it as text.
            let place = match q.get("place").ok_or("no place")? {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            let shown =
                data::Ask { what: text("asks")?, place, file: text("file")?, ..Default::default() };
            data::respond(home, job()?, q["yes"].as_bool().ok_or("yes or no")?, &shown)?;
        }
        "pause" => data::pause(home, q["on"].as_bool().ok_or("on or off")?)?,
        "stop" => data::stop(home, job()?)?,
        _ => return Err("not for the phone".into()),
    }
    Ok(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicI64;

    const PC: &str = "https://pc.tail.ts.net";
    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0";
    const DAY: &str = "2026-12-25";

    struct Kit {
        top: PathBuf,
        home: PathBuf,
        clock: Arc<AtomicI64>,
        phone: Option<Phone>,
        port: u16,
    }
    struct Got {
        status: u16,
        head: String,
        text: String,
    }
    impl Got {
        fn json(&self) -> Value {
            serde_json::from_str(&self.text).unwrap()
        }
        fn nothing(&self, status: u16) {
            assert_eq!((self.status, &*self.text), (status, ""));
            assert!(!self.head.contains("Set-Cookie"));
        }
    }
    fn begin(top: &Path, clock: &Arc<AtomicI64>, origin: &str) -> Phone {
        let (c, wait) = (clock.clone(), Duration::from_millis(400));
        let clock = Box::new(move || c.load(SeqCst));
        start_in(top.join("store"), top.join("home"), top.join("player"), 0, origin, wait, clock)
            .unwrap()
    }
    fn kit(name: &str) -> Kit {
        kit_at(name, PC)
    }
    fn kit_at(name: &str, origin: &str) -> Kit {
        let top = std::env::temp_dir().join(format!("kit-phone-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&top);
        let home = top.join("home");
        for d in ["line", "days", "jobs/7", "jobs/8"] {
            fs::create_dir_all(home.join(d)).unwrap();
        }
        let put = |p: &str, b: &[u8]| fs::write(home.join(p), b).unwrap();
        put("token", b"SECRET");
        put("jobs/7/token", b"SECRET");
        fs::write(top.join("token"), "SECRET").unwrap();
        put("line/7", b"");
        put("jobs/7/after.png", PNG);
        for n in [7, 8] {
            put(&format!("jobs/{n}/asks"), br#"{"what":"publish","place":5,"file":"abc"}"#);
        }
        put("now.json", json!({ "at": data::now() }).to_string().as_bytes());
        let clock = Arc::new(AtomicI64::new(1_798_200_000_000));
        let phone = begin(&top, &clock, origin);
        Kit { top, home, clock, port: phone.port, phone: Some(phone) }
    }
    impl Drop for Kit {
        fn drop(&mut self) {
            self.phone = None;
            let _ = fs::remove_dir_all(&self.top);
        }
    }
    /// The very bytes; an empty answer is a closed door.
    fn raw(port: u16, bytes: &[u8]) -> Option<Got> {
        let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).ok()?;
        s.set_read_timeout(Some(Duration::from_secs(20))).unwrap(); // a question waits 4.9 s, longer on a full PC
        let _ = s.write_all(bytes);
        let mut out = vec![];
        let _ = s.read_to_end(&mut out);
        let out = String::from_utf8_lossy(&out).into_owned();
        let (head, text) = out.split_once("\r\n\r\n")?;
        let status = head.split(' ').nth(1)?.parse().ok()?;
        Some(Got { status, head: head.into(), text: text.into() })
    }
    impl Kit {
        fn phone(&self) -> &Phone {
            self.phone.as_ref().unwrap()
        }
        fn later(&self, ms: i64) {
            self.clock.fetch_add(ms, SeqCst);
        }
        fn send(&self, how: &str, path: &str, more: &str, body: &str) -> Got {
            let long = if how == "POST" {
                format!("Content-Length: {}\r\n", body.len())
            } else {
                String::new()
            };
            raw(self.port, format!("{how} {path} HTTP/1.1\r\n{long}{more}\r\n{body}").as_bytes())
                .unwrap()
        }
        fn get(&self, path: &str, cookie: &str) -> Got {
            self.send("GET", path, &format!("Host: pc.tail.ts.net\r\nCookie: {cookie}\r\n"), "")
        }
        fn post(&self, path: &str, cookie: &str, more: &str, body: Value) -> Got {
            let head =
                format!("Host: pc.tail.ts.net\r\nOrigin: {PC}\r\nCookie: {cookie}\r\n{more}");
            self.send("POST", path, &head, &body.to_string())
        }
        fn pair(&self, code: &str) -> Got {
            self.post(
                "/pair",
                "",
                "User-Agent: Mozilla (iPhone; x)\r\n",
                json!({ "code": code, "app": true }),
            )
        }
        fn sign_in(&self) -> String {
            let got = self.pair(&self.phone().code().unwrap().0);
            let set = got.head.split("Set-Cookie: ").nth(1).unwrap();
            set.split(';').next().unwrap().to_string()
        }
        fn fresh(&self, cookie: &str) -> String {
            let v = self.post("/once", cookie, "", json!({})).json();
            format!("X-Once: {}\r\n", v.as_str().unwrap())
        }
        fn act(&self, cookie: &str, q: Value) -> Value {
            let got = self.post("/do", cookie, &self.fresh(cookie), q);
            assert_eq!(got.status, 200);
            got.json()
        }
        fn read(&self, cookie: &str, q: Value) -> Value {
            let got = self.post("/ask", cookie, "", json!([q]));
            assert!(!got.text.contains(&*self.top.to_string_lossy()), "{}", got.text);
            got.json()[0].clone()
        }
        fn said(&self, job: u64, name: &str) -> bool {
            self.home.join(format!("jobs/{job}/{name}")).exists()
        }
    }
    fn yes(job: u64) -> Value {
        json!({ "what": "answer", "job": job, "yes": true, "asks": "publish", "place": 5, "file": "abc" })
    }
    fn wrong(code: &str) -> String {
        format!("{:06}", (code.parse::<u32>().unwrap() + 1) % 1_000_000)
    }

    #[test]
    fn without_a_login_there_is_only_the_code_page() {
        let k = kit("stranger");
        for cookie in ["", "kit=", &format!("kit={}", "a".repeat(64))] {
            for p in [
                "/sw.js",
                "/manifest.webmanifest",
                "/now.json",
                "/token",
                "/ask",
                "/once",
                "/do",
                "/pair",
                "/../token",
                "/x",
            ] {
                k.get(p, cookie).nothing(401);
            }
            for (p, q) in [
                ("/ask", json!([{ "what": "pc" }])),
                ("/once", json!({})),
                ("/do", yes(7)),
                ("/", json!({})),
            ] {
                k.post(p, cookie, "", q).nothing(401);
            }
            assert!(k.get("/icon.png", cookie).head.contains("image/png"));
            let got = k.get("/", cookie);
            assert!(got.text.contains("Enter the code") && !got.head.contains("Set-Cookie"));
            let all = (got.head + &got.text).to_lowercase();
            for word in ["roblox", "kit-", "manifest\"", "data:image", "x-now"] {
                assert!(!all.contains(word), "{word}");
            }
        }
        assert!(!k.said(7, "yes"));
    }

    #[test]
    fn a_code_is_good_once_for_three_minutes_and_five_tries() {
        let k = kit("code");
        for none in ["000000", ""] {
            assert_eq!(k.pair(none).status, 403);
        }
        assert_eq!(k.phone().state().code, None);
        let (code, until) = k.phone().code().unwrap();
        assert_eq!(k.phone().state().code, Some((code.clone(), until)));
        assert!(code.len() == 6 && k.pair(&wrong(&code)).status == 403);
        assert_eq!((k.pair(&code).status, k.pair(&code).status), (200, 403));
        let (code, _) = k.phone().code().unwrap();
        k.later(3 * MINUTE + 1);
        assert_eq!((k.pair(&code).status, k.phone().state().code), (403, None));
        // Five wrong ones all at once: the sixth try, the right one, comes too late.
        let (code, _) = k.phone().code().unwrap();
        thread::scope(|s| (0..5).for_each(|_| drop(s.spawn(|| k.pair(&wrong(&code))))));
        assert_eq!((k.pair(&code).status, k.phone().state().code), (403, None));
        assert_eq!(k.pair(&k.phone().code().unwrap().0).status, 200);
        assert_eq!(k.phone().phones().len(), 2);
    }

    #[test]
    fn the_cookie_is_closed_and_the_disk_has_only_its_hash() {
        let k = kit("cookie");
        let got = k.pair(&k.phone().code().unwrap().0);
        for part in
            ["; HttpOnly", "; Secure", "; SameSite=Strict", "; Max-Age=15552000", "; Path=/"]
        {
            assert!(got.head.contains(part), "{part}");
        }
        let secret = got.head.split("kit=").nth(1).unwrap()[..64].to_string();
        let kept = fs::read_to_string(k.top.join("store/phones.json")).unwrap();
        assert!(!kept.contains(&secret) && kept.contains(&hex(&sha256(&secret).unwrap())));
        assert_eq!(k.phone().phones()[0].name, "iPhone, Home Screen");
        assert_ne!(k.sign_in(), format!("kit={secret}"));
    }

    #[test]
    fn a_login_ends_180_days_after_its_last_use() {
        let k = kit("old");
        let cookie = k.sign_in();
        for _ in 0..2 {
            k.later(KEEP);
            assert_eq!(
                k.read(&cookie, json!({ "what": "list", "path": "line" }))["ok"],
                json!(["7"])
            );
        }
        assert_eq!(k.phone().phones()[0].last, k.clock.load(SeqCst));
        assert!(k.get("/", &cookie).head.contains(&format!("Set-Cookie: {cookie}; Path=/")));
        k.later(KEEP + 1);
        k.post("/ask", &cookie, "", json!([])).nothing(401);
    }

    #[test]
    fn a_thrown_out_phone_is_out_at_once_and_stays_out() {
        let mut k = kit("out");
        let (a, b) = (k.sign_in(), k.sign_in());
        let (once, first) = (k.fresh(&a), k.phone().phones()[0].id);
        k.phone().forget(first).unwrap();
        k.post("/ask", &a, "", json!([])).nothing(401);
        k.post("/do", &a, &once, yes(7)).nothing(401);
        assert!(k.get("/", &a).text.contains("Enter the code"));
        // After a new start the other one is still in, this one is not.
        k.phone = None;
        k.phone = Some(begin(&k.top, &k.clock, PC));
        k.port = k.phone().port;
        k.post("/ask", &a, "", json!([])).nothing(401);
        assert_eq!(k.post("/ask", &b, "", json!([])).text, "[]");
        // A damaged list lets nobody in, and does not stop the start.
        k.phone = None;
        fs::write(k.top.join("store/phones.json"), r#"[{"id":1,"na"#).unwrap();
        k.phone = Some(begin(&k.top, &k.clock, PC));
        k.port = k.phone().port;
        k.post("/ask", &b, "", json!([])).nothing(401);
    }

    #[test]
    fn a_full_disk_does_not_let_a_thrown_out_phone_back_in() {
        let mut k = kit("full");
        let (a, first) = (k.sign_in(), k.phone().phones()[0].id);
        fs::create_dir(k.top.join("store/phones.part")).unwrap(); // no new list can be written
        assert_eq!(k.phone().forget(first), Ok(()));
        k.phone = None;
        k.phone = Some(begin(&k.top, &k.clock, PC));
        k.port = k.phone().port;
        k.post("/ask", &a, "", json!([])).nothing(401);
    }

    #[test]
    fn a_clock_set_back_makes_nothing_longer() {
        let k = kit("back");
        let c = k.sign_in();
        let (code, once) = (k.phone().code().unwrap().0, k.fresh(&c));
        k.later(-60 * MINUTE);
        assert!(k.phone().state().code.is_none());
        assert!(!k.pair(&code).head.contains("Set-Cookie"));
        k.post("/do", &c, &once, yes(7)).nothing(403);
        assert!(!k.said(7, "yes"));
    }

    #[test]
    fn a_yes_that_kit_would_not_hear_is_refused() {
        let k = kit("silent");
        let c = k.sign_in();
        let old = json!({ "at": data::now() - 11_000 }).to_string();
        fs::write(k.home.join("now.json"), old).unwrap();
        assert!(k.act(&c, yes(7))["error"].as_str().unwrap().contains("does not answer"));
        assert!(!k.said(7, "yes") && !k.said(7, "answer.part"));
    }

    #[test]
    fn the_hours_of_the_pc_come_without_the_names() {
        let k = kit("hours");
        let c = k.sign_in();
        assert!(k.read(&c, json!({ "what": "hours" }))["error"].is_string());
        let known = r#"{"points":[[1,2.5,3,4,5]],"free":2,"chats":[{"title":"SECRET"}]}"#;
        fs::write(k.top.join("store/known.json"), known).unwrap();
        assert_eq!(k.read(&c, json!({ "what": "hours" })), json!({ "ok": [[1, 2.5, 3, 4, 5]] }));
    }

    #[test]
    fn one_request_does_not_fill_the_memory() {
        let k = kit("much");
        fs::write(k.home.join("jobs/7/tries"), [b'x'; 300]).unwrap();
        let big = json!({ "what": "read", "path": "jobs/7/tries", "from": 0, "most": 300 });
        let got = all_of([&k.home, &k.home], &k.top, &vec![big; 5], DAY, 1000);
        let fine = got.as_array().unwrap().iter().map(|a| a["ok"].is_string());
        assert_eq!(fine.collect::<Vec<_>>(), [true, true, true, false, false]);
    }

    #[test]
    fn a_foreign_name_and_a_foreign_page_get_nothing() {
        let k = kit("foreign");
        let c = k.sign_in();
        for host in
            ["Host: evil.example\r\n", "Host: pc.tail.ts.net:81\r\n", "Host: 127.0.0.1\r\n", ""]
        {
            k.send("GET", "/", &format!("{host}Cookie: {c}\r\n"), "").nothing(421);
            k.send("GET", "/", host, "").nothing(421);
        }
        // Tailscale's own mark for a guest from the whole internet.
        let funnel = "Host: pc.tail.ts.net\r\nTailscale-Funnel-Request: ?1\r\n";
        k.send("GET", "/", funnel, "").nothing(421);
        let code = k.phone().code().unwrap().0;
        for origin in [
            "Origin: https://evil.example\r\n",
            "Origin: null\r\n",
            "Origin: http://pc.tail.ts.net\r\n",
            "",
        ] {
            let head = format!("Host: pc.tail.ts.net\r\nCookie: {c}\r\n{origin}");
            let with = format!("{head}{}", k.fresh(&c));
            k.send("POST", "/do", &with, &yes(7).to_string()).nothing(403);
            k.send("POST", "/once", &head, "{}").nothing(403);
            k.send("POST", "/ask", &head, "[]").nothing(403);
            k.send("POST", "/pair", &head, &json!({ "code": code }).to_string()).nothing(403);
        }
        assert!(!k.said(7, "yes"));
    }

    #[test]
    fn a_change_needs_its_own_fresh_value() {
        let k = kit("once");
        let (a, b) = (k.sign_in(), k.sign_in());
        let old = k.fresh(&a);
        k.later(MINUTE / 2 + 1);
        k.post("/do", &a, &old, yes(7)).nothing(403);
        for once in ["", "X-Once: x\r\n", "X-Once: \r\n", &k.fresh(&b)] {
            k.post("/do", &a, once, yes(7)).nothing(403);
        }
        assert!(!k.said(7, "yes"));
        k.get("/do", &a).nothing(404); // POST only
        let v = k.fresh(&a);
        assert_eq!(k.post("/do", &a, &v, yes(7)).text, r#"{"ok":null}"#);
        assert_eq!(fs::read_to_string(k.home.join("jobs/7/yes")).unwrap(), "abc");
        k.post("/do", &a, &v, yes(8)).nothing(403);
        assert!(!k.said(8, "yes"));
    }

    #[test]
    fn without_https_the_phone_only_looks() {
        let k = kit_at("http", "http://pc.tail.ts.net");
        let head = "Host: pc.tail.ts.net\r\nOrigin: http://pc.tail.ts.net\r\n";
        let code = json!({ "code": k.phone().code().unwrap().0 }).to_string();
        let got = k.send("POST", "/pair", head, &code);
        let cookie = got.head.split("Set-Cookie: ").nth(1).unwrap().split(';').next().unwrap();
        let head = format!("{head}Cookie: {cookie}\r\n");
        assert_eq!(k.send("POST", "/ask", &head, "[]").status, 200);
        k.send("POST", "/once", &head, "{}").nothing(403);
        let phone = k.phone().phones()[0].id;
        let until = i64::MAX;
        lock(&k.phone().all.who).once.push(Once { value: "v".into(), phone, until });
        k.send("POST", "/do", &format!("{head}X-Once: v\r\n"), &yes(7).to_string()).nothing(403);
        assert!(!k.said(7, "yes") && !k.phone().state().https);
    }

    #[test]
    fn it_changes_three_things_and_no_others() {
        let k = kit("three");
        let c = k.sign_in();
        for (key, v) in [
            ("file", json!("other")),
            ("place", json!(6)),
            ("asks", json!("draft")),
            ("yes", json!("yes")),
            ("yes", Value::Null),
            ("job", json!("../7")),
            ("job", json!(-7)),
            ("job", json!(9)),
        ] {
            let mut q = yes(7);
            q[key] = v;
            assert!(k.act(&c, q)["error"].is_string(), "{key}");
        }
        assert!(!k.said(7, "yes") && !k.said(7, "no") && !k.said(7, "answer.part"));
        assert_eq!(k.act(&c, yes(7)), json!({ "ok": null }));
        let mut q = yes(7);
        q["yes"] = false.into();
        assert!(k.act(&c, q)["error"].is_string() && !k.said(7, "no"));
        for on in [true, true, false, false] {
            assert_eq!(k.act(&c, json!({ "what": "pause", "on": on })), json!({ "ok": null }));
            assert_eq!(k.home.join("pause").exists(), on);
        }
        assert!(k.act(&c, json!({ "what": "pause" }))["error"].is_string());
        for what in ["write", "link", "rm", "read", "", "chat"] {
            let q =
                json!({ "what": what, "path": "jobs/8/yes", "to": "jobs/8/yes", "text": "abc" });
            assert!(k.act(&c, q.clone())["error"].is_string(), "{what}");
            if what != "read" {
                assert!(k.read(&c, q)["error"].is_string(), "{what}");
            }
        }
        assert!(!k.said(8, "yes"));
    }

    #[cfg(unix)]
    #[test]
    fn stop_calls_kits_own_program_with_a_number() {
        use std::os::unix::fs::PermissionsExt;
        let k = kit("stop");
        let (c, exe, out) = (k.sign_in(), k.top.join("fake"), k.top.join("stopped"));
        fs::write(&exe, format!("#!/bin/sh\necho \"$@\" > '{}'\n", out.display())).unwrap();
        fs::set_permissions(&exe, fs::Permissions::from_mode(0o755)).unwrap();
        let stop = |exe: &str, job: Value| {
            fs::write(k.home.join("now.json"), json!({ "exe": exe }).to_string()).unwrap();
            k.act(&c, json!({ "what": "stop", "job": job }))
        };
        assert!(stop(&exe.to_string_lossy(), json!("7; rm"))["error"].is_string());
        assert!(stop("true", json!(7))["error"].is_string() && !out.exists());
        assert_eq!(stop(&exe.to_string_lossy(), json!(7)), json!({ "ok": null }));
        assert_eq!(fs::read_to_string(out).unwrap(), "stop j7\n");
    }

    #[test]
    fn no_path_leads_to_the_token_or_out() {
        let k = kit("paths");
        let c = k.sign_in();
        for p in [
            "/../token",
            "/token",
            "/%2e%2e/token",
            "/jobs/../token",
            "//token",
            "/phones.json",
            "/ask",
        ] {
            k.get(p, &c).nothing(404);
        }
        let (home, top) = (k.home.to_string_lossy(), k.top.to_string_lossy());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&k.top, k.home.join("jobs/9")).unwrap();
            // To Windows the first three are the token itself. Here they are files, so that it is the rule that refuses them.
            fs::create_dir(k.home.join("jobs/x")).unwrap();
            for name in
                ["7/token.", "7/TOKEN ", "7/token::$DATA", r"7\token", r"7/..\token", "x/asks"]
            {
                fs::write(k.home.join("jobs").join(name), "SECRET").unwrap();
            }
            let link = |to: &str, name| {
                std::os::unix::fs::symlink(k.top.join(to), k.home.join("jobs/7").join(name))
                    .unwrap()
            };
            link("token", "link");
            link("home/token", "inner");
        }
        fs::write(k.home.join("example.json"), "SECRET").unwrap();
        for path in [
            "token",
            "token.",
            "token ",
            "TOKEN",
            "token::$DATA",
            "../token",
            "%2e%2e/token",
            "%2e/token",
            "./token",
            "jobs/../token",
            "jobs/7/../../token",
            r"jobs\..\token",
            r"jobs\7\token",
            "jobs/7/token",
            "jobs/7/inner",
            "jobs/7/token.",
            "jobs/7/TOKEN ",
            "jobs/7/token::$DATA",
            r"jobs/7\token",
            r"jobs/7/..\token",
            "jobs/9/token",
            "jobs/7/link",
            "jobs/x/asks",
            "example.json",
            "",
            ".",
            "/",
            "//pc/x",
            r"\\pc\x",
            "C:/x",
            "C:x",
            &format!("{home}/token"),
            &format!("{top}/token"),
        ] {
            for what in ["read", "stat", "list", "picture"] {
                let got = k.read(&c, json!({ "what": what, "path": path, "from": 0, "most": 99 }));
                assert!(got["error"].is_string(), "{what} {path}: {got}");
            }
        }
        let got =
            k.read(&c, json!({ "what": "read", "path": "jobs/7/asks", "from": 1, "most": 6 }));
        assert_eq!(got["ok"], base64(br#""what""#));
        assert_eq!(k.read(&c, json!({ "what": "list", "path": "line" }))["ok"], json!(["7"]));
        // The page tells a file that is not there by these words.
        let none = k.read(&c, json!({ "what": "stat", "path": "pause" }));
        assert!(none["error"].as_str().unwrap().contains("os error 2"));
    }

    #[test]
    fn a_picture_is_a_picture_and_kit_has_named_it() {
        let k = kit("pictures");
        let (c, out, other) = (k.sign_in(), k.top.join("out.png"), k.top.join("other.png"));
        fs::write(&out, PNG).unwrap();
        fs::write(&other, PNG).unwrap();
        fs::write(k.top.join("list.txt"), PNG).unwrap();
        fs::write(k.top.join("text.png"), "SECRET").unwrap();
        fs::write(k.home.join("jobs/7/text.png"), "SECRET").unwrap();
        let line = |p: &Path| json!({ "picture": p }).to_string() + "\n";
        let day = ["list.txt", "text.png", "out.png"].map(|n| line(&k.top.join(n))).concat();
        fs::write(k.home.join(format!("days/{DAY}.jsonl")), day + "{\"pic").unwrap();
        let ask = |p: &str| k.read(&c, json!({ "what": "picture", "path": p }));
        assert_eq!(ask("jobs/7/after.png")["ok"], base64(PNG));
        if cfg!(unix) {
            assert_eq!(ask(&out.to_string_lossy())["ok"], base64(PNG));
        }
        for bad in [other, k.top.join("list.txt"), k.top.join("text.png")] {
            assert!(ask(&bad.to_string_lossy())["error"].is_string(), "{bad:?}");
        }
        for bad in [
            "jobs/7/asks",
            "jobs/7/text.png",
            "//pc/share/a.png",
            r"\\pc\share\a.png",
            "../out.png",
        ] {
            assert!(ask(bad)["error"].is_string(), "{bad}");
        }
        for id in ["thr_", "thr_a&calc", "x", "thr_a b", "--help"] {
            let got = k.read(&c, json!({ "what": "chat", "chat": id }));
            assert_eq!(got["error"], "no chat's number", "{id}");
        }
    }

    /// Beside kit's folder the player's: a job, a line, pictures of its own, and the same traps.
    fn with_player(name: &str) -> (Kit, PathBuf) {
        let k = kit(name);
        let home = k.top.join("player");
        for d in ["line", "days", "jobs/7", "jobs/x", "player/line"] {
            fs::create_dir_all(home.join(d)).unwrap();
        }
        for (p, b) in [
            ("token", &b"SECRET"[..]),
            ("jobs/7/token", b"SECRET"),
            ("jobs/7/key", b"SECRET"),
            ("days/key", b"SECRET"),
            ("days/key.txt", b"SECRET"),
            ("jobs/x/asks", b"SECRET"),
            ("player/now.json", b"SECRET"),
            ("example.json", b"SECRET"),
            ("jobs/7/asks", br#"{"what":"publish","place":5,"file":"abc"}"#),
            ("jobs/7/shot.png", PNG),
            ("line/12", b""),
        ] {
            fs::write(home.join(p), b).unwrap();
        }
        fs::write(home.join("now.json"), json!({ "at": data::now() }).to_string()).unwrap();
        (k, home)
    }

    #[test]
    fn the_players_folder_has_the_same_rules() {
        let k = kit("no-player");
        let got = k.read(&k.sign_in(), json!({ "what": "stat", "path": "player/now.json" }));
        // No such folder: to the page a file that is not there, no fault.
        assert!(["os error 2", "os error 3"].iter().any(|e| got["error"].to_string().contains(e)));

        let (k, home) = with_player("player");
        let c = k.sign_in();
        let ask = |what: &str, path: &str| {
            k.read(&c, json!({ "what": what, "path": path, "from": 0, "most": 99 }))
        };
        assert_eq!(ask("list", "player/line")["ok"], json!(["12"]));
        assert_eq!(ask("list", "line")["ok"], json!(["7"]));
        assert_eq!(ask("picture", "player/jobs/7/shot.png")["ok"], base64(PNG));
        assert!(ask("stat", "player/now.json")["ok"]["size"].is_number());
        assert!(ask("read", "player/jobs/7/asks")["ok"].is_string());

        // A folder that leads elsewhere, into kit's too, made as Windows makes one without asking.
        let link = |to: &Path, name: &str| {
            let at = home.join("jobs").join(name);
            #[cfg(windows)]
            assert!(
                std::process::Command::new("cmd")
                    .args(["/c", "mklink", "/J"])
                    .args([at.as_os_str(), to.as_os_str()])
                    .output()
                    .unwrap()
                    .status
                    .success()
            );
            #[cfg(unix)]
            std::os::unix::fs::symlink(to, at).unwrap();
        };
        link(&k.top, "8");
        link(&k.home.join("jobs").join("7"), "9"); // to `mklink` a "/7" is a switch
        assert!(home.join("jobs/9/after.png").exists());
        for path in [
            "token",
            "token.",
            "TOKEN ",
            "token::$DATA",
            "./token",
            "../token",
            "../home/token",
            "../home/now.json",
            "../player/now.json",
            "jobs/../token",
            "jobs/7/../../token",
            "jobs/7/token",
            "jobs/7/TOKEN.",
            "jobs/7/key",
            "days/key",
            "days/key.txt",
            r"jobs\7\token",
            r"..\home\now.json",
            "jobs/8/token",
            "jobs/8/home",
            "jobs/9/asks",
            "jobs/9/after.png",
            "jobs/x/asks",
            "example.json",
            "player",
            "player/now.json",
            "",
            ".",
            "/",
            "/now.json",
            "//pc/x",
            "C:/x",
            &home.join("token").to_string_lossy(),
            &home.join("now.json").to_string_lossy(),
            &k.home.join("now.json").to_string_lossy(),
        ] {
            for what in ["read", "stat", "list", "picture"] {
                let got = ask(what, &format!("player/{path}"));
                assert!(got["error"].is_string(), "{what} {path}: {got}");
            }
        }
        for path in ["player", "Player/now.json", r"player\now.json", "jobs/../player/now.json"] {
            for what in ["read", "stat", "list", "picture"] {
                assert!(ask(what, path)["error"].is_string(), "{what} {path}");
            }
        }
    }

    #[test]
    fn a_picture_elsewhere_is_shown_only_to_the_tool_that_named_it() {
        let (k, home) = with_player("whose");
        let (c, kits, theirs) = (k.sign_in(), k.top.join("kit.png"), k.top.join("theirs.png"));
        for (home, file) in [(&k.home, &kits), (&home, &theirs)] {
            fs::write(file, PNG).unwrap();
            let line = json!({ "picture": file }).to_string() + "\n";
            fs::write(home.join(format!("days/{DAY}.jsonl")), line).unwrap();
        }
        let ask = |from: &str, p: &Path| {
            let path = format!("{from}{}", p.display());
            k.read(&c, json!({ "what": "picture", "path": path }))["ok"].is_string()
        };
        assert!(ask("", &kits) && ask("player/", &theirs));
        assert!(!ask("", &theirs) && !ask("player/", &kits));
    }

    #[test]
    fn the_players_tool_is_paused_and_stopped_but_never_answered() {
        let (k, home) = with_player("player-does");
        let c = k.sign_in();
        for on in [true, true, false] {
            let q = json!({ "what": "pause", "in": "player", "on": on });
            assert_eq!(k.act(&c, q), json!({ "ok": null }));
            assert_eq!((home.join("pause").exists(), k.home.join("pause").exists()), (on, false));
        }
        k.act(&c, json!({ "what": "pause", "on": true }));
        assert!(!home.join("pause").exists() && k.home.join("pause").exists());
        for (key, v) in [
            ("in", json!("kit")),
            ("in", json!("")),
            ("in", json!("player/")),
            ("in", json!("../home")),
            ("in", json!(true)),
            ("in", json!(["player"])),
        ] {
            let mut q = json!({ "what": "pause", "on": false });
            q[key] = v.clone();
            assert!(k.act(&c, q)["error"].is_string() && k.home.join("pause").exists(), "{v}");
        }
        let mut q = yes(7);
        q["in"] = "player".into();
        assert!(k.act(&c, q)["error"].is_string());
        let said = |n: &str| home.join("jobs/7").join(n).exists();
        assert!(!said("yes") && !said("no") && !said("answer.part") && !k.said(7, "yes"));

        // Stopped by its own program and in its own folder; kit's stays out of it.
        let (exe, out) = (k.top.join("tool.cmd"), k.top.join("stopped"));
        let text = if cfg!(windows) {
            format!("@>\"{}\" echo %* in %KIT_HOME%", out.display())
        } else {
            format!("#!/bin/sh\necho \"$@\" in $KIT_HOME > '{}'\n", out.display())
        };
        fs::write(&exe, text).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&exe, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let q = json!({ "what": "stop", "in": "player", "job": 7 });
        assert!(k.act(&c, q.clone())["error"].is_string()); // its now.json names no program
        fs::write(home.join("now.json"), json!({ "exe": exe }).to_string()).unwrap();
        assert!(k.act(&c, json!({ "what": "stop", "job": 7 }))["error"].is_string());
        assert!(!out.exists());
        assert_eq!(k.act(&c, q), json!({ "ok": null }));
        let done = fs::read_to_string(out).unwrap();
        assert_eq!(done.trim(), format!("stop j7 in {}", home.display()));
    }

    #[test]
    fn what_is_not_a_plain_request_is_refused() {
        let k = kit("http1");
        let c = k.sign_in();
        let is = |bytes: String, status: u16| {
            let got = raw(k.port, bytes.as_bytes());
            // A door closed on somebody who still talks can swallow the status.
            assert!(
                got.is_none_or(|g| {
                    g.nothing(status);
                    true
                }),
                "{status}: {}",
                &bytes[..bytes.len().min(90)]
            );
        };
        let good = format!("Host: pc.tail.ts.net\r\nOrigin: {PC}\r\nCookie: {c}\r\n");
        let post = |more: &str, body: &str| format!("POST /ask HTTP/1.1\r\n{good}{more}\r\n{body}");
        assert_eq!(raw(k.port, post("Content-Length: 2\r\n", "[]").as_bytes()).unwrap().text, "[]");
        let began = Instant::now();
        is(format!("GET / HTTP/1.1\r\n{good}"), 408); // no end
        is(post("Content-Length: 9\r\n", "[]"), 408); // it says more than comes
        assert!(began.elapsed() < Duration::from_secs(4));
        is(post("Content-Length: 1\r\n", "[]"), 400); // more comes than it says
        is(post("", "[]"), 400);
        is(post("Content-Length: 2\r\n", &format!("[]GET / HTTP/1.1\r\n{good}\r\n")), 400); // two in one
        is(format!("GET / HTTP/1.1\r\n{good}\r\nGET / HTTP/1.1\r\n{good}\r\n"), 400);
        is(format!("GET / HTTP/1.1\r\n{good}X: {}\r\n\r\n", "x".repeat(HEAD)), 431);
        is(format!("GET / HTTP/1.1\r\n{good}X: {}", "x".repeat(3 * HEAD)), 431);
        is(post("Content-Length: 4097\r\n", &" ".repeat(4097)), 413);
        is(post("Content-Length: 99999999999999999999999\r\n", "[]"), 413);
        let cookies = "Cookie: a=b\r\n".repeat(2);
        for twice in
            ["Host: pc.tail.ts.net\r\n", "Origin: x\r\n", "Content-Length: 2\r\n", &cookies]
        {
            is(post(&format!("Content-Length: 2\r\n{twice}"), "[]"), 400);
        }
        for odd in ["Content-Length: +2\r\n", "Content-Length: \r\n"] {
            is(post(odd, "[]"), 400);
        }
        for odd in [
            "Transfer-Encoding: chunked\r\n",
            " folded: x\r\n",
            "no colon\r\n",
            "X : a\r\n",
            "X: a\nb\r\n",
            "X: a\0\r\n",
        ] {
            is(post(&format!("Content-Length: 2\r\n{odd}"), "[]"), 400);
        }
        for first in [
            "GET / HTTP/1.0",
            "GET / HTTP/2",
            "GET  / HTTP/1.1",
            "GET /",
            "PUT / HTTP/1.1",
            "get / HTTP/1.1",
            "",
        ] {
            is(format!("{first}\r\n{good}\r\n"), 400);
        }
        assert_eq!(k.get("/", &c).status, 200);
    }

    #[test]
    fn a_slow_talker_does_not_hold_the_door() {
        let k = kit("slow");
        // A byte now and then: the time counts for the whole request, not for each byte.
        let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, k.port)).unwrap();
        let began = Instant::now();
        while s.write_all(b"G").is_ok() && began.elapsed() < Duration::from_secs(3) {
            thread::sleep(Duration::from_millis(50));
        }
        assert!(began.elapsed() < Duration::from_secs(2));
        // Sixteen that say nothing: the next one waits, never more than sixteen are heard, and all of them get out.
        let quiet = [(); MOST + 4].map(|()| TcpStream::connect((Ipv4Addr::LOCALHOST, k.port)));
        thread::sleep(Duration::from_millis(150));
        assert_eq!(*lock(&k.phone().all.busy), MOST);
        assert_eq!(k.get("/", "").status, 200);
        drop(quiet);
    }

    /// Red when the phone gets again what it has, when it does not get what is new, or when its mark is not looked at.
    #[test]
    fn a_question_waits_for_what_is_new_and_a_wrong_mark_brings_everything() {
        let k = kit("news");
        let c = k.sign_in();
        let now = |at: i64, gb: f64, part: &str| {
            let one = json!({ "job": 7, "gb": gb, "part": part });
            let text = json!({ "at": at, "studios": [one] }).to_string();
            fs::write(k.home.join("now.json"), text).unwrap();
        };
        let ask = |mark: u64| {
            let begin = Instant::now();
            let got = k.post("/wait", &c, "", json!(mark));
            assert!(begin.elapsed() < Duration::from_millis(4_500), "it has waited to its end");
            assert!(got.status == 200 && got.head.contains("Content-Length"));
            let now = format!("X-Now: {} ", k.clock.load(SeqCst));
            assert!(got.head.contains(&now), "a time from before it waited: {}", got.head);
            let all = got.json();
            let mut keys: Vec<_> = all["set"].as_object().unwrap().keys().cloned().collect();
            keys.retain(|key| key != "pc" && !key.contains("player/"));
            (all["mark"].as_u64().unwrap(), keys.join(", "))
        };
        let start = k.clock.load(SeqCst);
        now(start, 1.0, "click");
        let (mark, first) = ask(0);
        for key in ["read now.json", "list line", "stat pause", "read jobs/7/asks"] {
            assert!(first.contains(key), "{key} is not in {first}");
        }
        // Each of these is there before the question, so none waits.
        now(start, 1.5, "shot");
        let (mark, new) = ask(mark);
        assert_eq!(new, "read now.json");
        fs::write(k.home.join("pause"), "").unwrap();
        now(start, 1.6, "shot");
        let (mark, new) = ask(mark);
        assert_eq!(new, "read now.json, stat pause", "what has moved comes along");
        fs::write(k.home.join("jobs/7/yes"), "").unwrap();
        let (mark, new) = ask(mark);
        assert_eq!(new, "stat jobs/7/yes");
        for odd in ["null", "0", "false", "\"\"", "", "[1", "{\"studios\":[null,0]}"] {
            fs::write(k.home.join("now.json"), odd).unwrap();
            let all = k.post("/wait", &c, "", json!(0)).json();
            assert_eq!(all["set"]["read now.json"]["ok"], base64(odd.as_bytes()), "{odd}");
        }
        now(start, 1.6, "shot");
        assert_eq!(ask(mark).1, ask(0).1, "an old mark brings everything");
        // The hub is silent for 10 s: that is new, though its file is not.
        let (mark, _) = ask(0);
        thread::scope(|s| {
            s.spawn(|| {
                thread::sleep(Duration::from_millis(300));
                k.later(10_001);
            });
            assert_eq!(ask(mark).1, "");
        });
    }

    /// Red when a number that moves by itself ends the wait: most of the time some job waits for memory.
    #[test]
    fn numbers_that_only_move_do_not_end_the_wait() {
        let k = kit("moves");
        let (c, at) = (k.sign_in(), k.clock.load(SeqCst));
        let now = |i: u64, why: &str| {
            let text = json!({ "at": at, "studios": [{ "job": 7, "gb": i, "cpu": i }], "trouble": [{ "say": "x", "since": i }],
                "waiting": [{ "job": 8, "why": format!("{why} {}.{} GB, 2 to give", i / 10, i % 10) }] });
            // Never half a file: that would be news.
            fs::write(k.home.join("part"), text.to_string()).unwrap();
            let put = |_| {
                let done = fs::rename(k.home.join("part"), k.home.join("now.json")).is_ok();
                thread::sleep(Duration::from_millis(if done { 0 } else { 10 }));
                done
            };
            assert!((0..500).any(put));
        };
        let ask = |mark: &Value| k.post("/wait", &c, "", mark.clone()).json();
        let over = AtomicBool::new(false);
        now(0, "needs");
        thread::scope(|s| {
            s.spawn(|| {
                // It ends by itself too: a question that fails never sets `over`.
                for i in (1..150).take_while(|_| !over.load(SeqCst)) {
                    now(i, "needs");
                    thread::sleep(Duration::from_millis(200));
                }
            });
            // A file that another program holds for a moment is news as well: one whole wait of three is enough.
            let whole = (0..3).any(|_| {
                let (first, begin) = (ask(&json!(0)), Instant::now());
                let next = ask(&first["mark"]);
                next["set"]["read now.json"]["ok"].is_string()
                    && begin.elapsed() > Duration::from_millis(4_500)
            });
            over.store(true, SeqCst);
            assert!(whole, "a number ended the wait");
        });
        now(1, "needs");
        let first = ask(&json!(0));
        now(1, "waits for");
        let begin = Instant::now();
        ask(&first["mark"]);
        assert!(begin.elapsed() < Duration::from_millis(4_500), "another reason is news");
    }

    /// Red when an older question of the same phone keeps its place, or when one holds up the end or outlives its login.
    #[test]
    fn a_newer_question_sets_the_older_one_free() {
        let mut k = kit("free");
        let c = k.sign_in();
        k.post("/wait", "", "", json!(0)).nothing(401);
        let head = format!("Host: pc.tail.ts.net\r\nOrigin: {PC}\r\nCookie: {c}\r\n");
        let port = k.port;
        let open = |mark: u64| {
            let body = mark.to_string();
            let long = format!("Content-Length: {}\r\n", body.len());
            let q = format!("POST /wait HTTP/1.1\r\n{long}{head}\r\n{body}");
            let waits = thread::spawn(move || raw(port, q.as_bytes()).map_or(0, |got| got.status));
            thread::sleep(Duration::from_millis(150));
            waits
        };
        let mark = || k.post("/wait", &c, "", json!(0)).json()["mark"].as_u64().unwrap();
        let older = open(mark());
        assert!(!older.is_finished(), "nothing is new: it waits");
        let mark = mark();
        assert_eq!(older.join().unwrap(), 409);
        let last = open(mark);
        k.phone().forget(k.phone().phones()[0].id).unwrap();
        assert_eq!(last.join().unwrap(), 409);
        k.phone = None;
        assert!(raw(port, b"GET / HTTP/1.1\r\n\r\n").is_none());
    }

    #[test]
    fn a_stopped_server_is_gone() {
        let mut k = kit("stopped");
        let c = k.sign_in();
        let once = k.fresh(&c);
        assert!(k.phone().all.host == "pc.tail.ts.net");
        // One that is half through when it stops.
        let body = yes(7).to_string();
        let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, k.port)).unwrap();
        let head = format!(
            "POST /do HTTP/1.1\r\nHost: pc.tail.ts.net\r\nOrigin: {PC}\r\nCookie: {c}\r\n{once}Content-Length: {}\r\n\r\n",
            body.len()
        );
        s.write_all(head.as_bytes()).unwrap();
        thread::sleep(Duration::from_millis(100));
        k.phone = None;
        let _ = s.write_all(body.as_bytes());
        let mut out = vec![];
        let _ = s.read_to_end(&mut out);
        assert!(out.is_empty() && !k.said(7, "yes"));
        assert!(raw(k.port, b"GET / HTTP/1.1\r\n\r\n").is_none());
    }

    #[test]
    fn it_listens_on_this_pc_only_and_knows_its_day() {
        let k = kit("here");
        let all = File::open("/proc/net/tcp").map(|mut f| {
            let mut t = String::new();
            f.read_to_string(&mut t).map(|_| t).unwrap_or_default()
        });
        if let Ok(all) = all {
            let port = format!(":{:04X} 00000000:0000 0A", k.port);
            let at: Vec<_> = all.lines().filter(|l| l.contains(&port)).collect();
            assert!(at.len() == 1 && at[0].contains(" 0100007F:"), "{at:?}");
        }
        let c = k.sign_in();
        let page = k.get("/", &c);
        let now = k.clock.load(SeqCst);
        assert!(page.text.contains(&format!("name=\"kit-phone\" content=\"{now} {DAY}\"")));
        assert!(page.head.contains(&format!("X-Now: {now} {DAY}")));
        // Only the header's rules count on the phone: the page's own ones forbid the web app's files.
        assert!(
            !page.text.contains("http-equiv") && page.head.contains("script-src 'self' 'sha256-")
        );
        for origin in
            ["pc.ts.net", "https://", "https://a/b", "https://a b", "ftp://a", "https://a\r\nX: y"]
        {
            let clock = Box::new(|| 0);
            assert!(
                start_in(k.top.clone(), k.home.clone(), k.home.clone(), 0, origin, ARRIVE, clock)
                    .is_err(),
                "{origin}"
            );
        }
    }

    #[test]
    fn hashes_and_numbers() {
        assert_ne!(random().unwrap(), random().unwrap());
        #[cfg(windows)] // FIPS 180-2, "abc"
        assert_eq!(
            hex(&sha256("abc").unwrap()),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(same("ab", "ab") && !same("ab", "abc") && !same("", "a") && !same("ab", "aa"));
        assert_eq!((base64(b"fo"), base64(&[0xfb, 0xff, 0xfe])), ("Zm8=".into(), "+//+".into()));
    }
}
