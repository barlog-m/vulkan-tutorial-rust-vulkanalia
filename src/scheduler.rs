use log::warn;

use crate::consts::MAX_THREADS;
use crate::utils::num_actual_threads;

pub struct Scheduler {
    pool: rayon::ThreadPool,
}

impl Scheduler {
    pub fn new() -> Self {
        let num_actual_threads = num_actual_threads();
        let num_threads = if num_actual_threads > MAX_THREADS {
            warn!(
                "available_parallelism {} exceeds MAX_THREADS {}",
                num_actual_threads, MAX_THREADS
            );
            MAX_THREADS
        } else {
            num_actual_threads
        };

        Self {
            pool: rayon::ThreadPoolBuilder::new()
                .num_threads(num_threads)
                .thread_name(|i| format!("worker-{i}"))
                .build()
                .expect("failed to build thread pool"),
        }
    }

    pub fn install<R: Send>(&self, f: impl FnOnce() -> R + Send) -> R {
        self.pool.install(f)
    }

    pub fn scope<'scope>(&self, f: impl FnOnce(&rayon::Scope<'scope>) + Send) {
        self.pool.scope(f);
    }

    pub fn num_threads(&self) -> usize {
        self.pool.current_num_threads()
    }
}
