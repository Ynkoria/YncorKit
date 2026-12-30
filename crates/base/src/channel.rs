pub use yncorkit_channel::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::block_on;
    use std::thread;

    #[test]
    fn keeps_order_and_ends() {
        let (sender, receiver) = unbounded();
        assert_eq!(receiver.try_recv(), Err(TryRecvError::Empty));
        (0..5).for_each(|value| assert!(sender.try_send(value).is_ok()));
        drop(sender);
        let got: Vec<i32> = std::iter::from_fn(|| receiver.try_recv().ok()).collect();
        assert_eq!(got, [0, 1, 2, 3, 4]);
        assert_eq!(block_on(receiver.recv()), Err(RecvError));
        assert_eq!(receiver.recv_blocking(), Err(RecvError));
    }

    #[test]
    fn nothing_is_lost_between_threads() {
        const EACH: u64 = 20_000;
        let (sender, receiver) = unbounded::<u64>();
        let givers: Vec<_> = (0..4)
            .map(|_| {
                let sender = sender.clone();
                thread::spawn(move || (1..=EACH).for_each(|value| assert!(sender.try_send(value).is_ok())))
            })
            .collect();
        drop(sender);
        let takers: Vec<_> = (0..4)
            .map(|number| {
                let receiver = receiver.clone();
                thread::spawn(move || {
                    let next = || if number % 2 == 0 { block_on(receiver.recv()) } else { receiver.recv_blocking() };
                    std::iter::from_fn(|| next().ok()).sum::<u64>()
                })
            })
            .collect();
        assert!(givers.into_iter().all(|giver| giver.join().is_ok()));
        let total: u64 = takers.into_iter().filter_map(|taker| taker.join().ok()).sum();
        assert_eq!(total, 4 * EACH * (EACH + 1) / 2);
    }

    #[test]
    fn a_full_channel_refuses() {
        let (sender, receiver) = bounded(1);
        assert!(sender.try_send(1).is_ok());
        assert_eq!(sender.try_send(2), Err(SendError(2)));
        assert_eq!(receiver.try_recv(), Ok(1));
        assert!(sender.try_send(3).is_ok());
    }

    #[test]
    fn a_closed_receiver_refuses() {
        let (sender, receiver) = unbounded();
        drop(receiver);
        assert_eq!(sender.try_send(3), Err(SendError(3)));
        assert!(sender.is_closed());
    }
}
