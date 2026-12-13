//! A persistent worker pool: the threads a load's or a tick's parallel phases
//! borrow instead of starting, once per phase, from the OS.
//!
//! `par_map`/`par_chunks_mut` spawn a scoped thread per helper per phase — cheap
//! per call, but a resource load runs dozens of phases back to back on a phone
//! whose cores are small and whose scheduler is busy, and every spawn is a fresh
//! stack reservation, a thread name and a TLS setup. This pool starts its
//! workers once, keeps them parked on a condvar between phases, and hands each
//! phase out as a sequence number: waiters see "phase N is open", take indices
//! atomically, and park again when the next phase number arrives.
//!
//! The calling thread always takes indices too, so it is the last lane to stop
//! and no index can be stranded; a pool whose threads the OS refuses to start
//! simply never contributes, and every index falls to the caller — the serial
//! reference path, unchanged.
//!
//! Lifetime: `run` borrows the closure for the call only. The pool holds it for
//! that window as a `&dyn Fn(usize)` behind a raw pointer whose use is confined
//! to the phase, and clears it under the phase mutex before `run` returns. The
//! `transmute` that erases `&F` into that pointer is the only unsafe step here,
//! and `F: Fn(usize) + Sync` is what makes sharing it across lanes sound.

use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Condvar, Mutex, MutexGuard,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

/// A `&dyn Fn(usize)` with its lifetime and type erased, so one `Job` shape
/// serves every caller. Only [`WorkerPool::run`] creates one, and only for the
/// span of a phase.
type ErasedFn = *const (dyn Fn(usize) + Sync + 'static);

/// The unit of work of one phase: `len` indices, each handed to `func` once.
struct Job {
    /// Next index to take; anything `>= len` means the phase is drained.
    next: AtomicUsize,
    len: usize,
    /// The phase's function. Set and cleared only by [`WorkerPool::run`], only
    /// while holding the job mutex, and `None` outside a phase. The `'static`
    /// is erased at the store and restored at the load: `run` clears it before
    /// its borrow of `f` ends, under this mutex, which is what makes the erase
    /// sound (see [`WorkerPool::run`]).
    func: Option<ErasedFn>,
}

// SAFETY: `func` is only dereferenced by a lane that observed an open phase;
// `run` clears it under this mutex before returning, and the mutex is what
// orders that clear against every lane's read.
unsafe impl Send for Job {}

struct Shared {
    job: Mutex<Job>,
    /// Wakes the workers when a phase opens, closes or the pool shuts down.
    wake: Condvar,
    /// Bumped by the caller only: open, then close, per phase. A worker parks
    /// while this equals the value it last saw.
    phase: AtomicUsize,
    /// Set once, at shutdown: workers return.
    done: AtomicBool,
    /// Set by a worker whose item panicked (the caller re-raises at the end).
    panicked: AtomicBool,
}

/// A pool of parked worker threads: one per subsystem (the resource load, the
/// world's streaming), kept for the process's life.
pub struct WorkerPool {
    shared: Arc<Shared>,
    handles: Vec<std::thread::JoinHandle<()>>,
    /// Workers that reached their wait at least once (see [`Self::warm`]).
    arrived: Arc<AtomicUsize>,
    name: String,
    threads: usize,
    stack: usize,
}

impl WorkerPool {
    /// Starts `threads` workers named `<name>-<i>`, each with `stack` bytes of
    /// stack. A thread the OS refuses reduces the pool and never fails it: a
    /// load must not fail for want of a helper.
    pub fn new(name: &str, threads: usize, stack: usize) -> Self {
        let shared = Arc::new(Shared {
            job: Mutex::new(Job {
                next: AtomicUsize::new(0),
                len: 0,
                func: None,
            }),
            wake: Condvar::new(),
            phase: AtomicUsize::new(0),
            done: AtomicBool::new(false),
            panicked: AtomicBool::new(false),
        });
        let mut handles = Vec::with_capacity(threads);
        let arrived = Arc::new(AtomicUsize::new(0));
        for index in 0..threads {
            let worker_shared = Arc::clone(&shared);
            let worker_arrived = Arc::clone(&arrived);
            let spawned = std::thread::Builder::new()
                .name(format!("{name}-{index}"))
                .stack_size(stack)
                .spawn(move || worker(worker_shared, worker_arrived));
            if let Ok(handle) = spawned {
                handles.push(handle);
            }
        }
        let threads = handles.len();
        Self {
            shared,
            handles,
            arrived,
            name: name.to_owned(),
            threads,
            stack,
        }
    }

    /// The workers this pool actually started (the caller counts in addition).
    pub fn threads(&self) -> usize {
        self.threads
    }

    /// The lanes a phase can use: the started workers plus the caller.
    pub fn lanes(&self) -> usize {
        self.threads + 1
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The stack size each worker was started with, for the diagnostics line.
    pub fn stack_bytes(&self) -> usize {
        self.stack
    }

    /// Runs `f` over `0..len` on this pool and the calling thread and returns
    /// once every index is done. Indices are taken atomically, so completion
    /// order is unspecified and `f` must not depend on it.
    ///
    /// A panic in `f` is re-raised on the caller after the phase closes (its
    /// own lane's payload when it was the one that panicked, a generic message
    /// otherwise), so a load's failure still fails the load.
    pub fn run<F>(&self, len: usize, f: F)
    where
        F: Fn(usize) + Sync,
    {
        if len == 0 {
            return;
        }
        if len == 1 || self.threads == 0 {
            for index in 0..len {
                f(index);
            }
            return;
        }
        self.shared.panicked.store(false, Ordering::Relaxed);
        // Open the phase: publish the work, then release the sequence number.
        {
            let mut job = lock(&self.shared.job);
            job.len = len;
            job.next.store(0, Ordering::Release);
            // SAFETY: `&f` outlives the phase — `run` clears `func` under this
            // same mutex before it returns, so no lane can hold it past the
            // borrow. `F: Sync` is what lets lanes share one `&F`.
            job.func = Some(unsafe {
                std::mem::transmute::<&(dyn Fn(usize) + Sync), ErasedFn>(
                    &f as &(dyn Fn(usize) + Sync),
                )
            });
        }
        self.shared.phase.fetch_add(1, Ordering::SeqCst);
        self.shared.wake.notify_all();

        // The caller takes indices too: being the last lane to stop is what
        // keeps a parked worker from leaving an index undone.
        let own_panic = self.drain();

        // Close the phase before the borrow ends: no lane may read `func` after
        // this point.
        {
            let mut job = lock(&self.shared.job);
            job.func = None;
            job.len = 0;
            job.next.store(0, Ordering::Release);
        }
        self.shared.phase.fetch_add(1, Ordering::SeqCst);
        self.shared.wake.notify_all();

        if let Some(payload) = own_panic {
            std::panic::resume_unwind(payload);
        }
        if self.shared.panicked.load(Ordering::Acquire) {
            std::panic::resume_unwind(Box::new(format!(
                "worker pool `{}`: an item panicked",
                self.name
            )));
        }
    }

    /// Takes indices until none are left, returning this lane's panic payload
    /// if one happened. The phase still drains: an item left undone is worse
    /// than a delayed report.
    fn drain(&self) -> Option<Box<dyn std::any::Any + Send>> {
        let job = lock(&self.shared.job);
        let func = (*job).func?;
        let mut first: Option<Box<dyn std::any::Any + Send>> = None;
        loop {
            let index = job.next.fetch_add(1, Ordering::AcqRel);
            if index >= job.len {
                break;
            }
            // SAFETY: `func` was published by `run` under the job mutex for a
            // phase that is still open, and points at a `&F` whose borrow
            // outlives this call.
            let f = unsafe { &*func };
            // Plainly `f`, as the scoped helpers run it: the work attribution
            // is the caller's (`f` sets its own chunk/span), so a lane adds
            // none of its own.
            match catch_unwind(AssertUnwindSafe(|| f(index))) {
                Ok(()) => {}
                Err(payload) => {
                    if first.is_none() {
                        first = Some(payload);
                    }
                }
            }
        }
        first
    }

    /// Arrives the workers at their wait: runs [`WARM_PHASES`] empty phases,
    /// each with a short pause, so the first real phase does not pay for the
    /// condvar wake-ups of threads that have only just started. Returns how
    /// many arrived (the workers that took part at least once), which the
    /// diagnostics line reports.
    ///
    /// Empty phases never touch the job mutex: they only bump the sequence, so
    /// a worker that misses a whole phase sees a later one and takes nothing.
    pub fn warm(&self) -> usize {
        let mut arrivals = 0usize;
        for _ in 0..crate::pools::WARM_PHASES {
            let before = self.arrived.load(Ordering::Acquire);
            self.shared.phase.fetch_add(1, Ordering::SeqCst);
            self.shared.wake.notify_all();
            std::thread::sleep(std::time::Duration::from_millis(1));
            if self.arrived.load(Ordering::Acquire) > before {
                arrivals += 1;
            }
        }
        arrivals
    }

    /// How many workers have arrived at their wait since the pool started.
    pub fn arrived(&self) -> usize {
        self.arrived.load(Ordering::Acquire)
    }

    /// Stops the workers and joins them.
    pub fn shutdown(&self) {
        self.shared.done.store(true, Ordering::SeqCst);
        self.shared.phase.fetch_add(1, Ordering::SeqCst);
        self.shared.wake.notify_all();
    }
}

impl Drop for WorkerPool {
    fn drop(&mut self) {
        self.shutdown();
        for handle in self.handles.drain(..) {
            let _ = handle.join();
        }
    }
}

impl std::fmt::Debug for WorkerPool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WorkerPool")
            .field("name", &self.name)
            .field("threads", &self.threads)
            .field("lanes", &self.lanes())
            .field("stack", &self.stack)
            .finish()
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // A lane that panicked while holding the job mutex poisons it; the phase
    // state is still a coherent "closed" value, and refusing to recover would
    // turn one phase's panic into every later phase's.
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

fn worker(shared: Arc<Shared>, arrived: Arc<AtomicUsize>) {
    let mut seen = shared.phase.load(Ordering::Acquire);
    // Counted once, on the first pass through the wait: `warm` reads it.
    let mut counted = false;
    loop {
        // Park until the caller opens a phase or the pool shuts down.
        let job = lock(&shared.job);
        let mut phase = shared.phase.load(Ordering::Acquire);
        let mut job = job;
        while phase == seen && !shared.done.load(Ordering::Acquire) {
            let (guard, _timeout) = shared
                .wake
                .wait_timeout(job, std::time::Duration::from_millis(250))
                .unwrap_or_else(|poison| poison.into_inner());
            job = guard;
            phase = shared.phase.load(Ordering::Acquire);
        }
        if shared.done.load(Ordering::Acquire) {
            return;
        }
        if !counted {
            arrived.fetch_add(1, Ordering::Release);
            counted = true;
        }
        seen = phase;
        // Take indices from the open phase, under the job lock that also holds
        // `func` alive.
        if let Some(func) = job.func {
            // SAFETY: as in `drain` — published for this phase, cleared only
            // under this mutex after the phase closes.
            let f = unsafe { &*func };
            loop {
                let index = job.next.fetch_add(1, Ordering::AcqRel);
                if index >= job.len {
                    break;
                }
                if catch_unwind(AssertUnwindSafe(|| f(index))).is_err() {
                    shared.panicked.store(true, Ordering::Release);
                }
            }
        }
        drop(job);
    }
}
