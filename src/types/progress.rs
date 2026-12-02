/// A callback that receives the current tracing progress as a [`f64`] (`0.0..=1.0`).
///
/// The callback is dispatched via `dyn FnMut(f64)`, so that the [`trace`][crate::tracing::trace]
/// function can be monomorphized. It mainly just calls other functions though, so maybe it's okay
/// to use generics here. It would also be nice to not need to store the `progress_cb` separately.
/// Then there'd also be no point in throttling - the user can implement it if they need it.
/// TODO: investigate polymorphism with `Progress`.
pub struct Progress<'a> {
    callback: &'a mut dyn FnMut(f64),
    start: f64,
    length: f64,
    epsilon: f64,
}

impl<'a> Progress<'a> {
    /// Creates a progress callback.
    ///
    /// # Examples
    ///
    /// ```
    /// use bmp_trace::{tracing::{Params, trace}, types::{Bitmap, Progress}};
    ///
    /// let mut progress_cb = |progress| println!("Tracing... {:>5.1}%", progress * 100.0);
    /// let mut progress = Progress::new(&mut progress_cb);
    ///
    /// // TODO: use trace in the example when Bitmap and trace usage are improved
    /// ```
    pub fn new(callback: &'a mut dyn FnMut(f64)) -> Self {
        Self { callback, start: 0.0, length: 1.0, epsilon: 0.0 }
    }
    pub fn with_epsilon(self, epsilon: f64) -> Self {
        assert!(epsilon >= 0.0);
        Self { epsilon, ..self }
    }

    pub(crate) fn sub_range(&mut self, from: f64, to: f64) -> Self {
        let callback = unsafe { &mut *std::ptr::from_mut(self.callback) };
        Self { callback, epsilon: self.epsilon, start: from, length: to - from }
    }

    // Instead of re-using the Progress<'a> struct for progress reports (which would require doing
    // math and comparisons with floating-point numbers), we turn it into a Reporter<'a>, which
    // tracks its progress in integers, avoiding frequent unnecessary int->float conversions.
    pub(crate) fn into_reporter(self, total: usize) -> Reporter<'a> {
        Reporter {
            callback: self.callback,
            subrange_end: total,
            next_report_at: 0,
            offset_in_super_range: self.start,
            scale_in_super_range: self.length,
            // Keep epsilon at least 1, so that the same progress is not reported twice
            epsilon: ((self.epsilon / self.length * total as f64) as usize).max(1),
        }
    }
}

pub(crate) struct Reporter<'a> {
    callback: &'a mut dyn FnMut(f64),
    // TODO: Some math here can be simplified a bit (e.g. pre-multiply max)
    subrange_end: usize,
    next_report_at: usize,
    epsilon: usize,
    offset_in_super_range: f64,
    scale_in_super_range: f64,
}

impl<'a> Reporter<'a> {
    pub(crate) fn report_progress(&mut self, current: usize) {
        if current >= self.next_report_at {
            self.next_report_at = current + self.epsilon;
            let sub_progress = current as f64 / self.subrange_end as f64;
            let progress = self.offset_in_super_range + sub_progress * self.scale_in_super_range;
            (self.callback)(progress)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simulate_tracing(build: impl FnOnce(&mut dyn FnMut(f64)) -> Progress) -> Vec<f64> {
        // We'll collect reported progress values into a Vec
        let mut results = Vec::new();
        let mut progress_cb = |p| results.push(p);
        let mut progress = build(&mut progress_cb);

        // Simulating decomposition::bm_to_path_list() - 0.0..=0.1
        const HEIGHT: usize = 100;
        let mut sub_progress = progress.sub_range(0.0, 0.1).into_reporter(HEIGHT);

        // Reports progress values: 0.02, 0.04, 0.06, 0.08, 0.10.
        for i in (0..HEIGHT).rev().filter(|&x| x.is_multiple_of(20)) {
            // 0.0 + (100 - 80) * 0.1 = 0.02
            // 0.0 + (100 - 0 ) * 0.1 = 0.10
            sub_progress.report_progress(HEIGHT - i);
        }
        // This shouldn't dispatch, because 100 (0.10) was reported earlier
        sub_progress.report_progress(HEIGHT);

        // Simulating tracing::trace() - 0.1..=1.0
        let mut progress = progress.sub_range(0.1, 1.0).into_reporter(1000);

        // 0.1 + (50 / 1000) * 0.9 = 0.145
        progress.report_progress(50);
        progress.report_progress(200);
        progress.report_progress(600);
        progress.report_progress(800);
        progress.report_progress(820);
        // 0.1 + (1000 / 1000) * 0.9 = 1.0
        progress.report_progress(1000);

        // Round the progress values to 9 digits, to make assertions simpler
        results.iter_mut().for_each(|x| *x = (*x * 1e9).round() / 1e9);
        results
    }

    #[test]
    fn test() {
        // No throttling, every little bit of progress is reported
        let results = simulate_tracing(|cb| Progress::new(cb));
        assert_eq!(results, [0.02, 0.04, 0.06, 0.08, 0.10, 0.145, 0.28, 0.64, 0.82, 0.838, 1.0]);

        // A difference of at least 0.03 between each callback
        let results = simulate_tracing(|cb| Progress::new(cb).with_epsilon(0.03));
        assert_eq!(results, [0.02, 0.06, 0.10, 0.145, 0.28, 0.64, 0.82, 1.0]);

        // At least 0.1 between each callback
        let results = simulate_tracing(|cb| Progress::new(cb).with_epsilon(0.1));
        assert_eq!(results, [0.02, 0.145, 0.28, 0.64, 0.82, 1.0]);
    }
}
