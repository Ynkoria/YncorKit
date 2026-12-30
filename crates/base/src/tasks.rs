use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Instant;

pub type LocalTask<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

struct Signal {
    thread: Thread,
    raised: AtomicBool,
}

impl Wake for Signal {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        if !self.raised.swap(true, Ordering::Release) {
            self.thread.unpark();
        }
    }
}

pub struct Bell(Arc<Signal>);

impl Default for Bell {
    fn default() -> Self {
        Self(Arc::new(Signal { thread: thread::current(), raised: AtomicBool::new(false) }))
    }
}

impl Bell {
    pub fn waker(&self) -> Waker {
        self.0.clone().into()
    }

    pub fn wait(&self) {
        while !self.0.raised.swap(false, Ordering::Acquire) {
            thread::park();
        }
    }

    pub fn wait_until(&self, end: Instant) -> bool {
        while !self.0.raised.swap(false, Ordering::Acquire) {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            thread::park_timeout(left);
        }
        true
    }
}

pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let bell = Bell::default();
    let waker = bell.waker();
    let mut cx = Context::from_waker(&waker);
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return output;
        }
        bell.wait();
    }
}

pub async fn all_of<'a>(tasks: Vec<LocalTask<'a, ()>>) {
    let mut left = tasks;
    std::future::poll_fn(move |cx| {
        left.retain_mut(|task| task.as_mut().poll(cx).is_pending());
        if left.is_empty() { Poll::Ready(()) } else { Poll::Pending }
    })
    .await;
}

pub async fn until<T>(work: impl Future<Output = T>, stop: impl Future<Output = ()>) -> Option<T> {
    let mut work = pin!(work);
    let mut stop = pin!(stop);
    std::future::poll_fn(|cx| {
        if let Poll::Ready(output) = work.as_mut().poll(cx) {
            return Poll::Ready(Some(output));
        }
        stop.as_mut().poll(cx).map(|()| None)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oneshot;
    use std::time::Duration;

    #[test]
    fn waits_for_every_task() {
        let (sender, receiver) = oneshot::channel::<()>();
        let other = thread::spawn(move || {
            thread::sleep(Duration::from_millis(5));
            sender.send(())
        });
        let tasks: Vec<LocalTask<()>> = vec![
            Box::pin(async {}),
            Box::pin(async move {
                let _ = receiver.await;
            }),
        ];
        block_on(all_of(tasks));
        assert!(other.join().is_ok());
    }

    #[test]
    fn stops_when_told() {
        assert_eq!(block_on(until(std::future::pending::<u8>(), async {})), None);
        assert_eq!(block_on(until(async { 4 }, std::future::pending())), Some(4));
    }

    #[test]
    fn the_bell_has_an_end() {
        let bell = Bell::default();
        assert!(!bell.wait_until(Instant::now() + Duration::from_millis(2)));
        bell.waker().wake();
        assert!(bell.wait_until(Instant::now()));
    }
}
