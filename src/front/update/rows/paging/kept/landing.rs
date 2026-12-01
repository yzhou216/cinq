// SPDX-FileCopyrightText: 2026 Yiyu Zhou <yiyu@yiyuzhou.io>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Landing on the kept measure of the rows, and keeping a new one

use iced::{Task, advanced::widget::operate};

use super::{Kept, Measured, Measures, scroll};
use crate::front::{
    App, Message, Report,
    update::{
        Rows,
        rows::paging::{
            Landing, measured,
            viewport::{Shape, Viewport},
        },
    },
};

impl App {
    /// Lands as `land` tells for the rows in view: at once on the shape
    /// kept, which then scrolls to where the landing puts it, or after
    /// measuring the rows when nothing is kept.  `arrive` makes the message
    /// that selects the row of the landing.  Either way the rows are measured
    /// again after the scroll.
    pub(in crate::front::update::rows) fn landing(
        self,
        arrive: impl Fn(usize) -> Message + Send + 'static,
        land: impl Fn(Shape) -> Option<Landing> + Send + 'static,
    ) -> (Self, Task<Message>) {
        let id = self.scrollable();
        let kept = self
            .measures
            .rows
            .filter(|kept| self.fits(*kept) && !self.measures.moved);
        let app = self.remeasured();
        let measure = app.measure_rows();
        let Some(kept) = kept else {
            return (app, measured(id, arrive, land).chain(measure));
        };
        let Some(landing) = land(kept.shape) else {
            return (app, Task::none());
        };
        let shape = Shape {
            scrolled: landing.offset,
            ..kept.shape
        };
        let (app, _) = app
            .with_measures(|measures| Measures {
                rows: Some(Kept { shape, ..kept }),
                ..measures
            })
            .handled(arrive(landing.row));
        (app, scroll(id, landing.offset).chain(measure))
    }

    /// Measures the rows, whose answer keeps the measure unless another
    /// measure has been asked for since
    pub(in crate::front::update) fn measure_rows(&self) -> Task<Message> {
        let (serial, rows, count) = (self.measures.serial, self.rows(), self.row_count());
        operate(Viewport::of(self.scrollable())).map(move |shape| {
            Message::Report(Report::Measured(Measured::Rows {
                serial,
                rows,
                count,
                shape,
            }))
        })
    }

    pub(in crate::front::update) fn with_measure(
        self,
        serial: u64,
        rows: Rows,
        count: usize,
        shape: Shape,
    ) -> Self {
        if serial != self.measures.serial {
            return self;
        }
        self.with_measures(|measures| Measures {
            rows: Some(Kept { rows, count, shape }),
            moved: false,
            ..measures
        })
    }
}
