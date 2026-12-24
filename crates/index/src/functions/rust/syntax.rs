//! The syntax tree of a File, unless its errors make it costly (D-77).

use std::ops::ControlFlow;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tree_sitter::{LogType, ParseOptions, ParseState, Parser, Tree};

/// A File whose errors cost more is given up. Some broken texts would take all the memory there
/// is, and those that stay below this take about 1 GB at most.
const HIGHEST_COST: usize = 50_000_000;

/// None if the File was given up. One in which the parser finds no error never is: at 2 MB, the
/// most that is parsed, it costs 4 million at most. But the parser doesn't know all of Rust.
pub(super) fn parse(bytes: &[u8]) -> Option<Tree> {
    let cost = Arc::new(AtomicUsize::new(0));
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .ok()?;
    parser.set_logger(Some(Box::new(add_up(Arc::clone(&cost)))));
    let mut watch = |_: &ParseState| {
        if cost.load(Ordering::Relaxed) > HIGHEST_COST {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let options = ParseOptions::new().progress_callback(&mut watch);
    let mut rest = |at: usize, _| bytes.get(at..).unwrap_or_default();
    parser.parse_with_options(&mut rest, None, Some(options))
}

/// Reads the parser's log, the only place where it says that it met an error. To get past one
/// it may copy all that it has read, so an error costs as many as the tokens before it. Each
/// character that it looks at costs one.
fn add_up(cost: Arc<AtomicUsize>) -> impl FnMut(LogType, &str) {
    let mut tokens = 0;
    move |kind, message| {
        let price = match kind {
            LogType::Lex => 1,
            LogType::Parse if message.starts_with("resume version") => tokens,
            LogType::Parse => {
                tokens += usize::from(message.starts_with("shift"));
                return;
            }
        };
        cost.fetch_add(price, Ordering::Relaxed);
    }
}
