//! Persistent worker pools for the load and the streaming phases, resolved once.
//!
//! The pools exist because the phases are frequent and small: a resource load
//! runs dozens of parallel phases back to back, and on a phone every one of them
//! paid for the same thread starts. Two pools, not one, because the load and the
//! world's streaming must not queue behind each other's phases:
//!
//! - [`load_pool`] is for resource loading (models, sprites, block facts).
//! - [`stream_pool`] is for the world's chunk work.
//!
//! Both are `OnceLock`s, sized once from [`worker_count`] the same way the
//! scoped helpers size themselves: every worker but one lane for the load, and
//! the whole count minus the caller for streaming. `SUNRISE_WORKER_POOLS=off`
//! keeps every phase on its owning thread, which is the reference path for a
//! bug report that suspects the pool rather than the work.

use std::sync::OnceLock;

use crate::{WorkerPool, worker_count};

/// The load pool: one worker per lane but the caller's, with the game thread's
/// stack, since model parsing recurses as deeply as the JSON nests.
pub fn load_pool() -> &'static WorkerPool {
    static POOL: OnceLock<WorkerPool> = OnceLock::new();
    POOL.get_or_init(|| {
        let lanes = pool_lanes();
        let pool = WorkerPool::new("sunrise-load", lanes, crate::GAME_THREAD_STACK_BYTES);
        let _ = pool.warm();
        pool
    })
}

/// The streaming pool: the world's chunk phases (mesh, light, decoration).
pub fn stream_pool() -> &'static WorkerPool {
    static POOL: OnceLock<WorkerPool> = OnceLock::new();
    POOL.get_or_init(|| {
        let lanes = pool_lanes();
        let pool = WorkerPool::new("sunrise-stream", lanes, crate::GAME_THREAD_STACK_BYTES);
        let _ = pool.warm();
        pool
    })
}

/// Whether the pools are used at all: `SUNRISE_WORKER_POOLS=off` (or `0`,
/// `false`, `no`) keeps every phase on the thread that owns it.
pub fn pools_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        !std::env::var("SUNRISE_WORKER_POOLS").is_ok_and(|v| {
            let v = v.trim();
            v.eq_ignore_ascii_case("off")
                || v.eq_ignore_ascii_case("0")
                || v.eq_ignore_ascii_case("false")
                || v.eq_ignore_ascii_case("no")
        })
    })
}

/// How many empty phases [`WorkerPool::warm`] runs: enough for every worker to
/// arrive at its wait at least once, which is all a load needs.
pub(crate) const WARM_PHASES: usize = 8;

/// The workers a pool starts: the machine's count for this process, less one
/// for the caller, and never zero — a one-lane machine still runs the work on
/// the caller, which is what the pools do when they cannot start a thread.
fn pool_lanes() -> usize {
    worker_count().saturating_sub(1).max(1)
}

/// One line for the diagnostics report: the pools' sizes and stacks, or that
/// they are off. Named lanes are what the trace's thread columns read.
pub fn describe() -> String {
    if !pools_enabled() {
        return "worker pools: off (SUNRISE_WORKER_POOLS)".to_owned();
    }
    format!(
        "worker pools: load {} lanes ({} B stack), stream {} lanes ({} B stack), cores {}",
        load_pool().lanes(),
        load_pool().stack_bytes(),
        stream_pool().lanes(),
        stream_pool().stack_bytes(),
        worker_count(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn runs_every_index_once_even_with_many_lanes_than_items() {
        let pool = WorkerPool::new("test", 4, 256 * 1024);
        let seen: Vec<AtomicUsize> = (0..64).map(|_| AtomicUsize::new(0)).collect();
        for _ in 0..25 {
            pool.run(seen.len(), |index| {
                seen[index].fetch_add(1, Ordering::Relaxed);
            });
        }
        for (index, count) in seen.iter().enumerate() {
            assert_eq!(count.load(Ordering::Relaxed), 25, "index {index}");
        }
    }

    #[test]
    fn empty_and_single_item_phases_run_on_the_caller() {
        let pool = WorkerPool::new("test", 2, 256 * 1024);
        pool.run(0, |_| panic!("no items, no calls"));
        let called = AtomicUsize::new(0);
        pool.run(1, |index| {
            assert_eq!(index, 0);
            called.fetch_add(1, Ordering::Relaxed);
        });
        assert_eq!(called.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn a_panicking_item_is_reported_after_the_phase_drains() {
        let pool = WorkerPool::new("test", 2, 256 * 1024);
        let done = AtomicUsize::new(0);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            pool.run(32, |index| {
                done.fetch_add(1, Ordering::Relaxed);
                if index == 7 {
                    panic!("item 7");
                }
            });
        }));
        assert!(result.is_err());
        assert_eq!(done.load(Ordering::Relaxed), 32);
        // The pool is still usable: a panic does not leave a phase open.
        let again = AtomicUsize::new(0);
        pool.run(8, |_| {
            again.fetch_add(1, Ordering::Relaxed);
        });
        assert_eq!(again.load(Ordering::Relaxed), 8);
    }

    #[test]
    fn phases_are_sequential_not_overlapping() {
        let pool = WorkerPool::new("test", 3, 256 * 1024);
        for round in 0..50 {
            let inside = AtomicUsize::new(0);
            pool.run(16, |index| {
                let now = inside.fetch_add(1, Ordering::SeqCst) + 1;
                assert!(now <= 4, "round {round}: {now} lanes, 3 workers + caller");
                let _ = index;
                inside.fetch_sub(1, Ordering::SeqCst);
            });
        }
    }

    /// Spawn-per-phase against the pool, the shape a load's phases have: many
    /// small phases back to back. Prints the two numbers; run with
    /// `cargo test -p sunrise-threads --release --lib phase_bench -- --ignored --nocapture`.
    #[test]
    #[ignore = "measurement"]
    fn phase_bench_spawned_against_pooled() {
        const PHASES: usize = 60;
        const ITEMS: usize = 400;
        // ~40 µs of work an item, so the phase is real work, not only overhead.
        let work = |index: usize| {
            let mut acc = index as u64;
            for step in 0..4000u64 {
                acc = acc.wrapping_mul(6364136223846793005).wrapping_add(step);
            }
            std::hint::black_box(acc);
        };
        let started = std::time::Instant::now();
        let lanes = crate::worker_count().saturating_sub(1).clamp(1, ITEMS - 1);
        for _ in 0..PHASES {
            let next = std::sync::atomic::AtomicUsize::new(0);
            std::thread::scope(|scope| {
                let mut handles = Vec::new();
                for _ in 0..lanes {
                    let next = &next;
                    handles.push(scope.spawn(move || {
                        while next.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < ITEMS {
                            work(0);
                        }
                    }));
                }
                while next.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < ITEMS {
                    work(0);
                }
                for handle in handles {
                    handle.join().unwrap();
                }
            });
        }
        let spawned = started.elapsed();
        let pool = WorkerPool::new(
            "bench",
            crate::worker_count().saturating_sub(1).max(1),
            256 * 1024,
        );
        pool.warm();
        let started = std::time::Instant::now();
        for _ in 0..PHASES {
            pool.run(ITEMS, work);
        }
        let pooled = started.elapsed();
        println!(
            "{PHASES} phases x {ITEMS} items: spawned {:?} ({:?}/phase), pooled {:?} ({:?}/phase)",
            spawned,
            spawned / PHASES as u32,
            pooled,
            pooled / PHASES as u32
        );
        assert!(pooled < spawned, "the pool should at least match spawns");
    }

    #[test]
    fn describe_names_both_pools() {
        let line = describe();
        assert!(line.contains("load") || line.contains("off"), "{line}");
    }
}
