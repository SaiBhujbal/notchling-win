//! The Win32 side: reads requests on stdin, answers on stdout, and runs the keyboard hook and taskbar
//! watcher on their own threads. Stdout has one writer thread fed by a channel, so lines from the hook,
//! the taskbar watcher and replies never interleave, and a slow reader never stalls the keyboard hook.

mod app;
mod clip;
mod hook;
mod input;
mod taskbar;

use serde_json::{json, Map, Value};
use std::io::{BufRead, Write};
use std::sync::mpsc::{self, Sender};
use std::sync::OnceLock;
use std::thread::{self, JoinHandle};
use std::time::Duration;
use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};

enum Out {
    Line(Value),
    /// Everything queued before this is written; then the sender is told.
    Flushed(Sender<()>),
}

static OUT: OnceLock<Sender<Out>> = OnceLock::new();

/// Queues one line for stdout. Never blocks.
pub(crate) fn send(v: Value) {
    if let Some(tx) = OUT.get() {
        let _ = tx.send(Out::Line(v));
    }
}

/// Waits (up to a second) until every line queued so far is on stdout.
fn flush() {
    let (done, wait) = mpsc::channel();
    if let Some(tx) = OUT.get() {
        if tx.send(Out::Flushed(done)).is_ok() {
            let _ = wait.recv_timeout(Duration::from_secs(1));
        }
    }
}

fn reply(id: &Value, result: Result<Value, String>) {
    let mut msg = match result {
        Ok(Value::Object(m)) => m,
        Ok(_) => Map::new(),
        Err(e) => {
            send(json!({ "id": id, "error": e }));
            return;
        }
    };
    msg.insert("id".into(), id.clone());
    msg.insert("ok".into(), Value::Bool(true));
    send(Value::Object(msg));
}

/// Runs until stdin closes (the server went away). Returns the process exit code.
pub fn run() -> i32 {
    // SAFETY: called once, before any window or DPI-dependent call. Physical pixels everywhere after this,
    // which is what SHAppBarMessage, UI Automation and SetWindowPos then report and take.
    if let Err(e) = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) } {
        eprintln!("bob-hands: per-monitor DPI awareness refused ({e}); coordinates may be scaled");
    }
    let (tx, rx) = mpsc::channel::<Out>();
    let _ = OUT.set(tx);
    thread::spawn(move || {
        let mut out = std::io::stdout().lock();
        for msg in rx {
            match msg {
                Out::Line(v) => {
                    if writeln!(out, "{v}").and_then(|()| out.flush()).is_err() {
                        std::process::exit(0); // nobody is listening any more
                    }
                }
                Out::Flushed(done) => {
                    let _ = done.send(());
                }
            }
        }
    });

    let hooked = hook::start();
    if let Err(e) = &hooked {
        eprintln!("bob-hands: {e}");
    }
    let hooked = hooked.is_ok();
    taskbar::start();

    let mut working: Vec<JoinHandle<()>> = Vec::new();
    for line in std::io::stdin().lock().lines() {
        working.retain(|w| !w.is_finished());
        let Ok(line) = line else { break };
        let Ok(req) = serde_json::from_str::<Value>(&line) else { continue };
        let id = req.get("id").cloned().unwrap_or(Value::Null);
        let op = req.get("op").and_then(Value::as_str).unwrap_or("").to_owned();
        match op.as_str() {
            // Slow ops get their own thread so a paste never holds up the next request.
            "paste" => working.push(thread::spawn(move || {
                let text = req.get("text").and_then(Value::as_str).unwrap_or("");
                reply(&id, clip::paste(text).map(|()| json!({})));
            })),
            "taskbar" if req.get("dump").and_then(Value::as_bool) == Some(true) => {
                working.push(thread::spawn(move || reply(&id, taskbar::dump())));
            }
            _ => reply(&id, handle(&op, &req, hooked)),
        }
    }
    // Stdin closed: finish what was asked (a paste gives your clipboard back) and say so before going.
    for w in working {
        let _ = w.join();
    }
    flush();
    0
}

fn handle(op: &str, req: &Value, hooked: bool) -> Result<Value, String> {
    let text = req.get("text").and_then(Value::as_str).unwrap_or("");
    match op {
        "info" => Ok(app::info(hooked)),
        // Windows asks for no Accessibility or Screen Recording permission; the microphone is Electron's.
        "permissions" => Ok(json!({ "accessibility": true, "screen": true })),
        "target" => Ok(app::target()),
        "key" => {
            let combo = crate::combo::parse(text)?;
            let times = req.get("repeat").and_then(Value::as_u64).unwrap_or(1).clamp(1, 100) as u32;
            input::press(&combo, times)?;
            Ok(json!({}))
        }
        "taskbar" => Ok(taskbar::latest()),
        "pin" => {
            let hwnd = match req.get("hwnd") {
                Some(Value::String(s)) => s.parse::<i64>().map_err(|_| format!("bad hwnd {s}"))?,
                Some(Value::Number(n)) => n.as_i64().ok_or("bad hwnd")?,
                _ => return Err("pin needs {hwnd}".into()),
            };
            taskbar::pin(hwnd as isize)?;
            Ok(json!({}))
        }
        "raise" => {
            taskbar::raise();
            Ok(json!({}))
        }
        _ => Err(format!("{op} is not on Windows yet")),
    }
}
