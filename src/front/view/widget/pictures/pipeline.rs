// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pictures as the GPU draws them, each cue from a texture of its own that
//! every new picture of the cue fills again
//!
//! The textures follow the pictures of the latest frame: a cue that no
//! longer shows lets go of its texture, and a cue whose pictures change
//! size gets a new one, which [`screen`] keeps.  A picture wider or taller
//! than the largest texture of the GPU does not show.

mod build;
mod screen;

use std::collections::HashMap;

use iced::{
    Rectangle, Size, wgpu,
    widget::shader::{self, Viewport},
};

use super::{Layer, fitted, rgba};
use crate::back::CueId;
use screen::Screen;

/// Bytes of the placement of a picture: the share of the width and of the
/// height of its region that it spans, its opacity, and padding
const PLACEMENT: u64 = 16;

#[derive(Debug)]
pub struct Pictures(pub Vec<Layer>);

impl shader::Primitive for Pictures {
    type Pipeline = Pipeline;

    fn prepare(
        &self,
        pipeline: &mut Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bounds: &Rectangle,
        _viewport: &Viewport,
    ) {
        pipeline.prepare(device, queue, *bounds, &self.0);
    }

    fn draw(&self, pipeline: &Pipeline, pass: &mut wgpu::RenderPass<'_>) -> bool {
        pass.set_pipeline(&pipeline.render);
        self.0
            .iter()
            .filter_map(|layer| pipeline.screens.get(&layer.cue))
            .for_each(|screen| {
                pass.set_bind_group(0, &screen.bindings, &[]);
                pass.draw(0..4, 0..1);
            });
        true
    }
}

pub struct Pipeline {
    render: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// Format of the textures, which decodes the colors of pictures as the
    /// target encodes them
    format: wgpu::TextureFormat,
    /// Largest width and height of a texture
    largest: u32,
    screens: HashMap<CueId, Screen>,
}

impl Pipeline {
    fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bounds: Rectangle,
        layers: &[Layer],
    ) {
        let mut screens = std::mem::take(&mut self.screens);
        self.screens = layers
            .iter()
            .filter_map(|layer| {
                let (size, pixels) = rgba(&layer.picture)
                    .filter(|(size, _)| size.width.max(size.height) <= self.largest)?;
                let extent = wgpu::Extent3d {
                    width: size.width,
                    height: size.height,
                    depth_or_array_layers: 1,
                };
                let screen = screens
                    .remove(&layer.cue)
                    .filter(|screen| screen.texture.size() == extent)
                    .unwrap_or_else(|| Screen::new(self, device, extent))
                    .filled(queue, &layer.picture, pixels);
                let fitted = fitted(bounds, size);
                let span = Size::new(fitted.width / bounds.width, fitted.height / bounds.height);
                screen.place(queue, span, layer.opacity);
                Some((layer.cue, screen))
            })
            .collect();
    }
}
