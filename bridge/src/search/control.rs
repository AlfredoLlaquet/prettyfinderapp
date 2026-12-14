// SPDX-License-Identifier: GPL-3.0-only
//! The coordinator acknowledges a pause before it stops forwarding results.
//! Each reader can then wait without losing its file or its current position.
use crate::{protocol::Emitter, Failure};
use serde_json::json;
use std::{
    io::{self, BufRead, Read, Write},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, TryRecvError},
        Condvar, Mutex,
    },
    thread,
};

#[derive(Default)]
pub(crate) struct FileCancellation {
    canceled: AtomicBool,
    paused: AtomicBool,
    lock: Mutex<()>,
    resumed: Condvar,
}

impl FileCancellation {
    pub(crate) fn stopped(&self) -> bool {
        self.canceled.load(Ordering::Acquire)
    }

    pub(crate) fn paused(&self) -> bool {
        self.paused.load(Ordering::Acquire)
    }

    /// The hot path needs no lock. Recheck under the lock before going to
    /// sleep so a resume between the first check and the wait cannot be lost.
    pub(super) fn wait_or_stop(&self) -> bool {
        if self.paused() {
            let guard = self.lock.lock().unwrap();
            drop(self.resumed.wait_while(guard, |_| self.paused()).unwrap());
        }
        self.stopped()
    }

    fn set_paused(&self, paused: bool) {
        let _guard = self.lock.lock().unwrap();
        self.paused.store(paused, Ordering::Release);
        if !paused {
            self.resumed.notify_all();
        }
    }

    pub(super) fn stop(&self) {
        self.canceled.store(true, Ordering::Release);
        self.set_paused(false);
    }
}

enum Command {
    Pause,
    Resume,
    Cancel,
    Invalid,
}

pub(crate) struct Controls(Receiver<Command>);

impl Controls {
    /// Only interactive searches keep the pipe open. The dedicated reader
    /// may still be waiting for input when the one-request worker exits.
    pub(crate) fn listen(mut input: impl BufRead + Send + 'static) -> io::Result<Self> {
        let (sender, commands) = mpsc::sync_channel(8);
        thread::Builder::new()
            .name("search-controls".into())
            .spawn(move || {
                let mut line = Vec::new();
                loop {
                    line.clear();
                    let command = match input.by_ref().take(16).read_until(b'\n', &mut line) {
                        Err(_) | Ok(0) => break,
                        Ok(_) => match line.as_slice() {
                            b"pause\n" | b"pause\r\n" => Command::Pause,
                            b"resume\n" | b"resume\r\n" => Command::Resume,
                            b"cancel\n" | b"cancel\r\n" => Command::Cancel,
                            _ => Command::Invalid,
                        },
                    };
                    let last = matches!(command, Command::Cancel | Command::Invalid);
                    if sender.send(command).is_err() || last {
                        break;
                    }
                }
            })?;
        Ok(Self(commands))
    }

    /// While paused the coordinator waits only for commands. Reading those
    /// from a separate queue keeps Cancel reachable even if every result
    /// buffer is full. Closing the pipe cancels an abandoned search.
    pub(super) fn canceled<W: Write>(
        &self,
        state: &FileCancellation,
        sink: &mut Emitter<W>,
    ) -> io::Result<bool> {
        loop {
            let next = if state.paused() {
                self.0.recv().unwrap_or(Command::Cancel)
            } else {
                match self.0.try_recv() {
                    Ok(command) => command,
                    Err(TryRecvError::Empty) => return Ok(false),
                    Err(TryRecvError::Disconnected) => Command::Cancel,
                }
            };
            match next {
                Command::Pause if !state.paused() => {
                    state.set_paused(true);
                    sink.send(&json!({"type":"paused"}))?;
                }
                Command::Resume if state.paused() => {
                    state.set_paused(false);
                    sink.send(&json!({"type":"resumed"}))?;
                }
                Command::Invalid => {
                    sink.error(
                        Failure::new("request", "Expected pause, resume or cancel."),
                        None,
                    )?;
                    return Ok(true);
                }
                Command::Cancel => return Ok(true),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn library_waits_for_resume_and_cancellation_also_wakes_a_paused_reader() {
        for cancel in [false, true] {
            let state = FileCancellation::default();
            state.set_paused(true);
            thread::scope(|scope| {
                let (started, waiting) = mpsc::channel();
                let state = &state;
                let reader = scope.spawn(move || {
                    acwrd2tx::extract_with(b"unknown", acwrd2tx::Limits::default(), &|| {
                        started.send(()).unwrap();
                        state.wait_or_stop()
                    })
                });
                waiting.recv_timeout(Duration::from_secs(2)).unwrap();
                assert!(!reader.is_finished());
                if cancel {
                    state.stop();
                } else {
                    state.set_paused(false);
                }
                let expected = if cancel {
                    acwrd2tx::Error::Cancelled
                } else {
                    acwrd2tx::Error::Unknown
                };
                assert_eq!(reader.join().unwrap(), Err(expected));
            });
        }
    }
}
