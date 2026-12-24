//! The server and its tool, asked by an in-memory MCP client.
#![cfg(test)]

mod folder;

use std::time::Duration;

use folder::Folder;
use orrery_ping::log::{Entry, Event, Log, read};
use orrery_ping::server::serve;
use rmcp::model::{
    CallToolRequest, CallToolRequestParams, ClientRequest, JsonObject, ProtocolVersion,
};
use rmcp::service::{
    ClientLifecycleMode, PeerRequestOptions, RoleClient, RunningService,
    serve_client_with_lifecycle,
};
use serde_json::{Value, json};
use tokio::io::duplex;
use tokio::task::JoinHandle;
use tokio::time::Instant;

struct Session {
    client: RunningService<RoleClient, ()>,
    server: JoinHandle<Result<(), String>>,
}

async fn session(folder: &Folder, mode: ClientLifecycleMode) -> Session {
    let (ours, theirs) = duplex(64 * 1024);
    let (input, output) = tokio::io::split(ours);
    let server = tokio::spawn(serve(input, output, Log::new(folder.path("log")).unwrap()));
    let client = serve_client_with_lifecycle((), theirs, mode).await.unwrap();
    Session { client, server }
}

fn arguments(value: Value) -> CallToolRequestParams {
    let object: JsonObject = value.as_object().unwrap().clone();
    CallToolRequestParams::new("ping").with_arguments(object)
}

impl Session {
    /// The text that came back, or the text of the error.
    async fn ping(&self, value: Value) -> Result<String, String> {
        let result = self.client.call_tool(arguments(value)).await.unwrap();
        assert_eq!(result.content.len(), 1);
        let text = result.content[0].as_text().unwrap().text.clone();
        if result.is_error == Some(true) {
            Err(text)
        } else {
            Ok(text)
        }
    }

    async fn end(self) {
        self.client.cancel().await.unwrap();
        self.server.await.unwrap().unwrap();
    }
}

fn events(folder: &Folder) -> Vec<Event> {
    read(&folder.path("log"))
        .unwrap()
        .into_iter()
        .map(|entry: Entry| entry.event)
        .collect()
}

#[tokio::test]
async fn given_a_client_when_it_lists_the_tools_then_ping_is_the_only_one() {
    let folder = Folder::new();
    let session = session(&folder, ClientLifecycleMode::Initialize).await;
    let tools = session.client.list_all_tools().await.unwrap();
    assert_eq!(
        tools
            .iter()
            .map(|tool| tool.name.as_ref())
            .collect::<Vec<_>>(),
        ["ping"]
    );
    assert_eq!(tools[0].input_schema["required"], json!(["text"]));
    session.end().await;
    assert!(events(&folder).contains(&Event::ToolsListed));
}

#[tokio::test]
async fn given_a_text_when_ping_is_called_then_the_same_text_comes_back() {
    let folder = Folder::new();
    let session = session(&folder, ClientLifecycleMode::Initialize).await;
    for text in ["one", "", "zwei \"Zeilen\"\n— é 🪐"] {
        assert_eq!(
            session.ping(json!({"text": text})).await,
            Ok(text.to_owned())
        );
    }
    session.end().await;
}

#[tokio::test(start_paused = true)]
async fn given_ninety_seconds_when_ping_is_called_then_the_answer_comes_after_ninety_and_not_before()
 {
    let folder = Folder::new();
    let session = session(&folder, ClientLifecycleMode::Initialize).await;
    let began = Instant::now();
    assert_eq!(
        session.ping(json!({"text": "three", "seconds": 90})).await,
        Ok("three".to_owned())
    );
    assert_eq!(began.elapsed().as_secs(), 90);
    session.end().await;
    let events = events(&folder);
    assert!(events.contains(&Event::Called {
        call: 1,
        seconds: 90,
        bytes: 0
    }));
    let answered = events.iter().find_map(|event| match event {
        Event::Answered { call: 1, after_ms } => Some(*after_ms),
        _ => None,
    });
    assert_eq!(answered.unwrap() / 1000, 90);
}

#[tokio::test]
async fn given_a_megabyte_when_ping_is_called_then_exactly_that_much_comes_back() {
    let folder = Folder::new();
    let session = session(&folder, ClientLifecycleMode::Initialize).await;
    let text = session
        .ping(json!({"text": "four", "bytes": 1_000_000}))
        .await
        .unwrap();
    assert_eq!(text.len(), 1_000_000);
    assert_eq!(text.lines().next(), Some("four"));
    assert_eq!(text.lines().last(), Some("END"));
    session.end().await;
}

#[tokio::test(start_paused = true)]
async fn given_more_than_a_limit_when_ping_is_called_then_it_is_an_error_at_once() {
    let folder = Folder::new();
    let session = session(&folder, ClientLifecycleMode::Initialize).await;
    let began = Instant::now();
    assert!(
        session
            .ping(json!({"text": "x", "bytes": 10_000_001}))
            .await
            .unwrap_err()
            .contains("10000000")
    );
    assert!(
        session
            .ping(json!({"text": "x", "seconds": 601}))
            .await
            .unwrap_err()
            .contains("600")
    );
    assert_eq!(began.elapsed(), Duration::ZERO);
    assert!(
        session
            .ping(json!({"text": "x", "seconds": 600, "bytes": 10_000_000}))
            .await
            .is_ok()
    );
    session.end().await;
}

#[tokio::test(start_paused = true)]
async fn given_a_call_that_waits_when_the_client_cancels_it_then_the_log_says_when() {
    let folder = Folder::new();
    let session = session(&folder, ClientLifecycleMode::Initialize).await;
    let request = ClientRequest::CallToolRequest(CallToolRequest::new(arguments(
        json!({"text": "x", "seconds": 90}),
    )));
    let call = session
        .client
        .send_cancellable_request(request, PeerRequestOptions::default())
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_secs(60)).await;
    call.cancel(None).await.unwrap();
    tokio::time::sleep(Duration::from_secs(1)).await;
    let events = events(&folder);
    let cancelled = events.iter().find_map(|event| match event {
        Event::Cancelled { call: 1, after_ms } => Some(*after_ms),
        _ => None,
    });
    assert_eq!(cancelled.unwrap() / 1000, 60);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, Event::Answered { .. }))
    );
    session.end().await;
}

#[tokio::test]
async fn given_a_client_of_either_kind_when_it_connects_then_the_log_holds_its_name_and_protocol() {
    let new = ProtocolVersion::V_2026_07_28;
    let discover = ClientLifecycleMode::Discover {
        preferred_versions: vec![new],
    };
    for (mode, protocol) in [
        (ClientLifecycleMode::Initialize, "2025-11-25"),
        (discover, "2026-07-28"),
    ] {
        let folder = Folder::new();
        let session = session(&folder, mode).await;
        session.ping(json!({"text": "x"})).await.unwrap();
        session.end().await;
        let events = events(&folder);
        assert_eq!(events[0], Event::Started);
        let connected = Event::Connected {
            app: "rmcp".into(),
            version: "3.17.0".into(),
            protocol: protocol.into(),
        };
        assert_eq!(events[1], connected);
        assert_eq!(events.last(), Some(&Event::StdinClosed));
        assert_eq!(
            events.iter().filter(|event| **event == connected).count(),
            1
        );
    }
}

#[tokio::test]
async fn given_two_servers_with_one_log_when_both_run_then_each_line_names_its_own() {
    let folder = Folder::new();
    let one = session(&folder, ClientLifecycleMode::Initialize).await;
    let two = session(&folder, ClientLifecycleMode::Initialize).await;
    one.end().await;
    two.end().await;
    let mut copies: Vec<_> = read(&folder.path("log"))
        .unwrap()
        .into_iter()
        .map(|entry| entry.copy)
        .collect();
    copies.sort();
    copies.dedup();
    assert_eq!(copies.len(), 2);
}
