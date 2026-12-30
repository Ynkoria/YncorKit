use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::future::poll_fn;
use std::task::{Poll, Waker};

#[derive(Default)]
pub struct Turns {
    taken: Cell<bool>,
    waiting: RefCell<VecDeque<Waker>>,
}

pub struct Turn<'a>(&'a Turns);

impl Turns {
    pub async fn take(&self) -> Turn<'_> {
        poll_fn(|cx| {
            if self.taken.replace(true) {
                self.waiting.borrow_mut().push_back(cx.waker().clone());
                return Poll::Pending;
            }
            Poll::Ready(())
        })
        .await;
        Turn(self)
    }
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.0.taken.set(false);
        let waiting = self.0.waiting.take();
        waiting.into_iter().for_each(Waker::wake);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::{LocalTask, all_of, block_on};
    use std::rc::Rc;

    #[test]
    fn one_at_a_time() {
        let turns = Rc::new(Turns::default());
        let inside = Rc::new(Cell::new(0));
        let tasks = (0..6)
            .map(|_| {
                let (turns, inside) = (turns.clone(), inside.clone());
                Box::pin(async move {
                    let _turn = turns.take().await;
                    assert_eq!(inside.replace(1), 0);
                    let mut again = true;
                    poll_fn(|cx| {
                        cx.waker().wake_by_ref();
                        if std::mem::take(&mut again) { Poll::Pending } else { Poll::Ready(()) }
                    })
                    .await;
                    inside.set(0);
                }) as LocalTask<()>
            })
            .collect();
        block_on(all_of(tasks));
    }
}
