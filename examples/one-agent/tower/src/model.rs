//! The language model, asked over the network: a model runner that answers
//! `POST /api/generate`. The model is not spoken to. It is given a text and writes on from
//! where the text ends, up to the end of the line.
//!
//! A call takes seconds, and the agent's process has a cycle of a small part of a second. So a
//! call runs on a thread of its own, and the agent looks in every cycle whether it has ended.
//! A call can be cut short: its connection is closed, and whatever it answers is dropped.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How long the model runner may take to answer one request.
const PATIENCE: Duration = Duration::from_secs(180);

struct Slot {
    /// The call that is wanted now. An answer to any other call is dropped.
    id: u64,
    done: Option<Result<(String, String), String>>,
    stream: Option<TcpStream>,
}

pub struct Model {
    at: String,
    name: String,
    slot: Arc<Mutex<Slot>>,
}

impl Model {
    pub fn new(at: &str, name: &str) -> Model {
        Model { at: at.to_string(), name: name.to_string(), slot: Arc::new(Mutex::new(Slot { id: 0, done: None, stream: None })) }
    }

    /// Asks for one line, which is begun for the model with "I". What comes back is the
    /// line, and nothing as the action.
    pub fn start_one(&self, id: u64, so_far: String, most: u32) {
        {
            let mut s = self.slot.lock().unwrap();
            s.id = id;
            s.done = None;
        }
        let (at, name, slot) = (self.at.clone(), self.name.clone(), self.slot.clone());
        std::thread::spawn(move || {
            let r = ask(&at, &name, &so_far, most, &slot, id).map(|t| (format!("I{t}").split_whitespace().collect::<Vec<_>>().join(" "), String::new()));
            let mut s = slot.lock().unwrap();
            if s.id == id {
                s.done = Some(r);
                s.stream = None;
            }
        });
    }

    /// Begins a turn. The text ends where the thought begins, with its first word "I".
    /// The thought is asked for first, and then the action, one line each. The action can
    /// be begun for the model, as with " log": then it writes on from there.
    pub fn start(&self, id: u64, so_far: String, begun: String) {
        {
            let mut s = self.slot.lock().unwrap();
            s.id = id;
            s.done = None;
        }
        let (at, name, slot) = (self.at.clone(), self.name.clone(), self.slot.clone());
        std::thread::spawn(move || {
            let turn = || -> Result<(String, String), String> {
                let thought = format!("I{}", ask(&at, &name, &so_far, 220, &slot, id)?);
                let thought = thought.split_whitespace().collect::<Vec<_>>().join(" ");
                let then = format!("{}{thought}\naction:{begun}", &so_far[..so_far.len() - 1]);
                let wrote = ask(&at, &name, &then, 160, &slot, id)?;
                // What was begun for it stays a word of its own, whatever it writes next.
                let action = if begun.is_empty() { wrote } else { format!("{begun} {wrote}") };
                Ok((thought, action.split_whitespace().collect::<Vec<_>>().join(" ")))
            };
            let r = turn();
            let mut s = slot.lock().unwrap();
            if s.id == id {
                s.done = Some(r);
                s.stream = None;
            }
        });
    }

    /// What the call answered, if it has ended: the thought and the action, or why not.
    pub fn take(&self, id: u64) -> Option<Result<(String, String), String>> {
        let mut s = self.slot.lock().unwrap();
        if s.id == id { s.done.take() } else { None }
    }

    /// Cuts the running call short.
    pub fn cancel(&self) {
        let mut s = self.slot.lock().unwrap();
        s.id = 0;
        s.done = None;
        if let Some(stream) = s.stream.take() {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }
}

/// A text as it stands inside a JSON document.
fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The text of one field of a JSON document, if the field is there and holds a text.
fn field(body: &str, key: &str) -> Option<String> {
    let mark = format!("\"{key}\":");
    let rest = body[body.find(&mark)? + mark.len()..].trim_start();
    let mut chars = rest.chars();
    if chars.next()? != '"' {
        return None;
    }
    fn hex4(chars: &mut std::str::Chars) -> Option<u32> {
        let mut v = 0;
        for _ in 0..4 {
            v = v * 16 + chars.next()?.to_digit(16)?;
        }
        Some(v)
    }
    let mut out = String::new();
    loop {
        match chars.next()? {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                'b' => out.push('\u{8}'),
                'f' => out.push('\u{c}'),
                '/' => out.push('/'),
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                'u' => {
                    let hi = hex4(&mut chars)?;
                    let code = if (0xD800..0xDC00).contains(&hi) {
                        if chars.next()? != '\\' || chars.next()? != 'u' {
                            return None;
                        }
                        let lo = hex4(&mut chars)?;
                        if !(0xDC00..0xE000).contains(&lo) {
                            return None;
                        }
                        0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                    } else {
                        hi
                    };
                    out.push(char::from_u32(code)?);
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
}

/// What the model writes next, up to the end of the line and at most `most` tokens.
fn ask(at: &str, name: &str, prompt: &str, most: u32, slot: &Arc<Mutex<Slot>>, id: u64) -> Result<String, String> {
    let body = format!(
        "{{\"model\":{},\"stream\":false,\"raw\":true,\"keep_alive\":\"30m\",\"prompt\":{},\"options\":{{\"temperature\":0.7,\"num_ctx\":12288,\"num_predict\":{most},\"stop\":[\"\\n\",\"<|im_end|>\",\"<|im_start|>\",\"<|endoftext|>\"]}}}}",
        quoted(name),
        quoted(prompt)
    );
    let addr = at.to_socket_addrs().map_err(|_| format!("{at} is not found"))?.next().ok_or(format!("{at} is not found"))?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5)).map_err(|_| format!("{at} does not take a connection"))?;
    let _ = stream.set_read_timeout(Some(PATIENCE));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(20)));
    {
        let mut s = slot.lock().unwrap();
        if s.id != id {
            return Err("cut short".into());
        }
        s.stream = stream.try_clone().ok();
    }
    let head = format!("POST /api/generate HTTP/1.0\r\nHost: {at}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
    stream.write_all(head.as_bytes()).and_then(|_| stream.write_all(body.as_bytes())).map_err(|_| "the request could not be sent".to_string())?;
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply).map_err(|_| "no answer came in time, or the call was cut short".to_string())?;
    let reply = String::from_utf8_lossy(&reply).to_string();
    let (head, body) = reply.split_once("\r\n\r\n").ok_or("the answer was not whole".to_string())?;
    let status = head.lines().next().unwrap_or("");
    if status.split_whitespace().nth(1) != Some("200") {
        let why = field(body, "error").unwrap_or_default();
        return Err(format!("the model runner said: {status} {why}").trim().to_string());
    }
    if head.to_ascii_lowercase().contains("transfer-encoding: chunked") {
        return Err("the answer came in a form this program does not read".into());
    }
    field(body, "response").ok_or("the answer held no text".to_string())
}
