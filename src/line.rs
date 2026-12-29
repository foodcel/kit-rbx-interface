//! The switch for the iPhone's way in (phone.rs): off until the owner turns it on, and on again at the next start only if it was on.
use crate::{phone, view};
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;

const PORT: u16 = 4190;

pub struct Line {
    home: PathBuf,
    file: Option<PathBuf>,
    on: bool,
    address: String,
    port: u16,
    runs: Option<phone::Phone>,
    error: String,
}

/// `https://pc.name.ts.net`, with a port at most. A path, a name before an `@` or anything else is no address.
fn address(text: &str) -> Option<String> {
    let text = text.trim().to_lowercase();
    let host = text.strip_prefix("https://")?;
    let host = host.strip_suffix('/').unwrap_or(host);
    let (name, port) = host.split_once(':').unwrap_or((host, "443"));
    let good = name.len() < 254
        && name.contains('.')
        && name.split('.').all(|part| {
            !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        });
    let number = port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok();
    (good && number).then(|| format!("https://{host}"))
}

impl Line {
    /// `file` keeps address, port and on or off.
    pub fn new(home: PathBuf, file: Option<PathBuf>) -> Self {
        let text = file.as_ref().and_then(|f| fs::read(f).ok()).unwrap_or_default();
        // Half written or by another hand: off.
        let v: Value = serde_json::from_slice(&text).unwrap_or_default();
        let port = v["port"].as_u64().and_then(|p| p.try_into().ok()).filter(|p| *p > 0);
        let mut line = Line {
            home,
            file,
            on: v["on"] == true,
            address: v["address"].as_str().and_then(address).unwrap_or_default(),
            port: port.unwrap_or(PORT),
            runs: None,
            error: String::new(),
        };
        if line.on {
            // It stays on in the file when this start does not work: the port may be free next time.
            line.error = line.start().err().unwrap_or_default();
        }
        line
    }

    fn start(&mut self) -> Result<(), String> {
        if self.address.is_empty() {
            return Err("copy the address that Tailscale shows, then put it in here".into());
        }
        // The old one ends first: both want the same port.
        self.runs = None;
        self.runs = Some(phone::start(self.home.clone(), self.port, &self.address)?);
        Ok(())
    }

    fn keep(&self) -> Result<(), String> {
        let file = self.file.as_ref().ok_or("LOCALAPPDATA is not set")?;
        let what = json!({ "on": self.on, "address": self.address, "port": self.port });
        file.parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(file, what.to_string()))
            .map_err(|e| format!("this could not be written down: {e}"))
    }

    fn done(&mut self, how: Result<(), String>) {
        self.error = how.err().unwrap_or_default();
    }

    pub fn switch(&mut self, on: bool) {
        let how = if on { self.start() } else { Ok(()) };
        if !on {
            self.runs = None;
        }
        self.on = on && how.is_ok();
        let kept = self.keep();
        self.done(how.and(kept));
        // Nobody is in yet: the code is what he needs next.
        if self.on && self.error.is_empty() && self.shown().phones.is_empty() {
            self.code();
        }
    }

    pub fn address(&mut self, text: &str) {
        let how = match address(text) {
            None => Err("this is no address like https://pc.name.ts.net".into()),
            Some(new) => {
                self.address = new;
                let started = if self.on { self.start() } else { Ok(()) };
                started.and(self.keep())
            }
        };
        self.done(how);
    }

    pub fn code(&mut self) {
        let how = match &self.runs {
            Some(p) => p.code().map(|_| ()),
            None => Err("switch the iPhone on first".into()),
        };
        self.done(how);
    }

    pub fn forget(&mut self, id: u64) {
        let how = match &self.runs {
            Some(p) => p.forget(id),
            None => Err("switch the iPhone on first".into()),
        };
        self.done(how);
    }

    /// What the view shows of it.
    pub fn shown(&self) -> view::Phone {
        let phones = self.runs.as_ref().map(phone::Phone::phones).unwrap_or_default();
        view::Phone {
            on: self.runs.is_some(),
            address: self.address.clone(),
            code: self.runs.as_ref().and_then(|p| p.state().code),
            phones: phones.into_iter().map(|p| (p.id, p.name, p.last)).collect(),
            error: self.error.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_plain_https_address() {
        let ok = |t| address(t).unwrap_or_default();
        assert_eq!(ok(" https://PC.name.ts.net/\r\n"), "https://pc.name.ts.net");
        assert_eq!(ok("https://pc.name.ts.net:8443"), "https://pc.name.ts.net:8443");
        for bad in [
            "",
            "http://pc.name.ts.net",
            "https://",
            "https://pc",
            "https://pc.ts.net/x",
            "https://pc.ts.net//",
            "https://me@pc.ts.net",
            "https://pc.ts.net:",
            "https://pc.ts.net:99999",
            "https://pc.ts.net?x",
            "https://pc..net",
            "https://pc.ts.net\nhttps://b.ts.net",
        ] {
            assert_eq!(address(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn off_until_it_is_switched_on() {
        let dir = std::env::temp_dir().join(format!("kit-line-{}", std::process::id()));
        let file = dir.join("phone.json");
        let new = || Line::new(dir.clone(), Some(file.clone()));
        let mut line = new();
        line.address("https://pc.name.ts.net");
        assert!(!line.shown().on && line.shown().error.is_empty());
        // The address alone does not turn it on, not at the next start either.
        let mut line = new();
        assert_eq!((line.shown().on, &*line.shown().address), (false, "https://pc.name.ts.net"));
        line.code();
        assert!(line.shown().code.is_none() && !line.shown().error.is_empty());
        line.address("https://pc.name.ts.net/path");
        assert_eq!(&*line.shown().address, "https://pc.name.ts.net");
        // A damaged file is off too.
        fs::write(&file, "{\"on\": tr").unwrap();
        assert!(!new().shown().on);
        let _ = fs::remove_dir_all(&dir);
    }
}
