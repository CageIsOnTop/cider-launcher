//! Exact totals of the work the layer could not record.
//!
//! The counters behind these are drained every second, while the summary
//! line is written every five and rounds to whole draws a frame. A loss of
//! one draw in a hundred frames therefore read as none, and four intervals
//! out of five reached no line at all. This keeps the integers in between.

/// What was lost since the last line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Losses {
    frames: u64,
    direct: u64,
    indirect: u64,
    /// Drained intervals with a loss, of [`Self::intervals`].
    lossy: u32,
    intervals: u32,
}

impl Losses {
    /// Adds one drained interval.
    pub(super) fn add(&mut self, frames: u32, direct: u64, indirect: u64) {
        self.frames += u64::from(frames);
        self.direct += direct;
        self.indirect += indirect;
        self.lossy += u32::from(direct != 0 || indirect != 0);
        self.intervals += 1;
    }

    /// Writes the totals and starts over. Said when nothing was lost too, so
    /// a log can show that rather than leave it to be assumed.
    pub(super) fn line(&mut self) {
        let Losses { frames, direct, indirect, lossy, intervals } = std::mem::take(self);
        tracing::info!(
            frames,
            direct,
            indirect,
            lossy_intervals = lossy,
            intervals,
            "exact render losses since the last summary"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_loss_between_summaries_is_kept() {
        let mut losses = Losses::default();
        losses.add(20, 0, 0);
        losses.add(20, 1, 0);
        losses.add(20, 0, 0);
        losses.add(20, 0, 3);
        losses.add(20, 0, 0);
        assert_eq!(losses, Losses { frames: 100, direct: 1, indirect: 3, lossy: 2, intervals: 5 });
        // The rounded summary shows both of these as zero.
        assert_eq!(format!("{:.0}", losses.direct as f64 / losses.frames as f64), "0");
        losses.line();
        assert_eq!(losses, Losses::default());
    }

    #[test]
    fn a_clean_run_counts_its_frames() {
        let mut losses = Losses::default();
        losses.add(30, 0, 0);
        losses.add(24, 0, 0);
        assert_eq!(losses, Losses { frames: 54, direct: 0, indirect: 0, lossy: 0, intervals: 2 });
    }
}
