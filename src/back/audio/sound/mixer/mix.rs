// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Mixing on the thread of the stream of a device
//!
//! The thread must never wait, so it takes no lock and frees no memory.
//! The main thread sends it sounds and their gains over one ring, and it
//! hands back over another what it no longer needs, for the main thread to
//! free.  A change of gains ramps over ten milliseconds, and a sound that
//! goes fades out over as many, so that neither clicks.

mod slot;
#[cfg(test)]
mod testing;

use kira::backend::cpal::cpal::FromSample;
use rtrb::{Consumer, Producer};

use slot::Slot;
pub(super) use slot::{Command, Gone};

/// Frames that a sound renders at a time, which the scratch buffer holds
const CHUNK: usize = 512;

/// Largest sample that the mix writes: the last value below full scale that
/// integers of 24 bits hold, since the samples past it wrap
const CEILING: f32 = 1.0 - 1.0 / 8_388_608.0;

pub(in crate::back::audio) struct Mix {
    channels: usize,
    /// Frames over which gains change, as long as the default fade of kira
    ramp: usize,
    /// Sounds in the boxes that the main thread made, which stay boxed so
    /// that this thread frees none, as it would unboxing one, and the ring
    /// of what goes back carries a pointer in place of a whole sound
    #[allow(
        clippy::vec_box,
        reason = "the box is what the main thread allocated and frees"
    )]
    slots: Vec<Box<Slot>>,
    /// Stereo frames of one chunk of a sound
    scratch: Box<[f32]>,
    /// Frames of one chunk of the mix, in floating point whatever samples
    /// the device takes
    mixed: Box<[f32]>,
    commands: Consumer<Command>,
    gone: Producer<Gone>,
}

impl Mix {
    /// `capacity` sounds fit before the list of sounds grows, which would
    /// take memory on the thread of the stream.  Gains change over ten
    /// milliseconds of the `rate` of the device.
    pub(super) fn new(
        channels: usize,
        rate: u32,
        capacity: usize,
        commands: Consumer<Command>,
        gone: Producer<Gone>,
    ) -> Self {
        Self {
            channels,
            ramp: rate as usize / 100,
            slots: Vec::with_capacity(capacity),
            scratch: vec![0.0; CHUNK * 2].into_boxed_slice(),
            mixed: vec![0.0; CHUNK * channels].into_boxed_slice(),
            commands,
            gone,
        }
    }

    /// Fills `out`, frames of interleaved channels in the samples that the
    /// device takes, with every sound, which kira renders in floating point
    pub(in crate::back::audio) fn render<T: FromSample<f32>>(&mut self, out: &mut [T]) {
        self.obey();
        let Self {
            channels,
            slots,
            scratch,
            mixed,
            ..
        } = self;
        let channels = *channels;
        slots
            .iter_mut()
            .for_each(|slot| slot.renderer.on_start_processing());
        out.chunks_mut(CHUNK * channels).for_each(|chunk| {
            let mixed = &mut mixed[..chunk.len()];
            mixed.fill(0.0);
            slots.iter_mut().for_each(|slot| {
                let stereo = &mut scratch[..chunk.len() / channels * 2];
                slot.renderer.process(stereo, 2);
                slot.mix_into(mixed, channels, stereo);
            });
            chunk
                .iter_mut()
                .zip(mixed.iter())
                .for_each(|(sample, value)| {
                    // Past full scale, a device of integer samples would wrap
                    *sample = T::from_sample_(value.clamp(-1.0, CEILING));
                });
        });
        self.part();
    }

    fn obey(&mut self) {
        let ramp = self.ramp;
        while let Ok(command) = self.commands.pop() {
            match command {
                Command::Add(slot) => self.slots.push(slot),
                Command::Route(id, gains) => {
                    let old = match self.slot(id) {
                        Some(slot) if !slot.leaving => {
                            slot.ramp = ramp;
                            std::mem::replace(&mut slot.target, gains)
                        }
                        _ => gains,
                    };
                    // Full ring drops them here, as `part` says
                    let _ = self.gone.push(Gone::Gains(old));
                }
                Command::Remove(id) => {
                    if let Some(slot) = self.slot(id) {
                        slot.target.fill([0.0; 2]);
                        slot.ramp = ramp;
                        slot.leaving = true;
                    }
                }
            }
        }
    }

    fn slot(&mut self, id: u64) -> Option<&mut Slot> {
        self.slots
            .iter_mut()
            .find(|slot| slot.id == id)
            .map(|slot| &mut **slot)
    }

    /// Hands back the sounds that have faded out.  A full ring drops them
    /// here instead, which no ring of this size comes to.
    fn part(&mut self) {
        while let Some(index) = self
            .slots
            .iter()
            .position(|slot| slot.leaving && slot.ramp == 0)
        {
            let _ = self.gone.push(Gone::Slot(self.slots.swap_remove(index)));
        }
    }
}
