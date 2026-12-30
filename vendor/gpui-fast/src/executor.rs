// Modified by YNCOR for YncorKit.
use crate::{ActivityGuard, App, PlatformDispatcher, PlatformScheduler};
use gpui_scheduler::{Scheduler, SystemTime};
use gpui_util::TryFutureExt;
use std::{future::Future, sync::Arc, time::Duration};

pub use gpui_scheduler::{
    DedicatedBuilder, DedicatedExecutor, FallibleTask, Instant,
    LocalExecutor as SchedulerLocalExecutor, Priority, Task, Timer,
};

/// A pointer to the executor that is currently running,
/// for spawning background tasks.
#[derive(Clone)]
pub struct BackgroundExecutor {
    inner: gpui_scheduler::BackgroundExecutor,
    dispatcher: Arc<dyn PlatformDispatcher>,
}

/// A pointer to the executor that is currently running,
/// for spawning tasks on the main thread.
#[derive(Clone)]
pub struct ForegroundExecutor {
    inner: gpui_scheduler::LocalExecutor,
    dispatcher: Arc<dyn PlatformDispatcher>,
}

/// A thread-safe handle for spawning `Send` futures on the main thread.
#[derive(Clone)]
pub struct SendForegroundExecutor {
    inner: gpui_scheduler::SendLocalExecutor,
}

impl SendForegroundExecutor {
    /// Enqueues a future to run on the main thread, even when submitted from another thread.
    #[track_caller]
    pub fn spawn<R>(&self, future: impl Future<Output = R> + Send + 'static) -> Task<R>
    where
        R: Send + 'static,
    {
        self.inner.spawn(future)
    }
}

/// Extension trait for `Task<Result<T, E>>` that adds `detach_and_log_err` with an `&App` context.
///
/// This trait is automatically implemented for all `Task<Result<T, E>>` types.
pub trait TaskExt<T, E> {
    /// Run the task to completion in the background and log any errors that occur.
    fn detach_and_log_err(self, cx: &App);
}

impl<T, E> TaskExt<T, E> for Task<Result<T, E>>
where
    T: 'static,
    E: 'static + std::fmt::Display + std::fmt::Debug,
{
    #[track_caller]
    fn detach_and_log_err(self, cx: &App) {
        cx.foreground_executor()
            .spawn(self.log_err())
            .detach();
    }
}

impl AsRef<gpui_scheduler::BackgroundExecutor> for BackgroundExecutor {
    fn as_ref(&self) -> &gpui_scheduler::BackgroundExecutor {
        &self.inner
    }
}

impl From<BackgroundExecutor> for gpui_scheduler::BackgroundExecutor {
    fn from(executor: BackgroundExecutor) -> Self {
        executor.inner
    }
}

impl From<&BackgroundExecutor> for gpui_scheduler::BackgroundExecutor {
    fn from(executor: &BackgroundExecutor) -> Self {
        executor.inner.clone()
    }
}

impl BackgroundExecutor {
    #[doc(hidden)]
    #[deprecated(note = "use ForegroundExecutor::background_executor() instead")]
    pub fn new(dispatcher: Arc<dyn PlatformDispatcher>) -> Self {
        ForegroundExecutor::new(dispatcher).background_executor()
    }

    /// Configures work on a dedicated thread, or a simulated session in tests.
    pub fn dedicated(&self) -> DedicatedBuilder {
        self.inner.dedicated()
    }

    /// Starts a dedicated session shared by all tasks spawned on the returned executor.
    /// For a single task or a named thread, use [`Self::dedicated`] instead.
    #[track_caller]
    pub fn dedicated_executor(&self) -> DedicatedExecutor {
        DedicatedExecutor::new(&self.inner)
    }

    /// Clones the background executor for use with libraries that depend on `gpui_scheduler`.
    #[doc(hidden)]
    pub fn scheduler_executor(&self) -> gpui_scheduler::BackgroundExecutor {
        self.into()
    }

    /// Prevents App Nap-style throttling while the returned guard is held.
    ///
    /// This does not prevent the system from entering idle sleep.
    pub fn prevent_app_nap(&self, reason: &str) -> ActivityGuard {
        self.dispatcher.prevent_app_nap(reason)
    }

    /// Enqueues the given future to be run to completion on a background thread.
    #[track_caller]
    pub fn spawn<R>(&self, future: impl Future<Output = R> + Send + 'static) -> Task<R>
    where
        R: Send + 'static,
    {
        self.inner.spawn(Box::pin(future) as std::pin::Pin<Box<dyn Future<Output = R> + Send>>)
    }

    /// Enqueues the given future to be run to completion on a background thread with the given priority.
    ///
    /// When `Priority::RealtimeAudio` is used, the task runs on a dedicated thread with
    /// realtime scheduling priority, suitable for audio processing.
    #[track_caller]
    pub fn spawn_with_priority<R>(
        &self,
        priority: Priority,
        future: impl Future<Output = R> + Send + 'static,
    ) -> Task<R>
    where
        R: Send + 'static,
    {
        self.inner.spawn_with_priority(priority, future)
    }

    /// Returns monotonic time, using the virtual clock in tests.
    pub fn now(&self) -> Instant {
        self.inner.now()
    }

    /// Returns UTC wall-clock time, using the virtual clock in tests.
    pub fn utc_now(&self) -> SystemTime {
        self.inner.utc_now()
    }

    /// Starts a timer now. A zero duration is immediately ready.
    #[track_caller]
    pub fn timer(&self, duration: Duration) -> Timer {
        self.inner.timer(duration)
    }

    /// How many CPUs are available to the dispatcher.
    pub fn num_cpus(&self) -> usize {
        std::thread::available_parallelism().map_or(1, usize::from)
    }

    /// Whether we're on the main thread.
    pub fn is_main_thread(&self) -> bool {
        self.dispatcher.is_main_thread()
    }

    /// Whether this executor runs on the deterministic test scheduler.
    ///
    /// Available in every build. Use it, rather than `cfg(feature =
    /// "test-support")`, for behavior that must differ under tests, so that
    /// compiling `test-support` into an application doesn't change it.
    pub fn is_test(&self) -> bool {
        self.inner.is_test()
    }

    #[doc(hidden)]
    pub fn dispatcher(&self) -> &Arc<dyn PlatformDispatcher> {
        &self.dispatcher
    }
}

impl AsRef<gpui_scheduler::LocalExecutor> for ForegroundExecutor {
    fn as_ref(&self) -> &gpui_scheduler::LocalExecutor {
        &self.inner
    }
}

impl From<ForegroundExecutor> for gpui_scheduler::LocalExecutor {
    fn from(executor: ForegroundExecutor) -> Self {
        executor.inner
    }
}

impl From<&ForegroundExecutor> for gpui_scheduler::LocalExecutor {
    fn from(executor: &ForegroundExecutor) -> Self {
        executor.inner.clone()
    }
}

impl ForegroundExecutor {
    /// Returns the scheduler for this foreground session.
    fn scheduler(&self) -> &Arc<dyn Scheduler> {
        self.inner.scheduler()
    }

    /// Returns a background executor that shares this executor's scheduler and dispatcher.
    pub fn background_executor(&self) -> BackgroundExecutor {
        BackgroundExecutor {
            inner: gpui_scheduler::BackgroundExecutor::new(self.scheduler().clone()),
            dispatcher: self.dispatcher.clone(),
        }
    }

    /// Creates a thread-safe handle that submits `Send` futures to this foreground executor.
    pub fn to_send(&self) -> SendForegroundExecutor {
        SendForegroundExecutor {
            inner: self.inner.to_send(),
        }
    }

    /// Creates a new ForegroundExecutor from the given PlatformDispatcher.
    pub fn new(dispatcher: Arc<dyn PlatformDispatcher>) -> Self {

        let platform_scheduler = Arc::new(PlatformScheduler::new(dispatcher.clone()));
        Self {
            inner: platform_scheduler.foreground_executor(),
            dispatcher,
        }
    }

    /// Enqueues the given Task to run on the main thread.
    #[track_caller]
    pub fn spawn<R>(&self, future: impl Future<Output = R> + 'static) -> Task<R>
    where
        R: 'static,
    {
        self.inner.spawn(Box::pin(future) as std::pin::Pin<Box<dyn Future<Output = R>>>)
    }

    /// Enqueues the given Task to run on the main thread with the given priority.
    #[track_caller]
    pub fn spawn_with_priority<R>(
        &self,
        _priority: Priority,
        future: impl Future<Output = R> + 'static,
    ) -> Task<R>
    where
        R: 'static,
    {
        // Priority is ignored for foreground tasks - they run in order on the main thread
        self.inner.spawn(future)
    }

    /// On platforms with dedicated support, enqueues the given future to run
    /// on the main thread during platform idle time. Without a `timeout`,
    /// polls may be deferred indefinitely while the platform stays busy;
    /// with one, a poll still waiting after that long runs as ordinary main-thread work.
    /// Each poll occupies part of one idle slice, so long synchronous stretches
    /// should bound themselves against [`Self::idle_time_remaining`] and yield.
    ///
    /// On platforms without dedicated support, schedules the given future to run
    /// with a low priority, ignoring `timeout`.
    #[track_caller]
    pub fn spawn_when_idle<R>(
        &self,
        timeout: Option<Duration>,
        future: impl Future<Output = R> + 'static,
    ) -> Task<R>
    where
        R: 'static,
    {
        let dispatcher = self.dispatcher.clone();
        self.inner
            .spawn_with_dispatch(Box::pin(future) as std::pin::Pin<Box<dyn Future<Output = R>>>, move |runnable| {
                dispatcher.dispatch_on_main_thread_when_idle(runnable, timeout);
            })
    }

    /// The time remaining in the current idle slice, when called from a task
    /// spawned via [`Self::spawn_when_idle`] on a platform that meters idle
    /// time. `None` when idle time is unmetered (or the caller is not inside
    /// an idle slice); work that must bound itself should then fall back to a
    /// budget of its own.
    pub fn idle_time_remaining(&self) -> Option<Duration> {
        self.dispatcher.idle_time_remaining()
    }

    /// Block the current thread until the given future resolves.
    /// Consider using `block_with_timeout` instead.
    pub fn block_on<R>(&self, future: impl Future<Output = R>) -> R {
        self.inner.block_on(future)
    }

    /// Block the current thread until the given future resolves or the timeout elapses.
    pub fn block_with_timeout<R, Fut: Future<Output = R>>(
        &self,
        duration: Duration,
        future: Fut,
    ) -> Result<R, impl Future<Output = R> + use<R, Fut>> {
        self.inner.block_with_timeout(duration, future)
    }

    #[doc(hidden)]
    pub fn dispatcher(&self) -> &Arc<dyn PlatformDispatcher> {
        &self.dispatcher
    }

    /// Clones the local executor for this foreground session.
    #[doc(hidden)]
    pub fn scheduler_executor(&self) -> SchedulerLocalExecutor {
        self.into()
    }
}

