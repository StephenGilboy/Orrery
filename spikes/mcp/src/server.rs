//! The MCP server and its one tool.

use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::task::{Context, Poll};
use std::time::Duration;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    DiscoverResult, InitializeRequestParams, InitializeResult, ListToolsResult,
    PaginatedRequestParams,
};
use rmcp::service::RequestContext;
use rmcp::{
    ErrorData, RoleServer, ServerHandler, ServiceExt, schemars, tool, tool_handler, tool_router,
};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::time::{Instant, sleep};

use crate::answer::answer;
use crate::log::{Event, Log};

const MAX_SECONDS: u64 = 600;
const MAX_BYTES: usize = 10_000_000;

/// Serves `ping` until the input ends.
pub async fn serve<R, W>(input: R, output: W, log: Log) -> Result<(), String>
where
    R: AsyncRead + Send + Unpin + 'static,
    W: AsyncWrite + Send + Unpin + 'static,
{
    log.write(Event::Started);
    let input = Noticing {
        input,
        log: log.clone(),
        ended: false,
    };
    let ping = Ping {
        log,
        calls: Arc::default(),
    };
    let service = ping
        .serve((input, output))
        .await
        .map_err(|e| e.to_string())?;
    service.waiting().await.map_err(|e| e.to_string())?;
    Ok(())
}

/// Writes down when the input ends. The SDK says so only once the calls in flight are over.
struct Noticing<R> {
    input: R,
    log: Log,
    ended: bool,
}

impl<R: AsyncRead + Unpin> AsyncRead for Noticing<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let before = buf.filled().len();
        let read = Pin::new(&mut self.input).poll_read(cx, buf);
        if matches!(read, Poll::Ready(Ok(()))) && buf.filled().len() == before && !self.ended {
            self.ended = true;
            self.log.write(Event::StdinClosed);
        }
        read
    }
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct Request {
    /// The text to send back.
    text: String,
    /// How many seconds to wait before the answer, 600 at most.
    #[serde(default)]
    seconds: u64,
    /// How many bytes the answer should have, 10000000 at most. Filled up with numbered lines.
    #[serde(default)]
    bytes: usize,
}

#[derive(Clone)]
struct Ping {
    log: Log,
    calls: Arc<AtomicU32>,
}

#[tool_router]
impl Ping {
    /// Sends a text back. A test of the connection to a local server.
    #[tool]
    async fn ping(
        &self,
        Parameters(Request {
            text,
            seconds,
            bytes,
        }): Parameters<Request>,
        context: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        let call = self.calls.fetch_add(1, Ordering::Relaxed) + 1;
        self.log.write(Event::Called {
            call,
            seconds,
            bytes,
        });
        let began = Instant::now();
        let after_ms = || began.elapsed().as_millis() as u64;
        if seconds > MAX_SECONDS || bytes > MAX_BYTES {
            self.log.write(Event::Answered {
                call,
                after_ms: after_ms(),
            });
            return Err(format!(
                "at most {MAX_SECONDS} seconds and {MAX_BYTES} bytes"
            ));
        }
        tokio::select! {
            () = context.ct.cancelled() => self.log.write(Event::Cancelled { call, after_ms: after_ms() }),
            () = sleep(Duration::from_secs(seconds)) => self.log.write(Event::Answered { call, after_ms: after_ms() }),
        }
        Ok(answer(&text, bytes))
    }
}

impl Ping {
    fn connected(&self, app: String, version: String, protocol: String) {
        self.log.write(Event::Connected {
            app,
            version,
            protocol,
        });
    }
}

#[tool_handler]
impl ServerHandler for Ping {
    /// How a client connects in every version of MCP before 2026-07-28.
    async fn initialize(
        &self,
        request: InitializeRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<InitializeResult, ErrorData> {
        context.peer.set_peer_info(request.clone());
        let result = self.negotiate_initialize(&request)?;
        let app = request.client_info;
        self.connected(app.name, app.version, result.protocol_version.to_string());
        Ok(result)
    }

    /// How it asks since then.
    async fn discover(
        &self,
        context: RequestContext<RoleServer>,
    ) -> Result<DiscoverResult, ErrorData> {
        let (name, version) = context
            .client_info()
            .map_or(("no name".into(), String::new()), |app| {
                (app.name, app.version)
            });
        let protocol = context
            .protocol_version()
            .map_or_else(|| "no version".into(), |protocol| protocol.to_string());
        self.connected(name, version, protocol);
        Ok(DiscoverResult::from_server_info(
            self.supported_protocol_versions().into_owned(),
            self.get_info(),
        ))
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        self.log.write(Event::ToolsListed);
        Ok(ListToolsResult::with_all_items(
            Self::tool_router().list_all(),
        ))
    }
}
