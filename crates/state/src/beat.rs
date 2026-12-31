//! The beat of the music as it leaves for the speakers, whoever plays it. Soloist plays Spotify past
//! Sonora, so no engine can tell what it sounds like. On Linux the sound server can, which is asked
//! for the one stream that carries the music and nothing else. What is heard is only measured: a few
//! hundred milliseconds of it at most wait in memory, and none of it is kept.

mod ear;
#[cfg(target_os = "linux")]
mod tap;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::Instant;
#[cfg(target_os = "linux")]
use std::{
    sync::{Mutex, PoisonError},
    time::Duration,
};

/// How long after the last look at it the music is still listened to.
#[cfg(target_os = "linux")]
const ATTENTION: Duration = Duration::from_secs(1);

/// What the music does, as the thread that listens to it last told. It listens for as long as
/// somebody looks.
#[derive(Clone)]
pub struct Beat(Arc<Shared>);

struct Shared {
    /// How hard the bass hits now, from 0 to 1, as the bits of an `f32`.
    punch: AtomicU32,
    /// How many times it has hit since the start.
    kicks: AtomicU32,
    /// Whether any sound comes in.
    sounding: AtomicBool,
    born: Instant,
    /// When somebody last looked, in milliseconds since `born`.
    looked: AtomicU64,
    /// Whether the listening thread runs.
    #[cfg(target_os = "linux")]
    running: Mutex<bool>,
}

/// The beat at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pulse {
    /// How hard the bass hits, from 0 to 1. A steady hum counts as nothing, however loud.
    pub punch: f32,
    /// How many times the bass has hit so far, for a view that marks every hit once.
    pub kicks: u32,
    /// Whether any sound is heard. It is not where the music cannot be listened to.
    pub sounding: bool,
}

impl Beat {
    /// The beat of what plays, or `None` on a system where it cannot be listened to.
    pub(crate) fn new() -> Option<Self> {
        cfg!(target_os = "linux").then(|| {
            Self(Arc::new(Shared {
                punch: AtomicU32::new(0),
                kicks: AtomicU32::new(0),
                sounding: AtomicBool::new(false),
                born: Instant::now(),
                looked: AtomicU64::new(0),
                #[cfg(target_os = "linux")]
                running: Mutex::new(false),
            }))
        })
    }

    /// The beat now, which also keeps the music listened to for a moment longer.
    pub fn look(&self) -> Pulse {
        self.0.looked.store(self.age(), Ordering::Relaxed);
        #[cfg(target_os = "linux")]
        self.wake();
        Pulse {
            punch: f32::from_bits(self.0.punch.load(Ordering::Relaxed)),
            kicks: self.0.kicks.load(Ordering::Relaxed),
            sounding: self.0.sounding.load(Ordering::Relaxed),
        }
    }

    fn age(&self) -> u64 {
        self.0.born.elapsed().as_millis() as u64
    }
}

/// The streams of other programs that play now, or none where the sound server cannot be asked.
/// It waits for the server, so call it off the main thread.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub(crate) fn others() -> Vec<u32> {
    #[cfg(target_os = "linux")]
    return tap::others().unwrap_or_else(|error| {
        log::debug!("beat: cannot tell what else plays: {error:#}");
        Vec::new()
    });
    #[cfg(not(target_os = "linux"))]
    Vec::new()
}

#[cfg(target_os = "linux")]
impl Beat {
    fn watched(&self) -> bool {
        let since = (self.age()).saturating_sub(self.0.looked.load(Ordering::Relaxed));
        since < ATTENTION.as_millis() as u64
    }

    fn tell(&self, punch: f32, sounding: bool) {
        self.0.punch.store(punch.to_bits(), Ordering::Relaxed);
        self.0.sounding.store(sounding, Ordering::Relaxed);
    }

    fn kick(&self) {
        self.0.kicks.fetch_add(1, Ordering::Relaxed);
    }

    /// Starts the listening thread unless it runs already.
    fn wake(&self) {
        let mut running = (self.0.running.lock()).unwrap_or_else(PoisonError::into_inner);
        if *running {
            return;
        }
        let beat = self.clone();
        let spawned = std::thread::Builder::new()
            .name("beat".to_owned())
            .spawn(move || tap::run(&beat));
        match spawned {
            Ok(_) => *running = true,
            Err(error) => log::warn!("beat: cannot start listening: {error}"),
        }
    }

    /// Whether the listening thread is to end, as nobody looks any more. Answered under the lock a
    /// look takes to start it, so none is ever left without one.
    fn retire(&self) -> bool {
        let mut running = (self.0.running.lock()).unwrap_or_else(PoisonError::into_inner);
        if self.watched() {
            return false;
        }
        *running = false;
        true
    }
}
