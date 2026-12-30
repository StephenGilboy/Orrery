use std::io;

use egui::Ui;
use service::api::Service;
use service::folder::DataFolder;
use service::socket::{Serving, Socket};

use super::{Choose, Listener, Wire};
use crate::shell::Shell;

/// The app while it runs: the window's [`Shell`], joined to the service and to the socket.
pub struct Running {
    shell: Shell,
    wire: Wire,
    serving: Option<Serving>,
}

impl Running {
    /// Starts it. What was open last opens again. If the socket in this data folder can't be
    /// used, the window says so. For the rest see [`Wire::new`].
    pub fn start(
        data: &DataFolder,
        service: impl FnOnce(Listener) -> Service,
        choose: Choose,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> io::Result<Self> {
        let wire = Wire::new(service, choose, wake)?;
        let mut shell = Shell::new();
        let served = Socket::bind(data).and_then(|socket| socket.serve(wire.service.clone()));
        let serving = match served {
            Ok(serving) => Some(serving),
            Err(error) => {
                log::warn!(error:%; "Claude can't connect");
                shell.claude_cannot_connect(&error);
                None
            }
        };
        wire.reopen();
        Ok(Self {
            shell,
            wire,
            serving,
        })
    }

    /// Takes what has come since the last time. This has to be called when the window is woken,
    /// and before each [`Self::show`].
    pub fn deliver(&mut self) {
        self.wire.deliver(&mut self.shell);
    }

    /// Draws the window in all the room there is, and takes its keys and clicks.
    pub fn show(&mut self, ui: &mut Ui) {
        self.shell.show(ui, &mut self.wire);
    }

    /// The window as it is now.
    pub fn shell(&self) -> &Shell {
        &self.shell
    }

    /// Claude can't connect any more, and the socket's file is gone.
    pub fn end(&mut self) {
        self.serving = None;
    }
}
