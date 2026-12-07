//! The real emulator: QEMU, started as the workspace's runner starts it, with its own debug
//! stub open on the host's loopback and the machine held before its first instruction.
//! `records/briefs/79`, decided 1 and 6: nothing is added to the kernel and nothing in it is
//! turned on; the machine is read from outside, as a person with the emulator's own tools
//! would read it.
//!
//! The stub is asked, as soon as the program connects, for the machine's physical memory,
//! so an address is the machine's own and not a hart's view. It has no way to leave out
//! acknowledgements, so each of its replies is acknowledged.
//! The console is read on a thread of its own, as bytes as they come, never stopping: rows
//! have no newline, so nothing is cut at one and nothing trimmed. What the emulator says on
//! its own error stream goes to the program's. The machine's counter is read
//! where the machine shows it in memory, and where each hart is from its registers, its
//! general registers and its program counter, which the stub gives for each hart in one
//! reply.
//!
//! The emulator's input is a pipe, as the runner's way has it, shared with the emulator's
//! monitor: the program types into it only with the machine stopped, and never the
//! monitor's escape, 01 (`records/briefs/93-handback.md`, tries 3 and 7).
//!
//! The emulator the program starts, the program ends: by the stub's own word for it, and
//! where it is not gone in a while, by the process the program started; and if the program
//! leaves without ending it, when the value is dropped, by the process. One that ends by
//! itself, by the machine's shutdown, is found ended, with its status.

use crate::emulator::{Emulator, Heard};
use crate::failure::Failure;
use crate::gdb;
use crate::keys::ByKeys;
use crate::runner::{runner, CONFIG};
use crate::stopped::{Seen, GENERAL};
use sos_clock::RATE;
use sos_types::{Hart, HARTS};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

/// Where the `virt` machine shows its counter in memory: its timer's `mtime`, a word at
/// `0x0200_bff8`. QEMU's own; the counter is no stored thing, and nothing of `parts` names
/// a device.
const COUNTER_AT: usize = 0x0200_bff8;

/// The machine's word.
const WORD: usize = 8;

/// How many bytes one read or write of memory asks for: well inside the stub's packet.
const CHUNK: usize = 0x8000;

/// How many bytes of the console one read of it takes at most.
const CONSOLE_CHUNK: usize = 0x1000;

/// How long the program waits for the stub to listen, and for the emulator to be gone.
const PATIENCE: Duration = Duration::from_secs(20);

/// How long the program waits for any one reply of the stub.
const REPLY: Duration = Duration::from_secs(20);

/// The emulator, running the kernel.
#[derive(Debug)]
pub struct Qemu {
    /// The emulator's process.
    child: Child,
    /// The emulator's input, which the runner's way shares with its monitor: what is typed.
    input: ChildStdin,
    /// The stub.
    stub: TcpStream,
    /// What the stub sent and the program has not yet taken.
    buffer: Vec<u8>,
    /// The console's bytes, as the reader read them.
    heard: Receiver<Vec<u8>>,
    /// Whether the machine goes on.
    running: bool,
    /// When the machine was last stopped, while it is.
    since: Option<Instant>,
    /// How long it was stopped before that.
    stopped: Duration,
    /// Whether the emulator has been ended.
    ended: bool,
}

impl Qemu {
    /// Sends `body` as a packet.
    fn send(&mut self, body: &str) -> Result<(), Failure> {
        self.stub.write_all(&gdb::packet(body)).map_err(host)
    }

    /// The next reply of the stub, acknowledged.
    fn reply(&mut self) -> Result<Vec<u8>, Failure> {
        let mut chunk = [0_u8; 0x1_0000];
        loop {
            if let Some(reply) = gdb::take(&mut self.buffer) {
                self.stub.write_all(b"+").map_err(host)?;
                return reply;
            }
            let got = self.stub.read(&mut chunk).map_err(host)?;
            if got == 0 {
                return Err(Failure::Stub("the stub closed".to_string()));
            }
            self.buffer
                .extend_from_slice(chunk.get(..got).unwrap_or_default());
        }
    }

    /// Sends `body` and gives the reply.
    fn ask(&mut self, body: &str) -> Result<Vec<u8>, Failure> {
        self.send(body)?;
        self.reply()
    }

    /// Sends `body` and requires the reply `OK`.
    fn ok(&mut self, body: &str) -> Result<(), Failure> {
        let reply = self.ask(body)?;
        if reply == b"OK" {
            Ok(())
        } else {
            Err(said(body, &reply))
        }
    }

    /// Requires the machine to be stopped, for what can only be done so.
    fn stopped(&self) -> Result<(), Failure> {
        if self.running {
            Err(Failure::Stub("asked while the machine goes on".to_string()))
        } else {
            Ok(())
        }
    }

    /// Sets a breakpoint at `at`, an address as every hart's kernel has it linked, for every
    /// hart: the stub's own, with the machine stopped. The measure sets each once, before
    /// the machine's first instruction, and never changes it, since a change makes the
    /// emulator translate the code afresh, which the counter counts (`records/briefs/144`,
    /// "Read first", 2).
    pub fn breakpoint(&mut self, at: u64) -> Result<(), Failure> {
        self.stopped()?;
        self.ok(&format!("Z1,{at:x},4"))
    }

    /// Waits for the machine, let go on, to stop by itself, at a breakpoint, or to end, as
    /// the stub says; a failure where it says neither in the time any reply is given.
    pub fn halted(&mut self) -> Result<Halted, Failure> {
        if !self.running {
            return Err(Failure::Stub("waited for a stop while stopped".to_string()));
        }
        let reply = self.reply()?;
        self.running = false;
        self.since = Some(Instant::now());
        match reply.first() {
            Some(b'T' | b'S') => Ok(Halted::Stopped),
            Some(b'W' | b'X') => Ok(Halted::Ended),
            _ => Err(said("a stop", &reply)),
        }
    }

    /// Steps `hart` one instruction, the others held: past a breakpoint it is held at, with
    /// the breakpoint in place, as the stub steps over one.
    pub fn step(&mut self, hart: Hart) -> Result<(), Failure> {
        self.stopped()?;
        let thread = hart.index().saturating_add(1);
        let body = format!("vCont;s:p01.{thread:02x}");
        let reply = self.ask(&body)?;
        if gdb::is_stop(&reply) {
            Ok(())
        } else {
            Err(said(&body, &reply))
        }
    }

    /// Where each hart is: its program counter, as its kernel's pages map it.
    pub fn pcs(&mut self) -> Result<[u64; HARTS], Failure> {
        self.stopped()?;
        let mut pcs = [0; HARTS];
        for (thread, pc) in (1..).zip(pcs.iter_mut()) {
            self.ok(&format!("Hgp01.{thread:02x}"))?;
            let reply = self.ask(&format!("p{PC:x}"))?;
            *pc = gdb::word(&reply).ok_or_else(|| said("the program counter", &reply))?;
        }
        Ok(pcs)
    }
}

/// The number the stub gives a hart's program counter by: after the 32 general registers.
const PC: usize = GENERAL;

/// What the machine did once let go on, as the stub said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Halted {
    /// It stopped by itself: a hart came to a breakpoint.
    Stopped,
    /// It ended.
    Ended,
}

/// A port of the host's loopback no one listens on now, for the stub.
fn free_port() -> Result<u16, Failure> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(host)?;
    Ok(listener.local_addr().map_err(host)?.port())
}

/// The host's failure, in words.
fn host(error: std::io::Error) -> Failure {
    Failure::Host(error.to_string())
}

/// A reply that is not the one asked for.
fn said(body: &str, reply: &[u8]) -> Failure {
    Failure::Stub(format!(
        "asked {}, it said {}",
        body.get(..40).unwrap_or(body),
        String::from_utf8_lossy(reply.get(..80).unwrap_or(reply))
    ))
}

impl Emulator for Qemu {
    fn start(kernel: &Path) -> Result<Qemu, Failure> {
        let runner = runner(CONFIG)
            .ok_or_else(|| Failure::Start("no runner in the configuration".to_string()))?;
        let port = free_port()?;
        let mut child = Command::new(&runner.program)
            .args(&runner.arguments)
            .arg(kernel)
            .args(["-gdb", &format!("tcp:127.0.0.1:{port}"), "-S"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|error| Failure::Start(format!("{}: {error}", runner.program)))?;
        let (send, heard) = channel();
        if let Some(mut out) = child.stdout.take() {
            // The reader never stops reading while the emulator runs: an emulator whose
            // console nobody reads holds the whole machine in its write
            // (`records/briefs/93-handback.md`, try 6).
            thread::spawn(move || {
                let mut chunk = [0_u8; CONSOLE_CHUNK];
                loop {
                    let got = match out.read(&mut chunk) {
                        Ok(0) | Err(_) => return,
                        Ok(got) => got,
                    };
                    let bytes = chunk.get(..got).unwrap_or_default().to_vec();
                    if send.send(bytes).is_err() {
                        return;
                    }
                }
            });
        }
        let input = child
            .stdin
            .take()
            .ok_or_else(|| Failure::Start("no input to the emulator".to_string()))?;
        let stub = connect(&mut child, port)?;
        stub.set_read_timeout(Some(REPLY)).map_err(host)?;
        stub.set_nodelay(true).map_err(host)?;
        let mut qemu = Qemu {
            child,
            input,
            stub,
            buffer: Vec::new(),
            heard,
            running: false,
            since: Some(Instant::now()),
            stopped: Duration::ZERO,
            ended: false,
        };
        let supported = qemu.ask("qSupported:multiprocess+")?;
        if !supported.starts_with(b"PacketSize=") {
            return Err(said("qSupported", &supported));
        }
        qemu.ok("Qqemu.PhyMemMode:1")?;
        let stop = qemu.ask("?")?;
        if !gdb::is_stop(&stop) {
            return Err(said("?", &stop));
        }
        Ok(qemu)
    }

    fn go_on(&mut self) -> Result<(), Failure> {
        self.stopped()?;
        self.send("c")?;
        self.running = true;
        if let Some(since) = self.since.take() {
            self.stopped = self.stopped.saturating_add(since.elapsed());
        }
        Ok(())
    }

    fn stop(&mut self) -> Result<(), Failure> {
        if !self.running {
            return Ok(());
        }
        self.stub.write_all(&[0x03]).map_err(host)?;
        let reply = self.reply()?;
        if !gdb::is_stop(&reply) {
            return Err(said("a stop", &reply));
        }
        self.running = false;
        self.since = Some(Instant::now());
        Ok(())
    }

    fn heard(&mut self, limit: Duration) -> Result<Heard, Failure> {
        let first = if self.running {
            self.heard.recv_timeout(limit).map_err(|error| match error {
                RecvTimeoutError::Timeout => TryRecvError::Empty,
                RecvTimeoutError::Disconnected => TryRecvError::Disconnected,
            })
        } else {
            self.heard.try_recv()
        };
        let mut bytes = match first {
            Ok(bytes) => bytes,
            Err(TryRecvError::Empty) => return Ok(Heard::Nothing),
            Err(TryRecvError::Disconnected) => return Ok(Heard::Ended),
        };
        while let Ok(more) = self.heard.try_recv() {
            bytes.extend_from_slice(&more);
        }
        Ok(Heard::Bytes(bytes))
    }

    fn pass(&mut self, counts: u64) -> Result<(), Failure> {
        if self.running {
            let nanos = counts.saturating_mul(1_000_000_000_u64.checked_div(RATE).unwrap_or(0));
            thread::sleep(Duration::from_nanos(nanos));
        }
        Ok(())
    }

    fn counter(&mut self) -> Result<u64, Failure> {
        let mut word = [0; WORD];
        self.read(COUNTER_AT, &mut word)?;
        Ok(u64::from_le_bytes(word))
    }

    fn harts(&mut self) -> Result<[Seen; HARTS], Failure> {
        self.stopped()?;
        let mut harts = [Seen {
            pc: 0,
            registers: [0; GENERAL],
        }; HARTS];
        for (thread, seen) in (1..).zip(harts.iter_mut()) {
            self.ok(&format!("Hgp01.{thread:02x}"))?;
            let reply = self.ask("g")?;
            let words = gdb::words(&reply).ok_or_else(|| said("the registers", &reply))?;
            let (Some(general), Some(pc)) = (words.get(..GENERAL), words.get(GENERAL)) else {
                return Err(said("the registers", &reply));
            };
            seen.registers.copy_from_slice(general);
            seen.pc = *pc;
        }
        Ok(harts)
    }

    fn read(&mut self, at: usize, into: &mut [u8]) -> Result<(), Failure> {
        self.stopped()?;
        let mut from = at;
        for part in into.chunks_mut(CHUNK) {
            let body = gdb::read(from, part.len());
            let reply = self.ask(&body)?;
            let bytes = gdb::unhex(&reply).ok_or_else(|| said(&body, &reply))?;
            if bytes.len() != part.len() {
                return Err(said(&body, &reply));
            }
            part.copy_from_slice(&bytes);
            from = from.saturating_add(part.len());
        }
        Ok(())
    }

    fn write(&mut self, at: usize, bytes: &[u8]) -> Result<(), Failure> {
        self.stopped()?;
        let mut from = at;
        for part in bytes.chunks(CHUNK) {
            self.ok(&gdb::write(from, part))?;
            from = from.saturating_add(part.len());
        }
        Ok(())
    }

    fn type_in(&mut self, _: ByKeys, bytes: &[u8]) -> Result<(), Failure> {
        self.stopped()?;
        self.input.write_all(bytes).map_err(host)?;
        self.input.flush().map_err(host)
    }

    fn ended_well(&mut self) -> Result<bool, Failure> {
        let begun = Instant::now();
        while begun.elapsed() < PATIENCE {
            if let Some(status) = self.child.try_wait().map_err(host)? {
                self.ended = true;
                return Ok(status.success());
            }
            thread::sleep(Duration::from_millis(50));
        }
        Ok(false)
    }

    fn end(&mut self) -> Result<(), Failure> {
        if self.ended {
            return Ok(());
        }
        self.ended = true;
        let _ = self.stop();
        let _ = self.send("k");
        let begun = Instant::now();
        while begun.elapsed() < PATIENCE {
            if self.child.try_wait().map_err(host)?.is_some() {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(50));
        }
        self.child.kill().map_err(host)?;
        self.child.wait().map_err(host)?;
        Ok(())
    }

    fn stopped_for(&self) -> Duration {
        self.since.map_or(self.stopped, |since| {
            self.stopped.saturating_add(since.elapsed())
        })
    }
}

/// Connects to the stub on `port`, waiting for the emulator to listen; a failure, with what
/// it said, if it ends first.
fn connect(child: &mut Child, port: u16) -> Result<TcpStream, Failure> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let begun = Instant::now();
    loop {
        if let Ok(stub) = TcpStream::connect_timeout(&address, Duration::from_secs(1)) {
            return Ok(stub);
        }
        if let Some(status) = child.try_wait().map_err(host)? {
            return Err(Failure::Start(format!(
                "it ended, {status}, before its stub listened; what it said is above"
            )));
        }
        if begun.elapsed() > PATIENCE {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Failure::Start("the stub did not listen".to_string()));
        }
        thread::sleep(Duration::from_millis(100));
    }
}

impl Drop for Qemu {
    /// An emulator not ended by the program is ended by its process when the value goes.
    fn drop(&mut self) {
        if !self.ended {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
