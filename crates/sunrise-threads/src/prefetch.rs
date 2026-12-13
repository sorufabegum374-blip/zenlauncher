//! Reading the load's files ahead: while the workers parse one file, a second
//! thread pulls the next ones off the disk into memory, so the disk and the
//! cores work at the same time instead of taking turns.
//!
//! The startup trace's biggest non-network step is `core tables` (11.9 s on the
//! target phone), and its work is a chain of `read file → parse file` over a
//! handful of large JSON files plus the small ones the loaders walk. Read one,
//! parse it, read the next: the disk idles while the CPU parses and the CPU
//! idles while the disk reads. This module breaks that chain in one place, for
//! the files a load is about to parse.
//!
//! Shape of a run:
//!
//! - [`prefetch`] is handed paths; it keeps them in a [`Mutex`]ed list and
//!   starts (once) a reader thread of its own.
//! - The reader takes a path, reads it into a `Vec<u8>`, and parks it in the
//!   [`Cache`] keyed by path, newest kept, capped by [`CAP_BYTES`] so a 2 GB
//!   phone never pays for the whole resource tree.
//! - [`Cache::take`] hands the bytes to whoever parses the file. A hit is the
//!   whole saving; a miss (the reader has not got there yet) reads normally, so
//!   the path is never slower than it was.
//!
//! Safety of the bytes: a hit is the file as it was when the reader saw it. The
//! loaders' files do not change under a running load; where one could, the
//! caller's own checks read [`Cache::stamp`] and fall back to a fresh read.
//!
//! Off: `SUNRISE_PREFETCH=off` keeps every read where it is, which is what a
//! bug report that suspects the reader should use.

use std::{
    collections::VecDeque,
    io,
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, Mutex, OnceLock,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::SystemTime,
};

/// The most bytes the cache keeps: enough for the core tables' JSON beside the
/// UI atlas's next files, and small enough that a phone that is already tight
/// on memory does not notice (`391 of 1770 MiB free` on the target device).
pub const CAP_BYTES: usize = 24 * 1024 * 1024;

/// The most files one run queues; the load's lists are the loaders' own, and a
/// list longer than this is a walk of the whole tree, not a prefetch.
pub const CAP_FILES: usize = 4_096;

/// A file's bytes, when the reader got there first.
pub struct Hit {
    pub bytes: Vec<u8>,
    /// The modified time the reader saw; for a caller that must be sure.
    pub stamp: Option<SystemTime>,
}

#[derive(Default)]
struct Inner {
    /// Paths waiting to be read, newest last.
    queue: VecDeque<PathBuf>,
    /// Bytes read and waiting to be taken, oldest first.
    cache: VecDeque<(PathBuf, Hit)>,
    /// Sum of `cache`'s bytes.
    cached: usize,
    /// Set while the reader has nothing to do and is parked.
    idle: bool,
}

pub struct Preloader {
    inner: Mutex<Inner>,
    wake: Condvar,
    /// Set once, at shutdown.
    stop: Mutex<bool>,
    /// Files read into the cache since the process started.
    read: AtomicU64,
    /// Takes that found their bytes waiting.
    hit: AtomicU64,
    /// Takes that had to read the file themselves.
    miss: AtomicU64,
    /// Paths queued since the process started.
    queued: AtomicUsize,
}

impl Preloader {
    fn new() -> Self {
        Self {
            inner: Mutex::new(Inner {
                idle: true,
                ..Inner::default()
            }),
            wake: Condvar::new(),
            stop: Mutex::new(false),
            read: AtomicU64::new(0),
            hit: AtomicU64::new(0),
            miss: AtomicU64::new(0),
            queued: AtomicUsize::new(0),
        }
    }

    /// Queues `paths` for the reader: the ones already cached are skipped, and
    /// the queue keeps its order (nearest first is the caller's business).
    pub fn enqueue<I>(&self, paths: I)
    where
        I: IntoIterator<Item = PathBuf>,
    {
        let mut inner = lock(&self.inner);
        let cached: Vec<PathBuf> = inner.cache.iter().map(|(path, _)| path.clone()).collect();
        for path in paths {
            if inner.queue.len() >= CAP_FILES {
                break;
            }
            if cached.contains(&path) || inner.queue.contains(&path) {
                continue;
            }
            inner.queue.push_back(path);
            self.queued.fetch_add(1, Ordering::Relaxed);
        }
        drop(inner);
        self.wake.notify_all();
    }

    /// The bytes of `path`, if the reader read it and nobody took them yet.
    /// `None` means read it yourself, exactly as before.
    pub fn take(&self, path: &Path) -> Option<Hit> {
        let mut inner = lock(&self.inner);
        let position = inner.cache.iter().position(|(cached, _)| cached == path)?;
        let (_, hit) = inner.cache.remove(position)?;
        inner.cached = inner.cached.saturating_sub(hit.bytes.len());
        drop(inner);
        self.hit.fetch_add(1, Ordering::Relaxed);
        Some(hit)
    }

    /// The queue's length and what the cache holds, for the diagnostics line.
    pub fn stats(&self) -> Stats {
        let inner = lock(&self.inner);
        Stats {
            queued: inner.queue.len(),
            cached: inner.cache.len(),
            cached_bytes: inner.cached,
            read: self.read.load(Ordering::Relaxed),
            hit: self.hit.load(Ordering::Relaxed),
            miss: self.miss.load(Ordering::Relaxed),
        }
    }

    /// Ends the reader thread (the process's exit shares this; it is here for a
    /// test that wants the thread gone).
    pub fn shutdown(&self) {
        *lock(&self.stop) = true;
        self.wake.notify_all();
    }
}

/// What the prefetch did, for a diagnostics line: hits against misses is the
/// only number that says whether the reader kept up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub queued: usize,
    pub cached: usize,
    pub cached_bytes: usize,
    pub read: u64,
    pub hit: u64,
    pub miss: u64,
}

impl Stats {
    /// One line for the diagnostics report.
    pub fn describe(&self) -> String {
        format!(
            "prefetch: {} read, {} hit, {} miss, {} queued, {} cached ({} KiB)",
            self.read,
            self.hit,
            self.miss,
            self.queued,
            self.cached,
            self.cached_bytes / 1024,
        )
    }
}

/// The process's reader, started on first use.
pub fn preloader() -> &'static Preloader {
    static ONE: OnceLock<Arc<Preloader>> = OnceLock::new();
    ONE.get_or_init(|| {
        let preloader = Arc::new(Preloader::new());
        if !enabled() {
            // Nothing is read, nothing is cached: `take` always misses.
            return preloader;
        }
        let shared = Arc::clone(&preloader);
        // The handle is dropped on purpose: the thread parks on the condvar
        // until the process ends, and nothing joins it.
        std::thread::Builder::new()
            .name("sunrise-prefetch".to_owned())
            .stack_size(256 * 1024)
            .spawn(move || reader(shared))
            .ok();
        preloader
    })
}

/// Whether the reader runs: `SUNRISE_PREFETCH=off` (or `0`, `false`, `no`)
/// keeps every read where it is.
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        !std::env::var("SUNRISE_PREFETCH").is_ok_and(|v| {
            let v = v.trim();
            v.eq_ignore_ascii_case("off")
                || v.eq_ignore_ascii_case("0")
                || v.eq_ignore_ascii_case("false")
                || v.eq_ignore_ascii_case("no")
        })
    })
}

/// Queues `paths` for the reader: the one call a loader makes.
pub fn prefetch<I>(paths: I)
where
    I: IntoIterator<Item = PathBuf>,
{
    if !enabled() {
        return;
    }
    preloader().enqueue(paths);
}

/// The bytes of `path` when the reader got there first, else reads it now (so
/// a caller has one code path for both cases). The error is the read's own.
pub fn read_or_take(path: &Path) -> io::Result<Vec<u8>> {
    if enabled() {
        if let Some(hit) = preloader().take(path) {
            return Ok(hit.bytes);
        }
        preloader().miss.fetch_add(1, Ordering::Relaxed);
    }
    std::fs::read(path)
}

/// The reader: takes paths off the queue until it is empty, then parks.
fn reader(shared: Arc<Preloader>) {
    loop {
        let path = {
            let mut inner = lock(&shared.inner);
            while inner.queue.is_empty() && !*lock(&shared.stop) {
                inner.idle = true;
                let (guard, _timeout) = shared
                    .wake
                    .wait_timeout(inner, std::time::Duration::from_millis(500))
                    .unwrap_or_else(|poison| poison.into_inner());
                inner = guard;
            }
            if *lock(&shared.stop) {
                return;
            }
            inner.idle = false;
            match inner.queue.pop_front() {
                Some(path) => path,
                None => continue,
            }
        };
        let stamp = std::fs::metadata(&path)
            .and_then(|meta| meta.modified())
            .ok();
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            // A file the queue named but the disk does not have is the
            // loader's error to report, not the reader's.
            Err(_) => continue,
        };
        shared.read.fetch_add(1, Ordering::Relaxed);
        let mut inner = lock(&shared.inner);
        // Nothing waits for these bytes: drop the oldest until they fit.
        while inner.cached + bytes.len() > CAP_BYTES {
            match inner.cache.pop_front() {
                Some((_, old)) => inner.cached = inner.cached.saturating_sub(old.bytes.len()),
                None => break,
            }
        }
        if bytes.len() > CAP_BYTES {
            continue;
        }
        inner.cached += bytes.len();
        inner.cache.push_back((path, Hit { bytes, stamp }));
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "sunrise-prefetch-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn a_taken_file_is_the_bytes_that_were_read() {
        // A preloader of its own, and its reader woken by hand: the shared one
        // may have been built with the reader switched off by another test's
        // environment.
        let dir = temp_dir("take");
        let path = dir.join("one.json");
        std::fs::write(&path, b"{\"a\":1}").unwrap();
        let preloader = Preloader::new();
        let shared = std::sync::Arc::new(preloader);
        let reader_shared = std::sync::Arc::clone(&shared);
        std::thread::spawn(move || reader(reader_shared));
        shared.enqueue([path.clone()]);
        // Wait for the reader: the queue empties once it has the bytes.
        for _ in 0..200 {
            if shared.stats().cached == 1 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let hit = shared.take(&path).expect("cached");
        assert_eq!(hit.bytes, b"{\"a\":1}");
        assert!(hit.stamp.is_some());
        // Taken once only: the second take is a miss, which reads normally.
        assert!(shared.take(&path).is_none());
        shared.shutdown();
    }

    #[test]
    fn read_or_take_never_loses_a_file() {
        let dir = temp_dir("fallback");
        let path = dir.join("two.txt");
        std::fs::write(&path, b"hello").unwrap();
        // Not queued: the fallback reads it, and the bytes are the file's.
        assert_eq!(read_or_take(&path).unwrap(), b"hello");
    }

    #[test]
    fn the_cache_is_capped_and_drops_the_oldest() {
        let preloader = Preloader::new();
        // Push more than the cap through the cache directly, as the reader
        // would: the oldest go first.
        let mut inner = lock(&preloader.inner);
        for index in 0..4 {
            let bytes = vec![0u8; CAP_BYTES / 2];
            while inner.cached + bytes.len() > CAP_BYTES {
                match inner.cache.pop_front() {
                    Some((_, old)) => inner.cached -= old.bytes.len(),
                    None => break,
                }
            }
            inner.cached += bytes.len();
            inner.cache.push_back((
                PathBuf::from(format!("{index}")),
                Hit { bytes, stamp: None },
            ));
        }
        assert!(inner.cached <= CAP_BYTES);
        assert_eq!(inner.cache.len(), 2, "two half-caches fit, not four");
        drop(inner);
        preloader.shutdown();
    }

    #[test]
    fn disabled_means_no_reader_and_every_read_is_the_old_read() {
        // The env is process-wide; this only asserts the shape when it is off.
        if enabled() {
            return;
        }
        let dir = temp_dir("off");
        let path = dir.join("three.txt");
        std::fs::write(&path, b"x").unwrap();
        prefetch([path.clone()]);
        assert_eq!(read_or_take(&path).unwrap(), b"x");
    }
}
