//! Task control module to manage concurrent tasks for the board.
//!
//! This implementation allows to run cancellable tasks, from other tasks
use core::{cell::UnsafeCell, future::Future};

use embassy_futures::select::{Either, select};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use portable_atomic_util::Arc;

/// Indicates that a task has been aborted
#[non_exhaustive]
pub struct Aborted {}

/// Inner resources of a task token and task controller.
/// This is a wrapper to communicate signals to tasks.
struct Inner<R, D = ()> {
    /// Used to signal the controlled task to stop
    token: Signal<CriticalSectionRawMutex, ()>,

    /// Used to indicate that the controlled task has exited, and may include a return value.
    exited: Signal<CriticalSectionRawMutex, Result<R, Aborted>>,

    /// Ressources for the task.
    resources: UnsafeCell<D>,
}

impl<R, D> Inner<R, D> {
    /// Creates a new signal pair.
    const fn new(resources: D) -> Self {
        Self {
            token: Signal::new(),
            exited: Signal::new(),
            resources: UnsafeCell::new(resources),
        }
    }

    /// Waits for the controlled task to exit and returns its result, without triggering a stop.
    async fn wait_for_result(&self) -> Result<R, Aborted> {
        // TODO: Figure out why looping works but not self.exited.wait().await
        return self.exited.wait().await;
        // loop {
        //     if let Some(result) = self.exited.try_take() {
        //         return result;
        //     }
        //     embassy_futures::yield_now().await
        // }
    }

    /// Runs a cancellable task. The task ends when either the future completes, or the task is
    /// cancelled.
    async fn run_cancellable<'a, F>(&'a self, f: impl FnOnce(&'a mut D) -> F)
    where
        F: Future<Output = R> + 'a,
    {
        self.token.reset();
        self.exited.reset();

        let resources = unsafe { self.resources.get().as_mut().unwrap() };
        let result = match select(f(resources), self.token.wait()).await {
            // The task has finished
            Either::First(result) => Ok(result),
            // The task has been aborted
            Either::Second(_) => Err(Aborted {}),
        };
        self.exited.signal(result)
    }
}

/// Controller for a task
pub struct TaskController<R, D = ()> {
    #[doc(hidden)]
    inner: Arc<Inner<R, D>>,
}

impl<R> Default for TaskController<R, ()> {
    /// Creates a new signal pair.
    fn default() -> Self {
        Self::from_resources(())
    }
}

impl<R> TaskController<R, ()> {
    /// Creates a new signal pair.
    pub fn new() -> Self {
        Self::default()
    }
}

impl<R, D> TaskController<R, D> {
    /// Creates a new signal pair.
    pub fn from_resources(resources: D) -> Self {
        Self {
            inner: Arc::new(Inner::new(resources)),
        }
    }

    /// Waits for the controlled task to exit and returns its result, without triggering a stop.
    pub async fn wait_for_result(&self) -> Result<R, Aborted> {
        self.inner.wait_for_result().await
    }

    /// Get the control token for this task
    pub fn token(&self) -> TaskControlToken<R, D> {
        // We only allow a single token that can be passed to a task.
        debug_assert_eq!(Arc::strong_count(&self.inner), 1);
        TaskControlToken {
            inner: self.inner.clone(),
        }
    }
}

impl<R, D> Drop for TaskController<R, D> {
    fn drop(&mut self) {
        if Arc::strong_count(&self.inner) > 1 {
            self.inner.token.signal(());
        }
    }
}

/// A token for a task control. This is a wrapper to run cancellable tasks using signals.
pub struct TaskControlToken<R, D = ()> {
    #[doc(hidden)]
    inner: Arc<Inner<R, D>>,
}

impl<R, D> TaskControlToken<R, D> {
    /// Runs a cancellable task. The task ends when either the future completes, or the task is
    /// cancelled.
    pub async fn run_cancellable<'a, F>(&'a mut self, f: impl FnOnce(&'a mut D) -> F)
    where
        F: Future<Output = R> + 'a,
    {
        self.inner.run_cancellable(f).await
    }
}
