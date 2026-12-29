//! Replay scene uniforms, never audio, pixels or the simulation itself.
//! A short slow-motion passage can accumulate up to two seconds of lag.
//! Freeze pins the playhead. Reverse consumes up to two more seconds of
//! history and holds there. Reducing the effect catches up to the live view.

use crate::render::Frame;
use std::collections::VecDeque;

const WINDOW: f64 = 2.0;
const FPS: usize = 60;
// Keep one extra sample at either end for uneven frame intervals.
const LIMIT: usize = 2 * WINDOW as usize * FPS + 2;

#[derive(Default)]
pub(super) struct Rewind {
    frames: VecDeque<(f64, Frame)>,
    now: f64,
    cursor: f64,
    reverse_start: Option<f64>,
}

impl Rewind {
    pub(super) fn clear(&mut self) {
        self.frames.clear();
        self.now = 0.;
        self.cursor = 0.;
        self.reverse_start = None;
    }

    fn record(&mut self, frame: Frame) {
        // Always keep the most recent frame for a seamless freeze. Thin
        // intermediate samples above 60 Hz so fast displays get the same span.
        let len = self.frames.len();
        if len >= 2 && self.frames[len - 1].0 - self.frames[len - 2].0 < 0.999 / FPS as f64 {
            self.frames.pop_back();
        }
        if self.frames.len() == LIMIT {
            self.frames.pop_front();
        }
        self.frames.push_back((self.now, frame));
    }

    pub(super) fn sample(&mut self, frame: Frame, dt: f32, warp: f32) -> Frame {
        if self.frames.back().is_some_and(|(_, last)| {
            last.tuning[3] != frame.tuning[3]
                || last.lens[2] != frame.lens[2]
                || (last.observer[3] > 0.) != (frame.observer[3] > 0.)
        }) {
            self.clear();
        }
        let dt = f64::from(dt.max(0.));
        let warp = f64::from(warp.clamp(0., 2.));
        if self.frames.is_empty() {
            self.record(frame);
            return frame;
        }
        if warp >= 1. {
            // Stop recording so a long hold cannot overwrite the frozen view.
            let start = *self.reverse_start.get_or_insert(self.cursor);
            self.cursor = (self.cursor - dt * (warp - 1.)).max(start - WINDOW);
        } else {
            self.reverse_start = None;
            self.now += dt;
            self.record(frame);
            self.cursor = (self.cursor + dt * (1. - warp)).max(self.now - WINDOW * warp);
            if warp == 0. {
                return frame;
            }
        }

        // Choose the nearest whole pose. Interpolating shader uniforms can
        // produce invalid camera bases and fractional layer or mode indices.
        let index = self.frames.partition_point(|(time, _)| *time < self.cursor);
        let i = if index == self.frames.len()
            || (index > 0
                && self.cursor - self.frames[index - 1].0 < self.frames[index].0 - self.cursor)
        {
            index - 1
        } else {
            index
        };
        let mut pose = self.frames[i].1;
        pose.screen[..2].copy_from_slice(&frame.screen[..2]);
        pose.distortion = frame.distortion;
        pose.trace = frame.trace;
        pose.transition = frame.transition;
        pose
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(time: f32) -> Frame {
        Frame {
            screen: [0., 0., time, time],
            distortion: [time; 4],
            trace: [time + 1.; 4],
            transition: [time + 2.; 4],
            ..Frame::default()
        }
    }

    #[test]
    fn slow_freeze_reverse_and_resume_keep_the_effects_live() {
        for fps in [30, 60, 144] {
            let mut rewind = Rewind::default();
            let dt = 1. / fps as f32;
            for n in 0..=4 * fps {
                let t = n as f32 * dt;
                let out = rewind.sample(pose(t), dt, if n <= 3 * fps { 0. } else { 0.5 });
                let expected = t.min(3.) + (t - 3.).max(0.) * 0.5;
                assert!((out.screen[2] - expected).abs() < 0.035);
            }
            let frozen = rewind.sample(pose(5.), dt, 1.).screen[2];
            for _ in 0..5 * fps {
                let frame = pose(6.);
                let held = rewind.sample(frame, dt, 1.);
                assert_eq!(held.screen[2], frozen);
                assert_eq!(held.distortion, frame.distortion);
                assert_eq!(held.trace, frame.trace);
                assert_eq!(held.transition, frame.transition);
            }
            for n in 1..=3 * fps {
                let out = rewind.sample(pose(10.), dt, 2.);
                let expected = 3.5 - (n as f32 * dt).min(2.);
                assert!((out.screen[2] - expected).abs() < 0.035);
            }
            assert_eq!(rewind.sample(pose(12.), dt, 0.).screen[2], 12.);
            assert!(rewind.frames.len() <= LIMIT);
        }
    }

    #[test]
    fn cuts_and_input_changes_cannot_show_an_old_scene() {
        let mut rewind = Rewind::default();
        let mut frame = pose(0.);
        rewind.sample(frame, 0.02, 0.);
        frame.tuning[3] = 3.;
        assert_eq!(rewind.sample(frame, 0.02, 1.).tuning[3], 3.);
        frame.observer[3] = 1.;
        assert_eq!(rewind.sample(frame, 0.02, 2.).observer[3], 1.);
        frame.lens[2] = 5.;
        assert_eq!(rewind.sample(frame, 0.02, 1.).lens[2], 5.);
        rewind.clear();
        frame.screen[2] = 4.;
        assert_eq!(rewind.sample(frame, 0.02, 2.).screen[2], 4.);
    }
}
