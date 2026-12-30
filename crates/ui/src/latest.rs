use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

const LONGEST_FINISH: Duration = Duration::from_secs(2);
const PAUSE: Duration = Duration::from_millis(2);

pub struct Latest<K, V>(Arc<Mutex<State<K, V>>>);

struct State<K, V> {
    waiting: Vec<(K, V)>,
    changes: u64,
    is_running: bool,
}

impl<K, V> Clone for Latest<K, V> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<K, V> Default for Latest<K, V> {
    fn default() -> Self {
        let state = State { waiting: Vec::new(), changes: 0, is_running: false };
        Self(Arc::new(Mutex::new(state)))
    }
}

impl<K: PartialEq, V> Latest<K, V> {
    fn state(&self) -> MutexGuard<'_, State<K, V>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn put(&self, key: K, value: V) -> u64 {
        let mut state = self.state();
        state.waiting.retain(|(known, _)| *known != key);
        state.waiting.push((key, value));
        state.changes += 1;
        state.changes
    }

    pub fn changes(&self) -> u64 {
        self.state().changes
    }

    pub fn is_idle(&self) -> bool {
        let state = self.state();
        state.waiting.is_empty() && !state.is_running
    }

    pub fn run(&self, work: impl Fn(&K, &V) -> bool) -> Option<bool> {
        let mut state = self.state();
        if state.is_running || state.waiting.is_empty() {
            return None;
        }
        state.is_running = true;
        let mut is_good = true;
        while !state.waiting.is_empty() {
            let (key, value) = state.waiting.remove(0);
            drop(state);
            is_good = work(&key, &value);
            state = self.state();
        }
        state.is_running = false;
        Some(is_good)
    }

    pub fn finish(&self, work: impl Fn(&K, &V) -> bool) {
        let start = Instant::now();
        while !self.is_idle() && start.elapsed() < LONGEST_FINISH {
            if self.run(&work).is_none() {
                thread::sleep(PAUSE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn only_the_latest_value_of_each_key_is_used() {
        let latest = Latest::default();
        for (key, value) in [("a", 1), ("b", 2), ("a", 3)] {
            latest.put(key, value);
        }
        let done = RefCell::new(Vec::new());
        let result = latest.run(|key, value| {
            done.borrow_mut().push((*key, *value));
            *value == 3
        });
        assert_eq!((result, latest.changes()), (Some(true), 3));
        assert_eq!(*done.borrow(), [("b", 2), ("a", 3)]);
        assert_eq!(latest.run(|_, _| true), None);
    }

    #[test]
    fn a_value_put_during_the_work_is_not_lost() {
        let latest = Latest::default();
        latest.put((), 1);
        let done = RefCell::new(Vec::new());
        latest.run(|(), value| {
            if *value == 1 {
                latest.put((), 2);
                assert_eq!(latest.run(|_, _| true), None);
            }
            done.borrow_mut().push(*value);
            true
        });
        assert_eq!(*done.borrow(), [1, 2]);
        assert!(latest.is_idle());
    }

    #[test]
    fn finishing_waits_for_the_running_work() {
        let latest = Latest::default();
        latest.put((), 1);
        let worker = latest.clone();
        let running = thread::spawn(move || {
            worker.run(|(), _| {
                thread::sleep(Duration::from_millis(60));
                true
            })
        });
        thread::sleep(Duration::from_millis(20));
        latest.finish(|_, _| true);
        assert!(latest.is_idle());
        assert_eq!(running.join().ok(), Some(Some(true)));
    }
}
