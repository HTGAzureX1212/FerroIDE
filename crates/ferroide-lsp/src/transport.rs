//! Process and thread plumbing for a language server.
//!
//! The server is a child process. Two dedicated threads move bytes:
//!
//! - the reader thread parses framed messages from stdout and pushes them
//!   into an async channel;
//! - the writer thread drains another channel into stdin.
//!
//! stderr is drained so a chatty server cannot fill its pipe and block.

use std::{
    io::{BufReader, BufWriter, Write},
    path::Path,
    process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Stdio},
    thread,
};

use async_channel::{Receiver, Sender};

use crate::message::{self, Message};

/// A running language server process.
pub struct Transport {
    child: Child,
    /// Framed messages from the server.
    pub incoming: Receiver<Message>,
    /// Frames to write to the server.
    outgoing: Sender<Vec<u8>>,
}

impl Transport {
    /// Spawn `command` in `root` and start pumping its stdio.
    pub fn spawn(
        command: &str,
        args: &[String],
        root: &Path,
        label: &'static str,
    ) -> std::io::Result<Self> {
        let mut child = Command::new(command)
            .args(args)
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        let stdin = child.stdin.take().expect("stdin is piped");
        let stdout = child.stdout.take().expect("stdout is piped");
        let stderr = child.stderr.take().expect("stderr is piped");

        let (incoming_tx, incoming) = async_channel::unbounded();
        let (outgoing, outgoing_rx) = async_channel::unbounded();

        spawn_reader(stdout, incoming_tx);
        spawn_writer(stdin, outgoing_rx);
        spawn_stderr_drain(stderr, label);

        Ok(Self {
            child,
            incoming,
            outgoing,
        })
    }

    /// Queue a message for the server.
    pub fn send(&self, message: &Message) -> std::io::Result<()> {
        let bytes = message::encode(message)?;
        self.outgoing
            .send_blocking(bytes)
            .map_err(|_| std::io::Error::other("language server writer stopped"))
    }

    /// Whether the process is still running.
    pub fn is_running(&mut self) -> bool {
        self.child.try_wait().ok().flatten().is_none()
    }

    /// Stop the server: close stdin, then kill if it lingers.
    pub fn shutdown(&mut self) {
        let _ = self.outgoing.close();
        if self.is_running() {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

impl Drop for Transport {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn spawn_reader(stdout: ChildStdout, incoming: Sender<Message>) {
    thread::Builder::new()
        .name("lsp-reader".into())
        .spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                match message::decode(&mut reader) {
                    Ok(Some(msg)) => {
                        if incoming.send_blocking(msg).is_err() {
                            break;
                        }
                    }
                    Ok(None) => break,
                    Err(error) => {
                        eprintln!("lsp: read error: {error}");
                        break;
                    }
                }
            }
            incoming.close();
        })
        .expect("spawn lsp reader thread");
}

fn spawn_writer(stdin: ChildStdin, outgoing: Receiver<Vec<u8>>) {
    thread::Builder::new()
        .name("lsp-writer".into())
        .spawn(move || {
            let mut writer = BufWriter::new(stdin);
            while let Ok(bytes) = outgoing.recv_blocking() {
                if writer
                    .write_all(&bytes)
                    .and_then(|()| writer.flush())
                    .is_err()
                {
                    break;
                }
            }
        })
        .expect("spawn lsp writer thread");
}

fn spawn_stderr_drain(stderr: ChildStderr, label: &'static str) {
    thread::Builder::new()
        .name("lsp-stderr".into())
        .spawn(move || {
            use std::io::{BufRead, BufReader};

            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                if cfg!(debug_assertions) {
                    eprintln!("[{label}] {line}");
                }
            }
        })
        .expect("spawn lsp stderr thread");
}
