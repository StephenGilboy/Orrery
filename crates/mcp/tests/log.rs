//! What the log says of a call, and what it never does. A program has one log, so this is one
//! test, and a program of its own.
#![cfg(test)]

use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use mcp::app::{App, Limits};
use mcp::server::Server;
use serde_json::{Value, json};
use service::folder::DataFolder;
use service::socket::path_in;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, duplex, split};
use tokio::net::UnixListener;
use tokio::runtime::Runtime;

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Text that is in every call and every answer, with what could end a line of the log.
const SECRET: &str = "SECRET\ninfo mcp::server: a tool was called\r\u{1b}[2J\u{2028}";

/// Calls a server of its own for the app with this data folder.
async fn call(folder: &Path, calls: Vec<Value>) {
    let limits = Limits {
        call: Duration::from_secs(20),
        ..Limits::default()
    };
    let (here, there) = duplex(1 << 16);
    let (input, output) = split(there);
    tokio::spawn(Server::new(App::at(folder, limits)).serve_over(input, output));
    let (from, mut to) = split(here);
    let mut lines = BufReader::new(from).lines();
    let client = json!({"name": SECRET, "version": "1"});
    let hello = json!({"protocolVersion": "2025-11-25", "capabilities": {},
        "clientInfo": client});
    let hello = json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": hello});
    to.write_all(format!("{hello}\n").as_bytes()).await.unwrap();
    lines.next_line().await.unwrap().unwrap();
    let ready = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
    to.write_all(format!("{ready}\n").as_bytes()).await.unwrap();
    for (id, call) in calls.into_iter().enumerate() {
        let line = json!({"jsonrpc": "2.0", "id": id + 1, "method": "tools/call", "params": call});
        to.write_all(format!("{line}\n").as_bytes()).await.unwrap();
        let answer: Value =
            serde_json::from_str(&lines.next_line().await.unwrap().unwrap()).unwrap();
        assert_eq!(answer["id"], id + 1);
    }
}

#[test]
fn each_call_is_one_line_with_the_outcome_and_no_text_of_anybody() {
    let log = Log::default();
    mcp::log::to(log.clone());
    // Only the first counts, and what others write to the log is passed over.
    mcp::log::to(Vec::new());
    log::info!(target: "rmcp::service", "SECRET");
    log::info!(target: "mcpx", "SECRET");
    log::debug!(target: "mcp", "SECRET");
    log::warn!(target: "store::cache", reason = "a\nb"; "moved aside");

    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let folder = std::env::temp_dir().join(format!("orrery-l{}", now.as_nanos()));
    let socket = path_in(&DataFolder::at(&folder).unwrap());
    let refused = |reason: &str| json!({"refused": {"reason": reason, "words": SECRET}});
    let long = json!({"refused": {"reason": "not_kept", "words": "é".repeat(501)}});
    let id = json!({"base": "1".repeat(40), "head": "2".repeat(40)});
    let totals = json!({"files": 1, "added": 1, "removed": 1});
    let answer = json!({"answer": {"pull_request": {"pull_request": id, "title": SECRET,
        "number": null, "sections": [], "code": totals, "tests": totals, "paper_trail": totals,
        "problems": []}}});
    let answers = [
        answer.clone(),
        answer,
        refused("nothing_open"),
        refused("failed"),
        long,
        json!({"refused": {"reason": "another_name", "words": SECRET, "entry": {"step": 7}}}),
        json!(SECRET),
    ];

    // A folder that can't be used, since it is a file. Its path ends a line too.
    let file = folder.join("a\nfile");
    std::fs::write(&file, "").unwrap();

    Runtime::new().unwrap().block_on(async {
        let mut listener = Some(UnixListener::bind(&socket).unwrap());
        tokio::spawn(async move {
            let last = answers.len() - 1;
            for (at, answer) in answers.into_iter().enumerate() {
                let (mut stream, _) = listener.as_ref().unwrap().accept().await.unwrap();
                if at == last {
                    // Before the answer, so that the next call finds nobody.
                    listener = None;
                }
                let mut sent = [0; 1024];
                let _ = stream.read(&mut sent).await.unwrap();
                stream
                    .write_all(format!("{answer}\n").as_bytes())
                    .await
                    .unwrap();
            }
        });
        let name = "pull_request";
        let id = json!({"base": "1".repeat(40), "head": "2".repeat(40)});
        let mut calls = vec![json!({"name": name}); 7];
        calls[1] = json!({"name": name, "arguments": {"part": 2}});
        let line = json!({"number": 7, "name": SECRET, "line": SECRET, "ends": SECRET,
            "holds": SECRET, "calls": {"path": SECRET, "name": SECRET}});
        let explain = json!({"pull_request": id, "path": SECRET, "name": SECRET, "steps": [line],
            "inputs": [{"number": 1, "name": SECRET, "holds": SECRET}],
            "route": [{"path": SECRET, "name": SECRET}]});
        calls[5] = json!({"name": "explain_function", "arguments": explain});
        calls.push(json!({"name": name}));
        calls.push(json!({"name": name, "arguments": {SECRET: SECRET}}));
        calls.push(json!({"name": SECRET, "arguments": {}}));
        let told = json!({"pull_request": id, "step": 1, "text": SECRET,
            "annotations": [{"side": "head", "path": SECRET, "first": 1, "last": 1,
                "part": SECRET, "words": SECRET}]});
        calls.push(json!({"name": "set_narration", "arguments": told}));
        let path = json!({"side": "head", "path": SECRET, "name": SECRET});
        calls.push(json!({"name": "function_source", "arguments": path}));
        let path = json!({"side": "head", "path": format!("../{SECRET}"), "name": "a"});
        calls.push(json!({"name": "function_source", "arguments": path}));
        calls
            .push(json!({"name": "function_steps", "arguments": {"path": SECRET, "name": SECRET}}));
        calls.push(json!({"name": "function_steps", "arguments": {"path": SECRET}}));
        calls.push(json!({"name": "function_steps", "arguments": {"part": 2}}));
        call(&folder, calls).await;
        call(&file, vec![json!({"name": name})]).await;
    });
    std::fs::remove_dir_all(&folder).unwrap();

    let written = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    let mut lines = written.split_terminator('\n');
    assert_eq!(
        lines.next(),
        Some("warn store::cache: moved aside reason=a\\u{a}b")
    );
    let shown = r#""SECRET\ninfo mcp::server: a tool was called\r\u001b[2J\u{2028}""#;
    let cut = format!("\"{}\"", "é".repeat(500));
    let unusable = format!(
        "\"the folder {}/a\\nfile can't be used: File exists (os error 17)\"",
        folder.display()
    );
    for (tool, outcome, why) in [
        ("pull_request", "answered", "-"),
        ("pull_request", "no such part", "-"),
        ("pull_request", "refused NothingOpen", "-"),
        ("pull_request", "refused Failed", shown),
        ("pull_request", "refused NotKept", &cut),
        ("explain_function", "refused AnotherName", "-"),
        ("pull_request", "no answer InWhatCame", "-"),
        ("pull_request", "not running", "-"),
        ("pull_request", "wrong arguments", "-"),
        ("unknown", "no such tool", "-"),
        ("set_narration", "not running", "-"),
        ("function_source", "not running", "-"),
        ("function_source", "no such function", "-"),
        ("function_steps", "not running", "-"),
        ("function_steps", "half a function", "-"),
        ("function_steps", "a part of the open map", "-"),
        ("pull_request", "unreachable", &unusable),
    ] {
        let line = lines.next().unwrap();
        let start = format!(
            "info mcp::server: a tool was called tool={tool} outcome=\"{outcome}\" why={why} ms="
        );
        let ms = line.strip_prefix(&start);
        let ms = ms.unwrap_or_else(|| unreachable!("{line} is not {start}"));
        assert!(ms.parse::<u32>().unwrap() < 20_000, "{line}");
    }
    assert_eq!(lines.next(), None);
}
