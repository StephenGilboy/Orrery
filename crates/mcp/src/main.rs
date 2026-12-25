//! What the Claude app starts. It serves until its standard input is closed.

use std::io::{Error, stderr};

use mcp::app::App;
use mcp::server::Server;
use tokio::runtime::Runtime;

fn main() -> Result<(), Error> {
    // Standard output is the Claude app's.
    mcp::log::to(stderr());
    let runtime = Runtime::new()?;
    let served = runtime.block_on(Server::new(App::usual()).serve_stdio());
    // A read of standard input can't be called off, and the runtime would wait for it.
    runtime.shutdown_background();
    served
}
