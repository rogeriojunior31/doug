// Work shared among the machine's cores, with std threads only. Every pool in Doug goes through
// here, so one setting caps them all: `DOUG_THREADS=N` (a caller running several Doug processes at
// once gives each a share of the cores instead of all of them).

use std::sync::atomic::{AtomicUsize, Ordering};

/// With `DOUG_TIME` set, says on stderr how long a step took (for finding where time goes).
pub fn lap(what: &str, since: std::time::Instant) {
    if std::env::var_os("DOUG_TIME").is_some() {
        eprintln!("time {:>8.1} ms  {}", since.elapsed().as_secs_f64() * 1000.0, what);
    }
}

/// How many threads a pool may use: `DOUG_THREADS` when it is a whole number of at least 1,
/// otherwise every core the machine offers.
pub fn threads() -> usize {
    std::env::var("DOUG_THREADS").ok().and_then(|v| v.trim().parse().ok()).filter(|&n: &usize| n >= 1).unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()))
}

thread_local! {
    /// While a thread works for a pool, its share of the threads: a pool asked for inside it gets
    /// that many, so pools within pools (the jobs of `doug build`, each drawing a model) never ask
    /// for more threads than the cores.
    static SHARE: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// What `f` makes of each job, in the jobs' order, the work shared among the cores.
pub fn each<T: Sync, R: Send>(jobs: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    each_by(jobs, usize::MAX, f)
}

/// As `each`, with at most `most` jobs at once; each of them has an even share of the threads
/// for the pools it asks for.
pub fn each_by<T: Sync, R: Send>(jobs: &[T], most: usize, f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let have = SHARE.with(|s| s.get()).unwrap_or_else(threads);
    let hands = have.min(most).min(jobs.len()).max(1);
    if hands == 1 {
        return jobs.iter().map(f).collect();
    }
    let share = (have / hands).max(1);
    let next = AtomicUsize::new(0);
    let work = || {
        let was = SHARE.with(|s| s.replace(Some(share)));
        let mut done = Vec::new();
        while let Some((i, job)) = Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|i| Some((i, jobs.get(i)?))) {
            done.push((i, f(job)));
        }
        SHARE.with(|s| s.set(was));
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

    #[test]
    fn a_pool_inside_a_full_pool_runs_on_its_own_thread() {
        if super::threads() < 2 {
            return;
        }
        let outer: Vec<usize> = (0..64).collect();
        let sums = super::each(&outer, |&k| {
            let me = std::thread::current().id();
            let inner: Vec<usize> = (0..50).collect();
            let r = super::each(&inner, |&j| (j + k, std::thread::current().id() == me));
            assert!(r.iter().all(|x| x.1));
            r.iter().map(|x| x.0).sum::<usize>()
        });
        assert_eq!(sums, outer.iter().map(|k| 1225 + 50 * k).collect::<Vec<_>>());
    }

    #[test]
    fn a_narrow_pool_keeps_its_order() {
        let jobs: Vec<usize> = (0..100).collect();
        let r = super::each_by(&jobs, 3, |&k| super::each(&jobs[..k % 7], |j| j + k).iter().sum::<usize>());
        assert_eq!(r, jobs.iter().map(|&k| (0..k % 7).map(|j| j + k).sum::<usize>()).collect::<Vec<_>>());
    }
}
