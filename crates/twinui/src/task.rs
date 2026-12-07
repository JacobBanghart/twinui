//! Work off the UI thread, and its result back on it.
//!
//! An action starts the work and returns at once; the work runs on a small pool of threads;
//! its result is applied to the screen's state on the UI thread, outside any action, as
//! another change (the view updates as after an action):
//!
//! ```ignore
//! fn refresh(&mut self) {
//!     let page = self.page;
//!     self.items.load(async move { api::page(page).await }, |feed: &mut Feed| &mut feed.items);
//! }
//! ```
//!
//! [`spawn`] is the general form: any future, and a closure that applies its output. A [`Task`]
//! cancels its work when dropped, so keeping it in the state (as [`Loadable`] does) means a
//! new request replaces the one before, whose answer never lands.
//!
//! Blocking work (SQLite, a blocking HTTP client) goes through [`blocking`]: its own thread,
//! awaited like any future.

use std::collections::VecDeque;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, Waker};

/// A screen's state, which work can update when it's done. `screen!` implements it.
pub trait Screen: Sized + 'static {
    /// Changes the screen's one model ([`Self`]'s `…Model::shared()`), telling the view.
    fn update(f: impl FnOnce(&mut Self));
}

// ── The UI thread ───────────────────────────────────────────────────────────────────────────

/// The runtime's side: asks the UI thread to call [`task_run_main`] soon (Android: a post to
/// the main Looper; iOS: the main queue).
#[uniffi::export(with_foreign)]
pub trait MainLoop: Send + Sync {
    fn wake(&self);
}

type Job = Box<dyn FnOnce() + Send>;

static MAIN: Mutex<Option<Arc<dyn MainLoop>>> = Mutex::new(None);
static QUEUE: Mutex<VecDeque<Job>> = Mutex::new(VecDeque::new());
/// A wake is on its way: later posts ride on it.
static WOKEN: AtomicBool = AtomicBool::new(false);

/// The runtime, at startup.
#[uniffi::export]
pub fn task_main_loop(main: Arc<dyn MainLoop>) {
    *MAIN.lock().unwrap_or_else(PoisonError::into_inner) = Some(main);
}

/// The runtime, on the UI thread: runs what [`on_main`] had queued when this started. What those
/// jobs post waits for the wake it asked for, so a job that keeps posting itself can't hold the UI
/// thread: frames and taps get their turn between drains.
#[uniffi::export]
pub fn task_run_main() {
    // Before taking the queue: what's posted while it runs wakes again.
    WOKEN.store(false, Ordering::SeqCst);
    assert!(!crate::__private::in_action(), "twinui::task: the UI thread's queue ran inside an action");
    let due = QUEUE.lock().unwrap_or_else(PoisonError::into_inner).len();
    for _ in 0..due {
        let next = QUEUE.lock().unwrap_or_else(PoisonError::into_inner).pop_front();
        match next {
            Some(job) => job(),
            None => break,
        }
    }
}

/// Runs `f` on the UI thread, soon: never inside an action, and never before this returns
/// (even from the UI thread). Capability answers and finished work come back this way.
pub fn on_main(f: impl FnOnce() + Send + 'static) {
    QUEUE.lock().unwrap_or_else(PoisonError::into_inner).push_back(Box::new(f));
    if !WOKEN.swap(true, Ordering::SeqCst) {
        let main = MAIN.lock().unwrap_or_else(PoisonError::into_inner).clone();
        // Without a runtime (tests), the queue waits for [`settle`].
        if let Some(main) = main {
            main.wake();
        }
    }
}

// ── Tasks ───────────────────────────────────────────────────────────────────────────────────

/// What a running task and its [`Task`] handle share.
#[derive(Default)]
struct Shared {
    cancelled: AtomicBool,
    finished: AtomicBool,
    /// The work's waker: cancelling wakes it, so the executor drops it promptly.
    waker: Mutex<Option<Waker>>,
}

impl Shared {
    fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        if let Some(waker) = self.waker.lock().unwrap_or_else(PoisonError::into_inner).take() {
            waker.wake();
        }
    }

    fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}

/// Work started by [`spawn`]. Dropping it (or [`Task::cancel`]) cancels the work: the future is
/// dropped at its next `.await`, and its result is never applied. A new one assigned over an old
/// one (`self.load = spawn(…)`) so replaces it. [`Task::detach`] lets it run on regardless.
#[must_use = "dropping a Task cancels it: keep it in the state, or detach() it"]
#[derive(Default)]
pub struct Task {
    shared: Option<Arc<Shared>>,
}

impl Task {
    /// Stops the work; its result won't be applied. Nothing if it's done already.
    pub fn cancel(&mut self) {
        if let Some(shared) = self.shared.take() {
            shared.cancel();
        }
    }

    /// Lets the work finish and its result land, with nothing to cancel it.
    pub fn detach(mut self) {
        self.shared = None;
    }

    /// Started and neither finished (its result applied) nor cancelled.
    pub fn is_running(&self) -> bool {
        self.shared.as_ref().is_some_and(|s| !s.cancelled() && !s.finished.load(Ordering::SeqCst))
    }
}

impl Drop for Task {
    fn drop(&mut self) {
        self.cancel();
    }
}

impl fmt::Debug for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Task").field("running", &self.is_running()).finish()
    }
}

/// Tasks started and not yet applied or dropped: what [`settle`] waits for.
static IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);

/// Runs `work` off the UI thread; then, on the UI thread, `apply` gets the screen's state and
/// the work's output, as an update. The result is dropped instead if the [`Task`] was dropped or
/// cancelled first.
///
/// `apply` never runs inside an action (so it can't hit update()'s re-entry panic), and never
/// before `spawn` returns, even for work that's ready at once.
pub fn spawn<S, T>(work: impl Future<Output = T> + Send + 'static, apply: impl FnOnce(&mut S, T) + Send + 'static) -> Task
where
    S: Screen,
    T: Send + 'static,
{
    // A panic in the work drops the result: there's nothing to apply.
    start(work, move |screen: &mut S, output| {
        if let Ok(output) = output {
            apply(screen, output);
        }
    })
}

/// [`spawn`], telling `apply` when the work panicked, with the panic's message.
fn start<S, T>(work: impl Future<Output = T> + Send + 'static, apply: impl FnOnce(&mut S, Result<T, String>) + Send + 'static) -> Task
where
    S: Screen,
    T: Send + 'static,
{
    let shared = Arc::new(Shared::default());
    let watched = Cancellable { work, shared: shared.clone() };
    let done = shared.clone();
    IN_FLIGHT.fetch_add(1, Ordering::SeqCst);
    executor::spawn(Box::pin(async move {
        let output = watched.await;
        on_main(move || {
            // Checked again in the update, under the state's lock: a cancel in an action
            // that ran in between wins.
            if let Some(output) = output.filter(|_| !done.cancelled()) {
                S::update(|screen| {
                    if !done.cancelled() {
                        done.finished.store(true, Ordering::SeqCst);
                        apply(screen, output);
                    }
                });
            }
            IN_FLIGHT.fetch_sub(1, Ordering::SeqCst);
        });
    }));
    Task { shared: Some(shared) }
}

/// A future that ends with None as soon as its task is cancelled, and with the panic's message
/// when the work panics.
struct Cancellable<F> {
    work: F,
    shared: Arc<Shared>,
}

impl<F: Future> Future for Cancellable<F> {
    type Output = Option<Result<F::Output, String>>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // SAFETY: `work` is never moved out of; `shared` is Unpin.
        let this = unsafe { self.get_unchecked_mut() };
        if this.shared.cancelled() {
            return Poll::Ready(None);
        }
        *this.shared.waker.lock().unwrap_or_else(PoisonError::into_inner) = Some(cx.waker().clone());
        // SAFETY: pinned along with self.
        let work = unsafe { Pin::new_unchecked(&mut this.work) };
        // A panic in the work ends it, rather than taking a pool thread with it. (The panic hook
        // logs it without crashing the app: see crate::panics.)
        match crate::panics::catching(|| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work.poll(cx)))) {
            Ok(poll) => poll.map(|output| Some(Ok(output))),
            Err(panic) => {
                log::error!("twinui::task: the work panicked; its result is dropped");
                Poll::Ready(Some(Err(crate::panics::message(panic.as_ref()))))
            }
        }
    }
}

/// Blocking work (SQLite, a blocking HTTP client, a big file) on a thread of its own, as a
/// future: the pool's threads stay free for other tasks. A panic in `f` comes out of the future,
/// as one in async work would.
pub fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> impl Future<Output = T> + Send + 'static {
    let slot: Arc<Mutex<(Option<std::thread::Result<T>>, Option<Waker>)>> = Arc::new(Mutex::new((None, None)));
    let filled = slot.clone();
    std::thread::Builder::new()
        .name("twinui-blocking".into())
        .spawn(move || {
            let value = crate::panics::catching(|| std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)));
            let waker = {
                let mut slot = filled.lock().unwrap_or_else(PoisonError::into_inner);
                slot.0 = Some(value);
                slot.1.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        })
        .expect("twinui::task: a thread for blocking work");
    std::future::poll_fn(move |cx| {
        let mut slot = slot.lock().unwrap_or_else(PoisonError::into_inner);
        match slot.0.take() {
            Some(Ok(value)) => Poll::Ready(value),
            Some(Err(panic)) => std::panic::resume_unwind(panic),
            None => {
                slot.1 = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    })
}

/// For tests (no UI thread): waits for every task started to finish, running what they queued
/// for the UI thread on this one, until there's nothing left. Panics after 10 seconds.
pub fn settle() {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        task_run_main();
        if IN_FLIGHT.load(Ordering::SeqCst) == 0 && QUEUE.lock().unwrap_or_else(PoisonError::into_inner).is_empty() {
            return;
        }
        assert!(std::time::Instant::now() < deadline, "twinui::task::settle: work still running after 10 s");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

// ── Loading, failing, loaded ────────────────────────────────────────────────────────────────

/// A value that loads: what the view shows (`value`, kept while a reload runs), whether a load
/// is running, and the last one's error. A field `items: Loadable<Vec<Item>>` reads as its value
/// in the view (`List(items)`), with `items.loading` and `items.error` beside it.
#[derive(Default)]
pub struct Loadable<T> {
    pub value: T,
    pub loading: bool,
    /// Why the last load failed, a panic in its work included; None once one succeeds.
    pub error: Option<String>,
    task: Task,
}

impl<T: Send + 'static> Loadable<T> {
    /// Starts loading (cancelling a load already running): `loading` until `work` ends, then its
    /// value, or its error beside the value there was; a panic in `work` is an error too. `field`
    /// finds this Loadable in the state.
    pub fn load<S, E>(&mut self, work: impl Future<Output = Result<T, E>> + Send + 'static, field: fn(&mut S) -> &mut Loadable<T>)
    where
        S: Screen,
        E: fmt::Display + Send + 'static,
    {
        self.loading = true;
        self.task = start(work, move |screen: &mut S, result| {
            let this = field(screen);
            this.loading = false;
            match result {
                Ok(Ok(value)) => {
                    this.value = value;
                    this.error = None;
                }
                Ok(Err(error)) => this.error = Some(error.to_string()),
                Err(panic) => this.error = Some(panic),
            }
        });
    }

    /// Stops a running load; the value stays as it was.
    pub fn cancel(&mut self) {
        self.task.cancel();
        self.loading = false;
    }
}

impl<T: fmt::Debug> fmt::Debug for Loadable<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Loadable").field("value", &self.value).field("loading", &self.loading).field("error", &self.error).finish()
    }
}

// ── The executor ────────────────────────────────────────────────────────────────────────────

type BoxFuture = Pin<Box<dyn Future<Output = ()> + Send>>;

/// Two threads polling futures, started with the first task. Futures that wait on I/O park
/// without a thread; [`blocking`] work has threads of its own.
#[cfg(not(feature = "tokio"))]
mod executor {
    use super::BoxFuture;
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Condvar, Mutex, Once, PoisonError};
    use std::task::{Context, Wake, Waker};

    const THREADS: usize = 2;

    struct Job {
        future: Mutex<Option<BoxFuture>>,
        /// On the ready queue already: another wake adds nothing.
        queued: AtomicBool,
    }

    impl Wake for Job {
        fn wake(self: Arc<Self>) {
            if !self.queued.swap(true, Ordering::SeqCst) {
                READY.0.lock().unwrap_or_else(PoisonError::into_inner).push_back(self);
                READY.1.notify_one();
            }
        }
    }

    static READY: (Mutex<VecDeque<Arc<Job>>>, Condvar) = (Mutex::new(VecDeque::new()), Condvar::new());
    static START: Once = Once::new();

    pub fn spawn(future: BoxFuture) {
        START.call_once(|| {
            for i in 0..THREADS {
                std::thread::Builder::new().name(format!("twinui-task-{i}")).spawn(run).expect("twinui::task: a pool thread");
            }
        });
        Arc::new(Job { future: Mutex::new(Some(future)), queued: AtomicBool::new(false) }).wake();
    }

    fn run() {
        loop {
            let job = {
                let mut ready = READY.0.lock().unwrap_or_else(PoisonError::into_inner);
                loop {
                    match ready.pop_front() {
                        Some(job) => break job,
                        None => ready = READY.1.wait(ready).unwrap_or_else(PoisonError::into_inner),
                    }
                }
            };
            job.queued.store(false, Ordering::SeqCst);
            let waker = Waker::from(job.clone());
            let mut slot = job.future.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(future) = slot.as_mut() {
                if future.as_mut().poll(&mut Context::from_waker(&waker)).is_ready() {
                    *slot = None;
                }
            }
        }
    }
}

/// The `tokio` feature: a two-thread tokio runtime, for libraries that need its reactor
/// (reqwest, hyper).
#[cfg(feature = "tokio")]
mod executor {
    use super::BoxFuture;
    use std::sync::OnceLock;

    pub fn spawn(future: BoxFuture) {
        static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
        let runtime = RUNTIME.get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .thread_name("twinui-task")
                .enable_all()
                .build()
                .expect("twinui::task: the tokio runtime")
        });
        runtime.spawn(future);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicI32;
    use std::time::Duration;

    /// One UI-thread queue for the process: one test at a time drains it.
    fn serial() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: Mutex<()> = Mutex::new(());
        LOCK.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[test]
    fn work_ready_at_once_still_lands_after_spawn_returns() {
        let _serial = serial();
        struct Probe;
        static VALUE: AtomicI32 = AtomicI32::new(0);
        impl Screen for Probe {
            fn update(f: impl FnOnce(&mut Self)) {
                f(&mut Probe);
            }
        }
        let task = spawn(async { 7 }, |_: &mut Probe, v| VALUE.store(v, Ordering::SeqCst));
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(VALUE.load(Ordering::SeqCst), 0, "not until the UI thread runs its queue");
        settle();
        assert_eq!(VALUE.load(Ordering::SeqCst), 7);
        assert!(!task.is_running());
    }

    /// A slow request then a fast one: detached, the slow one lands last and its stale answer
    /// stays; kept in one place (the second replacing the first), the fast one's does.
    #[test]
    fn a_replaced_task_never_lands() {
        let _serial = serial();
        struct Probe;
        static SHOWN: AtomicI32 = AtomicI32::new(0);
        impl Screen for Probe {
            fn update(f: impl FnOnce(&mut Self)) {
                f(&mut Probe);
            }
        }
        let request = |page: i32, ms: u64| blocking(move || {
            std::thread::sleep(Duration::from_millis(ms));
            page
        });
        let show = |_: &mut Probe, page: i32| SHOWN.store(page, Ordering::SeqCst);
        spawn(request(1, 80), show).detach();
        spawn(request(2, 10), show).detach();
        settle();
        assert_eq!(SHOWN.load(Ordering::SeqCst), 1, "detached: the first request's answer, which came last");

        let mut load = spawn(request(3, 80), show);
        assert!(load.is_running());
        load = spawn(request(4, 10), show);
        settle();
        assert_eq!(SHOWN.load(Ordering::SeqCst), 4, "replaced: the second request's");
        assert!(!load.is_running());
    }

    #[test]
    fn a_panic_in_the_work_ends_only_that_task() {
        let _serial = serial();
        struct Probe;
        static VALUE: AtomicI32 = AtomicI32::new(0);
        impl Screen for Probe {
            fn update(f: impl FnOnce(&mut Self)) {
                f(&mut Probe);
            }
        }
        let tasks: Vec<Task> = (0..4).map(|_| spawn(async { panic!("boom") }, |_: &mut Probe, ()| ())).collect();
        settle();
        assert!(tasks.iter().all(|t| !t.is_running()));
        // The pool still runs work.
        spawn(async { 5 }, |_: &mut Probe, v| VALUE.store(v, Ordering::SeqCst)).detach();
        settle();
        assert_eq!(VALUE.load(Ordering::SeqCst), 5);
    }

    /// A screen with one Loadable.
    mod loading {
        use super::super::*;

        #[derive(Default)]
        pub struct Feed(Loadable<i32>);

        static FEED: Mutex<Option<Feed>> = Mutex::new(None);

        impl Screen for Feed {
            fn update(f: impl FnOnce(&mut Self)) {
                f(FEED.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_default());
            }
        }

        pub fn load(work: impl Future<Output = Result<i32, String>> + Send + 'static) {
            Feed::update(|feed| feed.0.load(work, |feed: &mut Feed| &mut feed.0));
        }

        pub fn read<R>(f: impl FnOnce(&Loadable<i32>) -> R) -> R {
            let mut read = None;
            Feed::update(|feed| read = Some(f(&feed.0)));
            read.expect("update ran")
        }
    }

    #[test]
    fn a_panic_in_blocking_work_ends_the_task() {
        let _serial = serial();
        struct Probe;
        impl Screen for Probe {
            fn update(f: impl FnOnce(&mut Self)) {
                f(&mut Probe);
            }
        }
        let task = spawn(blocking(|| -> i32 { panic!("boom") }), |_: &mut Probe, _| ());
        settle();
        assert!(!task.is_running());
    }

    #[test]
    fn a_panic_in_a_load_is_its_error() {
        let _serial = serial();
        loading::load(async { panic!("the feed is gone") });
        settle();
        assert!(!loading::read(|l| l.loading), "the load is over");
        let error = loading::read(|l| l.error.clone()).expect("a panic is the load's error");
        assert!(error.contains("the feed is gone"), "{error}");

        // In blocking work too, and a load after it still lands.
        loading::load(blocking(|| panic!("the disk is gone")));
        settle();
        assert!(!loading::read(|l| l.loading));
        assert!(loading::read(|l| l.error.clone()).is_some_and(|e| e.contains("the disk is gone")));
        loading::load(async { Ok(3) });
        settle();
        assert_eq!(loading::read(|l| (l.value, l.error.clone())), (3, None));
    }

    /// A job that posts itself again (a retry loop, a poll) runs once per wake, so the UI thread
    /// gets its turn between them.
    #[test]
    fn a_job_that_reposts_itself_yields_the_ui_thread() {
        let _serial = serial();
        static RUNS: AtomicUsize = AtomicUsize::new(0);
        static STOP: AtomicBool = AtomicBool::new(false);
        fn again() {
            if RUNS.fetch_add(1, Ordering::SeqCst) < 1_000_000 && !STOP.load(Ordering::SeqCst) {
                on_main(again);
            }
        }
        on_main(again);
        task_run_main();
        assert_eq!(RUNS.load(Ordering::SeqCst), 1, "one drain, one run");
        task_run_main();
        assert_eq!(RUNS.load(Ordering::SeqCst), 2);
        STOP.store(true, Ordering::SeqCst);
        settle();
    }

    /// What's queued when a drain starts all runs, in order, and a wake stays on its way for
    /// what it posted.
    #[test]
    fn a_drain_runs_what_was_queued_and_wakes_for_the_rest() {
        let _serial = serial();
        static WAKES: AtomicUsize = AtomicUsize::new(0);
        static SEEN: Mutex<Vec<i32>> = Mutex::new(Vec::new());
        struct Counter;
        impl MainLoop for Counter {
            fn wake(&self) {
                WAKES.fetch_add(1, Ordering::SeqCst);
            }
        }
        task_main_loop(Arc::new(Counter));
        on_main(|| {
            SEEN.lock().unwrap().push(1);
            on_main(|| SEEN.lock().unwrap().push(3));
        });
        on_main(|| SEEN.lock().unwrap().push(2));
        task_run_main();
        assert_eq!(*SEEN.lock().unwrap(), [1, 2]);
        let woken = WAKES.load(Ordering::SeqCst);
        task_run_main();
        assert_eq!(*SEEN.lock().unwrap(), [1, 2, 3]);
        assert!(woken >= 2, "the first post, and the one from inside the drain: {woken}");
        *MAIN.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    #[test]
    fn a_dropped_task_never_lands() {
        let _serial = serial();
        struct Probe;
        static VALUE: AtomicI32 = AtomicI32::new(0);
        impl Screen for Probe {
            fn update(f: impl FnOnce(&mut Self)) {
                f(&mut Probe);
            }
        }
        let task = spawn(blocking(|| std::thread::sleep(Duration::from_millis(50))), |_: &mut Probe, ()| VALUE.store(1, Ordering::SeqCst));
        assert!(task.is_running());
        drop(task);
        settle();
        assert_eq!(VALUE.load(Ordering::SeqCst), 0);
    }
}
