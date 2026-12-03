// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Commands that a mixer sends to its stream, and what it frees

use std::iter;

use kira::backend::Renderer;
use rtrb::PushError;

use super::{Command, Gone, Mixer};
use crate::back::audio::patch::Gains;

impl Mixer {
    /// Mixes the sound that `renderer` makes at `gains`, and returns the
    /// identity of the sound in the mixer
    pub(in crate::back::audio::sound) fn add(
        &mut self,
        renderer: Renderer,
        gains: Gains,
    ) -> Result<u64, String> {
        let id = self.next;
        self.send(Command::add(id, renderer, gains))?;
        self.next += 1;
        Ok(id)
    }

    /// Ramps the sound of `id` to `gains`, which waits for a later sync if
    /// the ring of commands is full
    pub(in crate::back::audio::sound) fn route(&mut self, id: u64, gains: Gains) {
        self.queue(Command::Route(id, gains));
    }

    /// Fades out the sound of `id`, which then goes, once the ring of
    /// commands has room if it is full
    pub(in crate::back::audio::sound) fn remove(&mut self, id: u64) {
        self.queue(Command::Remove(id));
    }

    /// Frees what the stream no longer needs, and sends what the ring of
    /// commands could not take before
    pub(in crate::back::audio) fn collect(&mut self) {
        iter::from_fn(|| self.gone.pop().ok()).for_each(Gone::free);
        self.flush();
    }

    /// Returns whether a command waits for room in the ring
    pub(in crate::back::audio) fn waiting(&self) -> bool {
        !self.waiting.is_empty()
    }

    fn send(&mut self, command: Command) -> Result<(), String> {
        self.commands
            .push(command)
            .map_err(|_| "the mixer of the device has more to do than it can take".to_owned())
    }

    /// Sends `command` after those that wait, which it supersedes where they
    /// are for the same sound.  The thread of the interface never waits for
    /// the stream to make room.
    fn queue(&mut self, command: Command) {
        let id = command.id();
        self.waiting.retain(|waiting| waiting.id() != id);
        self.waiting.push_back(command);
        self.flush();
    }

    /// Sends the commands that wait, oldest first, until the ring is full
    fn flush(&mut self) {
        while let Some(command) = self.waiting.pop_front() {
            if let Err(PushError::Full(command)) = self.commands.push(command) {
                self.waiting.push_front(command);
                break;
            }
        }
    }
}
