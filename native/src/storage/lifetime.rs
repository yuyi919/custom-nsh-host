//! NSH can finalize JS classes outside the runtime context. Reserve cleanup
//! capacity at creation, when the caller can still handle a busy error.
use std::sync::Arc;
use tokio::{
    runtime::Handle,
    sync::{Semaphore, SemaphorePermit},
};

static HANDLES: Semaphore = Semaphore::const_new(32);

pub(super) struct Managed<T: Send + Sync + 'static> {
    runtime: Handle,
    owned: Option<(Arc<T>, SemaphorePermit<'static>)>,
}

impl<T: Send + Sync + 'static> Managed<T> {
    // Called only in a JOBS worker. The captured handle also works in GC callbacks.
    pub fn new(make: impl FnOnce() -> Result<Arc<T>, String>) -> Result<Self, String> {
        let permit = HANDLES
            .try_acquire()
            .map_err(|_| "Storage: too many live handles")?;
        Ok(Self {
            runtime: Handle::current(),
            owned: Some((make()?, permit)),
        })
    }

    pub fn get(&self) -> &T {
        self.owned.as_ref().expect("present until Drop").0.as_ref()
    }

    pub fn share(&self) -> Arc<T> {
        self.owned.as_ref().expect("present until Drop").0.clone()
    }
}

impl<T: Send + Sync + 'static> Drop for Managed<T> {
    fn drop(&mut self) {
        // At most 32 live + queued handles. An in-flight job may keep the
        // resource longer, in which case its worker performs the final drop.
        let owned = self.owned.take();
        drop(self.runtime.spawn_blocking(move || drop(owned)));
    }
}

#[test]
fn finalizing_outside_the_runtime_still_releases_on_a_worker() {
    use std::{sync::mpsc, thread, time::Duration};
    struct Check(mpsc::Sender<thread::ThreadId>);
    impl Drop for Check {
        fn drop(&mut self) {
            let _ = self.0.send(thread::current().id());
        }
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let (tx, rx) = mpsc::channel();
    let value = runtime
        .block_on(super::JOBS.run(move || Managed::new(|| Ok(Arc::new(Check(tx))))))
        .unwrap();
    assert!(Handle::try_current().is_err());
    drop(value);
    assert_ne!(
        rx.recv_timeout(Duration::from_secs(4)).unwrap(),
        thread::current().id()
    );
}
