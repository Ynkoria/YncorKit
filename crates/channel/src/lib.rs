use std::collections::VecDeque;
use std::fmt::{self, Debug, Display, Formatter};
use std::future::{Future, Ready, ready};
use std::pin::Pin;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Waker};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SendError<T>(pub T);

pub type TrySendError<T> = SendError<T>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecvError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TryRecvError {
    Empty,
    Closed,
}

struct State<T> {
    queue: VecDeque<T>,
    waiting: Vec<(u64, Waker)>,
    next_id: u64,
    senders: usize,
    receivers: usize,
    closed: bool,
    room: usize,
}

struct Shared<T> {
    state: Mutex<State<T>>,
    arrived: Condvar,
}

pub struct Sender<T>(Arc<Shared<T>>);

pub struct Receiver<T>(Arc<Shared<T>>);

pub struct Recv<'a, T> {
    from: &'a Shared<T>,
    id: Option<u64>,
}

pub fn unbounded<T>() -> (Sender<T>, Receiver<T>) {
    bounded(usize::MAX)
}

pub fn bounded<T>(room: usize) -> (Sender<T>, Receiver<T>) {
    let state = State {
        queue: VecDeque::new(),
        waiting: Vec::new(),
        next_id: 0,
        senders: 1,
        receivers: 1,
        closed: false,
        room,
    };
    let shared = Arc::new(Shared { state: Mutex::new(state), arrived: Condvar::new() });
    (Sender(shared.clone()), Receiver(shared))
}

impl<T> Shared<T> {
    fn state(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wake(&self, mut state: MutexGuard<'_, State<T>>) {
        let waiting = std::mem::take(&mut state.waiting);
        drop(state);
        self.arrived.notify_all();
        waiting.into_iter().for_each(|(_, waker)| waker.wake());
    }

    fn close(&self) {
        let mut state = self.state();
        state.closed = true;
        self.wake(state);
    }
}

impl<T> State<T> {
    fn take(&mut self) -> Result<T, TryRecvError> {
        match self.queue.pop_front() {
            Some(value) => Ok(value),
            None if self.closed => Err(TryRecvError::Closed),
            None => Err(TryRecvError::Empty),
        }
    }
}

impl<T> Sender<T> {
    pub fn try_send(&self, value: T) -> Result<(), SendError<T>> {
        let mut state = self.0.state();
        if state.closed || state.queue.len() >= state.room {
            return Err(SendError(value));
        }
        state.queue.push_back(value);
        self.0.wake(state);
        Ok(())
    }

    pub fn send(&self, value: T) -> Ready<Result<(), SendError<T>>> {
        ready(self.try_send(value))
    }

    pub fn send_blocking(&self, value: T) -> Result<(), SendError<T>> {
        self.try_send(value)
    }

    pub fn is_closed(&self) -> bool {
        self.0.state().closed
    }
}

impl<T> Receiver<T> {
    pub fn try_recv(&self) -> Result<T, TryRecvError> {
        self.0.state().take()
    }

    pub fn recv(&self) -> Recv<'_, T> {
        Recv { from: &self.0, id: None }
    }

    pub fn recv_blocking(&self) -> Result<T, RecvError> {
        let mut state = self.0.state();
        loop {
            match state.take() {
                Ok(value) => return Ok(value),
                Err(TryRecvError::Closed) => return Err(RecvError),
                Err(TryRecvError::Empty) => {
                    state = self.0.arrived.wait(state).unwrap_or_else(PoisonError::into_inner);
                }
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.state().queue.is_empty()
    }
}

impl<T> Future for Recv<'_, T> {
    type Output = Result<T, RecvError>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let from = self.from;
        let mut state = from.state();
        match state.take() {
            Ok(value) => return Poll::Ready(Ok(value)),
            Err(TryRecvError::Closed) => return Poll::Ready(Err(RecvError)),
            Err(TryRecvError::Empty) => {}
        }
        let id = *self.id.get_or_insert_with(|| {
            state.next_id += 1;
            state.next_id
        });
        match state.waiting.iter_mut().find(|(known, _)| *known == id) {
            Some((_, waker)) => waker.clone_from(cx.waker()),
            None => state.waiting.push((id, cx.waker().clone())),
        }
        Poll::Pending
    }
}

impl<T> Drop for Recv<'_, T> {
    fn drop(&mut self) {
        if let Some(id) = self.id {
            self.from.state().waiting.retain(|(known, _)| *known != id);
        }
    }
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        self.0.state().senders += 1;
        Self(self.0.clone())
    }
}

impl<T> Clone for Receiver<T> {
    fn clone(&self) -> Self {
        self.0.state().receivers += 1;
        Self(self.0.clone())
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        let mut state = self.0.state();
        state.senders -= 1;
        let last = state.senders == 0;
        drop(state);
        if last {
            self.0.close();
        }
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        let mut state = self.0.state();
        state.receivers -= 1;
        let left = (state.receivers == 0).then(|| {
            state.closed = true;
            std::mem::take(&mut state.queue)
        });
        drop(state);
        drop(left);
    }
}

impl<T> Debug for SendError<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("SendError")
    }
}

impl<T> Display for SendError<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("the channel is full or closed")
    }
}

impl<T> std::error::Error for SendError<T> {}

impl Display for RecvError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("the channel is empty and closed")
    }
}

impl std::error::Error for RecvError {}
