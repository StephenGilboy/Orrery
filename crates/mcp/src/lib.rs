//! The local server that the Claude app starts (D-07, D-20, D-99).
//!
//! Claude calls a tool, [`server`] asks the running app for it through [`app`], and [`content`]
//! writes the answer. It relays what `service` answers and holds no rule. It keeps nothing between
//! two calls, because the Claude app runs two copies of it (D-72).
//!
//! Apart from that, [`settings`] says whether the Claude app will start it (D-100).

pub mod app;
pub mod content;
mod explaining;
mod fits;
pub mod server;
pub mod settings;
pub mod tools;

pub use service::log;
