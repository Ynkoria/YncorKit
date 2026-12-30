use crate::locks::Mutex;
use std::fmt::{self, Display, Formatter};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Canceled;

impl Display for Canceled {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("the sender is gone")
    }
}

impl std::error::Error for Canceled {}

struct Shared<T> {
    value: Option<T>,
    sender_gone: bool,
    receiver_gone: bool,
    receiver: Option<Waker>,
    sender: Option<Waker>,
}

pub struct Sender<T>(Arc<Mutex<Shared<T>>>);

pub struct Receiver<T>(Arc<Mutex<Shared<T>>>);

pub struct Cancellation<'a, T>(&'a Sender<T>);

pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let shared = Shared { value: None, sender_gone: false, receiver_gone: false, receiver: None, sender: None };
    let shared = Arc::new(Mutex::new(shared));
    (Sender(shared.clone()), Receiver(shared))
}

impl<T> Sender<T> {
    pub fn send(self, value: T) -> Result<(), T> {
        let mut shared = self.0.lock();
        if shared.receiver_gone {
            return Err(value);
        }
        shared.value = Some(value);
        Ok(())
    }

    pub fn is_canceled(&self) -> bool {
        self.0.lock().receiver_gone
    }

    pub fn cancellation(&mut self) -> Cancellation<'_, T> {
        Cancellation(self)
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        let mut shared = self.0.lock();
        shared.sender_gone = true;
        let waiting = shared.receiver.take();
        drop(shared);
        if let Some(waker) = waiting {
            waker.wake();
        }
    }
}

impl<T> Future for Cancellation<'_, T> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut shared = self.0.0.lock();
        if shared.receiver_gone {
            return Poll::Ready(());
        }
        shared.sender = Some(cx.waker().clone());
        Poll::Pending
    }
}

impl<T> Receiver<T> {
    pub fn try_recv(&mut self) -> Result<Option<T>, Canceled> {
        let mut shared = self.0.lock();
        match shared.value.take() {
            Some(value) => Ok(Some(value)),
            None if shared.sender_gone => Err(Canceled),
            None => Ok(None),
        }
    }
}

impl<T> Future for Receiver<T> {
    type Output = Result<T, Canceled>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut shared = self.0.lock();
        if let Some(value) = shared.value.take() {
            return Poll::Ready(Ok(value));
        }
        if shared.sender_gone {
            return Poll::Ready(Err(Canceled));
        }
        shared.receiver = Some(cx.waker().clone());
        Poll::Pending
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        let mut shared = self.0.lock();
        shared.receiver_gone = true;
        let left = shared.value.take();
        let waiting = shared.sender.take();
        drop(shared);
        drop(left);
        if let Some(waker) = waiting {
            waker.wake();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::block_on;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn delivers_across_threads() {
        let (sender, receiver) = channel();
        let other = thread::spawn(move || {
            thread::sleep(Duration::from_millis(5));
            sender.send(7)
        });
        assert_eq!(block_on(receiver), Ok(7));
        assert!(other.join().is_ok_and(|sent| sent.is_ok()));
    }

    #[test]
    fn a_dropped_side_is_noticed() {
        let (sender, receiver) = channel::<u8>();
        drop(sender);
        assert_eq!(block_on(receiver), Err(Canceled));
        let (mut sender, receiver) = channel::<u8>();
        let other = thread::spawn(move || {
            thread::sleep(Duration::from_millis(5));
            drop(receiver);
        });
        block_on(sender.cancellation());
        assert!(sender.is_canceled());
        assert_eq!(sender.send(1), Err(1));
        assert!(other.join().is_ok());
    }
}
