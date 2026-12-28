//! The running app and the Claude app, as far as a test needs them.

use std::fs;
use std::future::Future;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use git::fixtures::{Fixture, FixtureFile};
use mcp::app::{App, Limits};
use mcp::server::Server;
use rmcp::model::{
    CallToolRequestParams, CallToolResult, ClientCapabilities, ClientConfig, ErrorData,
    Implementation, JsonObject,
};
use rmcp::service::{RunningService, ServiceError};
use rmcp::{RoleClient, ServiceExt};
use serde_json::{Value, json};
use service::api::queries::Side;
use service::api::{AnnotationDraft, Command, PullRequestId, Service, StepNumber};
use service::fixtures::PullRequestFixture;
use service::folder::DataFolder;
use service::socket::{Serving, Socket, path_in};
use tokio::io::{AsyncReadExt, AsyncWriteExt, duplex};
use tokio::net::UnixListener;
use tokio::runtime::Runtime;

/// Long enough for whatever has to work, and too short to wait for what doesn't end.
pub const PATIENCE: Limits = Limits {
    call: Duration::from_secs(20),
    busy: Duration::from_secs(10),
    answer: 256_000_000,
};

/// The File of code that the fixture changes.
pub const LOANS: &str = "crates/lending/src/loans.rs";

/// How the copy of the Claude app that calls names itself.
pub const CLAUDE: &str = "local-agent-mode-orrery";

pub fn run<T>(test: impl Future<Output = T>) -> T {
    Runtime::new().unwrap().block_on(test)
}

/// A folder of the test's own, removed with it. Its path has no link in it.
pub struct Folder(pub PathBuf);

impl Folder {
    pub fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let name = format!("orrery-m{}", NEXT.fetch_add(1, Ordering::Relaxed));
            let path = std::env::temp_dir().join(name);
            match fs::create_dir(&path) {
                // An earlier run that was stopped may have left this one.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                made => {
                    made.unwrap();
                    return Self(path.canonicalize().unwrap());
                }
            }
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The app with a Repository, and what it needs to run.
pub struct World {
    pub repository: Fixture,
    pub id: PullRequestId,
    pub folder: Folder,
    pub service: Service,
    /// While it is there, the app is running.
    pub serving: Option<Serving>,
}

impl World {
    /// The app with the Pull request of the fixture, running, with nothing open.
    pub fn closed() -> Self {
        let fixture = PullRequestFixture::new().unwrap();
        let (base, head) = (fixture.base, fixture.head);
        Self::of(fixture.repository, PullRequestId { base, head })
    }

    /// The same with the Pull request opened.
    pub fn new() -> Self {
        Self::closed().opened()
    }

    /// One whose head has this message, and that turns the one list of Files into the other.
    pub fn change(message: &str, base: &[FixtureFile], head: &[FixtureFile]) -> Self {
        let mut repository = Fixture::new().unwrap();
        let base = repository.commit(&[], "base", base).unwrap();
        let head = repository.commit(&[&base], message, head).unwrap();
        Self::of(repository, PullRequestId { base, head }).opened()
    }

    fn of(repository: Fixture, id: PullRequestId) -> Self {
        let folder = Folder::new();
        let service = Service::new(DataFolder::at(&folder.0).unwrap(), || ());
        let mut world = Self {
            repository,
            id,
            folder,
            service,
            serving: None,
        };
        world.start();
        world
    }

    pub fn opened(self) -> Self {
        let checkout = self.repository.folder();
        self.service.open_repository(checkout).unwrap();
        self.service.open_pull_request(&self.id.head).unwrap();
        self
    }

    /// Does what you or another Narrator could do meanwhile.
    pub fn walk(&self, command: Command) {
        self.service.walk(&self.id, command).unwrap();
    }

    /// Starts to listen, as the app does when it starts.
    pub fn start(&mut self) {
        let data = DataFolder::at(&self.folder.0).unwrap();
        let socket = Socket::bind(&data).unwrap();
        self.serving = Some(socket.serve(self.service.clone()).unwrap());
    }

    pub async fn claude(&self) -> Claude {
        Claude::of(App::at(&self.folder.0, PATIENCE), CLAUDE).await
    }
}

pub fn step(number: u32) -> StepNumber {
    StepNumber::new(number).unwrap()
}

/// An Annotation about this line of [`LOANS`].
pub fn note(line: u32) -> AnnotationDraft {
    AnnotationDraft {
        side: Side::Head,
        path: LOANS.to_owned(),
        first: line,
        last: line,
        part: None,
        words: "Why.".to_owned(),
    }
}

/// What somebody says about a Step.
pub fn explained(number: u32, text: &str, annotations: Vec<AnnotationDraft>) -> Command {
    Command::SetNarration {
        step: step(number),
        text: text.to_owned(),
        annotations,
        by: "Somebody".to_owned(),
    }
}

/// The id as a tool gives it and takes it.
pub fn id(id: &PullRequestId) -> Value {
    json!({"base": id.base.as_str(), "head": id.head.as_str()})
}

/// A client of the server, over a pipe in memory.
pub struct Claude(pub RunningService<RoleClient, ClientConfig>);

impl Claude {
    /// One that gives itself this name.
    pub async fn of(app: App, name: &str) -> Self {
        let (here, there) = duplex(1 << 16);
        let (input, output) = tokio::io::split(there);
        tokio::spawn(Server::new(app).serve_over(input, output));
        let config = ClientConfig::new(
            ClientCapabilities::default(),
            Implementation::new(name, "1.0.0"),
        );
        Self(config.serve(here).await.unwrap())
    }

    pub async fn call(&self, tool: &str, arguments: &Value) -> Result<CallToolResult, ErrorData> {
        let arguments: JsonObject = serde_json::from_value(arguments.clone()).unwrap();
        let request = CallToolRequestParams::new(tool.to_owned()).with_arguments(arguments);
        match self.0.call_tool(request).await {
            Err(ServiceError::McpError(error)) => Err(error),
            result => Ok(result.unwrap()),
        }
    }

    /// The one text of the answer, and whether it is an error.
    async fn text(&self, tool: &str, arguments: &Value) -> (String, bool) {
        let result = self.call(tool, arguments).await.unwrap();
        assert_eq!(result.content.len(), 1);
        assert_eq!(result.structured_content, None);
        let text = result.content[0].as_text().unwrap().text.clone();
        (text, result.is_error.unwrap())
    }

    /// What a tool answers.
    pub async fn ask(&self, tool: &str, arguments: &Value) -> Value {
        let (text, failed) = self.text(tool, arguments).await;
        assert!(!failed, "{text}");
        serde_json::from_str(&text).unwrap()
    }

    /// All parts of what a tool gives, and their contents put together.
    pub async fn whole(&self, tool: &str, arguments: &Value) -> (Vec<Value>, String) {
        let mut parts = vec![self.ask(tool, arguments).await];
        while parts.last().unwrap().get("next").is_some() {
            assert!(parts.len() < 100, "{tool} has no end");
            let mut arguments = arguments.clone();
            arguments["part"] = json!(parts.len() + 1);
            parts.push(self.ask(tool, &arguments).await);
        }
        let contents = parts.iter().map(|part| part["repository_content"].as_str());
        let whole = contents.map(Option::unwrap).collect();
        (parts, whole)
    }

    /// What it says if it doesn't.
    pub async fn told(&self, tool: &str, arguments: &Value) -> String {
        let (text, failed) = self.text(tool, arguments).await;
        assert!(failed, "{text}");
        text
    }
}

/// Something else at the app's socket: it reads what a message brings and answers this to each,
/// and then closes, or keeps the connection open for good.
pub struct Impostor {
    pub folder: Folder,
}

impl Impostor {
    pub fn new(answers: Vec<Vec<u8>>, closes: bool) -> Self {
        let folder = Folder::new();
        let path = path_in(&DataFolder::at(&folder.0).unwrap());
        let listener = UnixListener::bind(path).unwrap();
        tokio::spawn(async move {
            let mut kept = Vec::new();
            // The last one goes on for good.
            let last = answers.last().cloned().into_iter().cycle();
            for answer in answers.into_iter().chain(last) {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut sent = [0; 1024];
                let _ = stream.read(&mut sent).await;
                let _ = stream.write_all(&answer).await;
                if !closes {
                    kept.push(stream);
                }
            }
        });
        Self { folder }
    }

    pub async fn claude(&self, limits: Limits) -> Claude {
        Claude::of(App::at(&self.folder.0, limits), CLAUDE).await
    }
}
