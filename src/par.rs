// Work shared among the machine's cores, with std threads only. Every pool in Doug goes through
// here, so one setting caps them all: `DOUG_THREADS=N` (a caller running several Doug processes at
// once gives each a share of the cores instead of all of them).

use std::sync::atomic::{AtomicUsize, Ordering};

/// How many threads a pool may use: `DOUG_THREADS` when it is a whole number of at least 1,
/// otherwise every core the machine offers.
pub fn threads() -> usize {
    std::env::var("DOUG_THREADS").ok().and_then(|v| v.trim().parse().ok()).filter(|&n: &usize| n >= 1).unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()))
}

/// What `f` makes of each job, in the jobs' order, the work shared among the cores.
pub fn each<T: Sync, R: Send>(jobs: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let hands = threads().min(jobs.len());
    let work = || {
        let mut done = Vec::new();
        while let Some((i, job)) = Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|i| Some((i, jobs.get(i)?))) {
            done.push((i, f(job)));
        }
        done
    };
    let mut all: Vec<(usize, R)> = std::thread::scope(|t| {
        let others: Vec<_> = (1..hands).map(|_| t.spawn(work)).collect();
        let mut all = work();
        for o in others {
            all.extend(o.join().unwrap_or_else(|e| std::panic::resume_unwind(e)));
        }
        all
    });
    all.sort_by_key(|d| d.0);
    all.into_iter().map(|d| d.1).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn work_shared_among_cores_comes_back_in_order() {
        let jobs: Vec<usize> = (0..500).collect();
        assert_eq!(super::each(&jobs, |j| j * 3), jobs.iter().map(|j| j * 3).collect::<Vec<_>>());
        assert!(super::each(&Vec::<usize>::new(), |j| *j).is_empty());
    }
}
