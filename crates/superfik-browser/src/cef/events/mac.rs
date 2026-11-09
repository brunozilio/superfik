//! CEF's loop on macOS. CEF's loop work dispatches the application's
//! queued events itself (scrolls, clicks, keys). Done between winit's
//! dispatches, winit has no handler set and drops them; done inside one,
//! CEF's nested run loop replays winit's queued events into the busy
//! handler, which panics. So a run-loop timer does it, the way CEF's own
//! sample does on macOS: it fires while winit runs the loop, with its
//! handler set and idle, so everything CEF dispatches reaches winit.

#![allow(unsafe_code)]

use std::cell::Cell;
use std::ptr::NonNull;
use std::rc::Rc;
use std::time::Duration;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2_foundation::{NSRunLoop, NSRunLoopCommonModes, NSTimer};

/// Runs this thread's run loop for `duration`, so CEF's timer fires. A
/// process without a window toolkit (the server running pages) calls it,
/// on the main thread, between its own work.
pub fn spin(duration: Duration) {
    let until = objc2_foundation::NSDate::dateWithTimeIntervalSinceNow(duration.as_secs_f64());
    NSRunLoop::currentRunLoop().runUntilDate(&until);
}

/// A repeating timer on the main run loop calling CEF's loop work while
/// `active` is set. Dropping it stops the timer.
pub(in crate::cef) struct WorkTimer {
    timer: Retained<NSTimer>,
    active: Rc<Cell<bool>>,
}

impl WorkTimer {
    /// Starts the timer; it fires every `interval` once the run loop runs.
    pub(in crate::cef) fn start(interval: Duration) -> Self {
        let active = Rc::new(Cell::new(false));
        let on = Rc::clone(&active);
        let block = RcBlock::new(move |_timer: NonNull<NSTimer>| {
            if on.get() {
                cef::do_message_loop_work();
            }
        });
        // SAFETY: the timer and its block live on the main thread only: it
        // is created here (CEF runs on the main thread) and added to the
        // main run loop, which fires it on that thread.
        let timer = unsafe {
            let timer = NSTimer::timerWithTimeInterval_repeats_block(interval.as_secs_f64(), true, &block);
            // Common modes: it keeps firing during a window resize or drag.
            NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
            timer
        };
        Self { timer, active }
    }

    /// Whether CEF gets its work done when the timer fires.
    pub(in crate::cef) fn set_active(&self, active: bool) {
        self.active.set(active);
    }

    /// The shell's pump does no work here: the timer does, on the run loop.
    pub(in crate::cef) fn tick(&self) {}
}

impl Drop for WorkTimer {
    fn drop(&mut self) {
        self.timer.invalidate();
    }
}
