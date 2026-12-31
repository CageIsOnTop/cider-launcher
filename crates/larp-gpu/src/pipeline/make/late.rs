//! Says why a pipeline was not ready when a draw or dispatch first asked for
//! it. World geometry is left out until its pipeline is made, so that a
//! compile does not stop the frame ([`super`]). The counts of draws left
//! out do not say what the pipeline waited for: a place in the queue, the
//! driver, or a compile its blob on disk should have spared.

use std::cell::Cell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// How the host was given a pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::pipeline) enum Source {
    /// No call reached the host on this thread, or it failed.
    Unknown,
    /// From its blob on disk.
    Blob,
    NoBlob,
    /// The host refused its blob.
    Refused,
    Damaged,
}

thread_local! {
    /// What the host's last creation on this thread came from, and its time.
    static LAST: Cell<(Source, Duration)> = const { Cell::new((Source::Unknown, Duration::ZERO)) };
}

pub(in crate::pipeline) fn created(source: Source, took: Duration) {
    LAST.set((source, took));
}

/// Forgets the last creation, before this thread makes a pipeline.
pub(in crate::pipeline) fn begin() -> Instant {
    LAST.set((Source::Unknown, Duration::ZERO));
    Instant::now()
}

/// Pipelines a first draw did not get, by address (an identity only: those of
/// the title are never freed), and when it asked. Short: what is being made.
struct Late {
    waiting: Mutex<Vec<(usize, Instant)>>,
    /// Its length, for the workers' look without the lock.
    len: AtomicUsize,
}

static LATE: Late = Late::new();

impl Late {
    const fn new() -> Self {
        Self { waiting: Mutex::new(Vec::new()), len: AtomicUsize::new(0) }
    }

    fn add(&self, id: usize, asked: Instant) {
        let mut waiting = self.waiting.lock().unwrap_or_else(|e| e.into_inner());
        waiting.push((id, asked));
        // With the read in `take`: either that sees this entry, or the caller
        // of `add` sees the pipeline published and takes the entry itself.
        self.len.store(waiting.len(), Ordering::SeqCst);
    }

    /// Gives an entry to one caller only.
    fn take(&self, id: usize) -> Option<Instant> {
        if self.len.load(Ordering::SeqCst) == 0 {
            return None;
        }
        let mut waiting = self.waiting.lock().unwrap_or_else(|e| e.into_inner());
        let at = waiting.iter().position(|&(i, _)| i == id)?;
        let (_, asked) = waiting.swap_remove(at);
        self.len.store(waiting.len(), Ordering::SeqCst);
        Some(asked)
    }
}

/// At most [`Limit::LINES`] lines in each [`Limit::WINDOW`]: a first start has
/// thousands of late pipelines.
struct Limit {
    began: Option<Instant>,
    said: u32,
    left_out: u64,
}

impl Limit {
    const LINES: u32 = 16;
    const WINDOW: Duration = Duration::from_secs(5);

    /// How many lines were left out since the last one, or `None` to leave
    /// this one out too.
    fn admit(&mut self, now: Instant) -> Option<u64> {
        if self.began.is_none_or(|began| now.saturating_duration_since(began) >= Self::WINDOW) {
            self.began = Some(now);
            self.said = 0;
        }
        if self.said == Self::LINES {
            self.left_out += 1;
            return None;
        }
        self.said += 1;
        Some(std::mem::take(&mut self.left_out))
    }
}

/// What a line says of the pipeline.
pub(in crate::pipeline) struct About<'a> {
    pub(in crate::pipeline) key: &'a str,
    pub(in crate::pipeline) stages: Vec<&'a str>,
    /// A quad mask variant: its base pipeline draws in its place.
    pub(in crate::pipeline) quad: bool,
    pub(in crate::pipeline) still_waiting: u64,
}

/// The first draw with the pipeline `id`, which asked at `asked`, went on
/// without it.
pub(in crate::pipeline) fn missed(id: usize, asked: Instant) {
    LATE.add(id, asked);
}

/// The pipeline `id` was published. `began`: when this thread started to make
/// it, `None` where another thread did.
pub(in crate::pipeline) fn ready<'a>(id: usize, began: Option<Instant>, about: impl FnOnce() -> About<'a>) {
    let Some(asked) = LATE.take(id) else {
        return;
    };
    let now = Instant::now();
    static LIMIT: Mutex<Limit> = Mutex::new(Limit { began: None, said: 0, left_out: 0 });
    let Some(left_out) = LIMIT.lock().unwrap_or_else(|e| e.into_inner()).admit(now) else {
        return;
    };
    let ms = |d: Duration| d.as_secs_f64() * 1e3;
    let (source, driver) = if began.is_some() { LAST.get() } else { (Source::Unknown, Duration::ZERO) };
    let About { key, stages, quad, still_waiting } = about();
    tracing::info!(
        late_ms = format_args!("{:.1}", ms(now.saturating_duration_since(asked))),
        queued_ms = format_args!("{:.1}", began.map_or(0.0, |began| ms(began.saturating_duration_since(asked)))),
        make_ms = format_args!("{:.1}", began.map_or(0.0, |began| ms(now.saturating_duration_since(began)))),
        driver_ms = format_args!("{:.1}", ms(driver)),
        ?source,
        ?stages,
        quad,
        still_waiting,
        left_out,
        key,
        "pipeline: late at its first use"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_late_pipeline_is_told_once() {
        let late = Late::new();
        let asked = Instant::now();
        assert_eq!(late.take(1), None);
        late.add(1, asked);
        late.add(2, asked);
        assert_eq!(late.take(3), None, "another pipeline");
        assert_eq!(late.take(1), Some(asked));
        assert_eq!(late.take(1), None);
        assert_eq!(late.take(2), Some(asked));
        assert_eq!(late.len.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_burst_is_cut_short_and_the_rest_counted() {
        let start = Instant::now();
        let mut limit = Limit { began: None, said: 0, left_out: 0 };
        for _ in 0..Limit::LINES {
            assert_eq!(limit.admit(start), Some(0));
        }
        for _ in 0..3 {
            assert_eq!(limit.admit(start), None);
        }
        let later = start + Limit::WINDOW;
        assert_eq!(limit.admit(later), Some(3));
        assert_eq!(limit.admit(later), Some(0));
    }

    #[test]
    fn a_pipeline_does_not_show_the_one_before_it() {
        created(Source::Blob, Duration::from_millis(7));
        assert_eq!(LAST.get(), (Source::Blob, Duration::from_millis(7)));
        begin();
        assert_eq!(LAST.get(), (Source::Unknown, Duration::ZERO));
    }
}
