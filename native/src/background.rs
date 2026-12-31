//! NSH polls async methods on the engine thread. Send only owned native
//! data to its blocking pool and reject excess work before queuing it.
use tokio::sync::Semaphore;

pub(crate) struct Limit {
    name: &'static str,
    slots: Semaphore,
}

impl Limit {
    pub const fn new(name: &'static str, capacity: usize) -> Self {
        Self {
            name,
            slots: Semaphore::const_new(capacity),
        }
    }

    // Dedicated owner threads share this same admission budget with the blocking pool.
    pub(crate) fn try_enter(
        &'static self,
    ) -> Result<tokio::sync::SemaphorePermit<'static>, String> {
        self.slots
            .try_acquire()
            .map_err(|_| format!("{}: busy, retry when a task finishes", self.name))
    }

    pub async fn run<T: Send + 'static>(
        &'static self,
        job: impl FnOnce() -> Result<T, String> + Send + 'static,
    ) -> Result<T, String> {
        let slot = self.try_enter()?;
        nsh_core::prelude::blocking(move || {
            // Dropping the awaiting page must not free a slot until the
            // worker actually exits.
            let _slot = slot;
            job()
        })
        .await
        .map_err(|_| format!("{}: worker stopped", self.name))?
    }
}

#[test]
fn workers_are_off_thread_bounded_and_reusable() {
    static JOBS: Limit = Limit::new("Test", 1);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let caller = std::thread::current().id();
    runtime.block_on(async {
        JOBS.run(move || {
            assert_ne!(caller, std::thread::current().id());
            assert!(JOBS.slots.try_acquire().is_err());
            Ok(())
        })
        .await
        .unwrap();
        let held = JOBS.slots.try_acquire().unwrap();
        let busy = JOBS
            .run::<()>(|| panic!("busy worker ran"))
            .await
            .unwrap_err();
        assert!(busy.contains("busy"));
        drop(held);
        let failed = JOBS.run::<()>(|| Err("task error".into())).await;
        assert_eq!(failed.unwrap_err(), "task error");
        assert_eq!(JOBS.run(|| Ok(42)).await.unwrap(), 42);
    });
}

#[test]
fn dropping_the_waiter_does_not_release_a_running_workers_slot() {
    static JOBS: Limit = Limit::new("Test", 1);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    runtime.block_on(async {
        let (started, ready) = tokio::sync::oneshot::channel();
        let (finish, signal) = std::sync::mpsc::channel();
        let waiter = tokio::spawn(JOBS.run(move || {
            started.send(()).unwrap();
            signal
                .recv_timeout(std::time::Duration::from_secs(10))
                .unwrap();
            Ok(())
        }));
        ready.await.unwrap();
        waiter.abort();
        assert!(waiter.await.unwrap_err().is_cancelled());
        assert!(JOBS.run(|| Ok(())).await.unwrap_err().contains("busy"));
        finish.send(()).unwrap();
        drop(JOBS.slots.acquire().await.unwrap());
    });
}
