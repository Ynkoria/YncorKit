use super::{MAX_WORD_LENGTH, MAX_WORDS};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

const BREAK: u32 = u32::MAX;
const MIN_COUNT: u32 = 2;

type Pair = (u32, u32);

struct Trainer {
    words: Vec<Vec<u8>>,
    symbols: Vec<u32>,
    before: Vec<usize>,
    after: Vec<usize>,
    pairs: HashMap<Pair, Vec<usize>>,
    counts: HashMap<Pair, u32>,
    queue: BinaryHeap<(u32, Reverse<Pair>)>,
}

pub fn train(texts: &[&str]) -> Vec<Vec<u8>> {
    let mut trainer = Trainer::new(texts);
    while trainer.words.len() < MAX_WORDS * 2 {
        let Some(pair) = trainer.next_pair() else {
            break;
        };
        trainer.join(pair);
    }
    trainer.words
}

impl Trainer {
    fn new(texts: &[&str]) -> Self {
        let mut symbols = vec![BREAK];
        for text in texts {
            symbols.extend(text.bytes().map(u32::from));
            symbols.push(BREAK);
        }
        let length = symbols.len();
        let mut trainer = Self {
            words: (0..=255).map(|byte| vec![byte]).collect(),
            before: (0..length).map(|slot| slot.saturating_sub(1)).collect(),
            after: (1..=length).map(|slot| slot.min(length - 1)).collect(),
            symbols,
            pairs: HashMap::new(),
            counts: HashMap::new(),
            queue: BinaryHeap::new(),
        };
        for slot in 0..length - 1 {
            trainer.add(slot);
        }
        let counts = trainer.counts.iter().map(|(pair, count)| (*count, Reverse(*pair)));
        trainer.queue = counts.collect();
        trainer
    }

    fn pair_at(&self, slot: usize) -> Option<Pair> {
        let pair = (self.symbols[slot], self.symbols[self.after[slot]]);
        (pair.0 != BREAK && pair.1 != BREAK).then_some(pair)
    }

    fn add(&mut self, slot: usize) -> Option<Pair> {
        let pair = self.pair_at(slot)?;
        self.pairs.entry(pair).or_default().push(slot);
        *self.counts.entry(pair).or_default() += 1;
        Some(pair)
    }

    fn remove(&mut self, slot: usize) {
        if let Some(count) = self.pair_at(slot).and_then(|pair| self.counts.get_mut(&pair)) {
            *count = count.saturating_sub(1);
        }
    }

    fn next_pair(&mut self) -> Option<Pair> {
        while let Some((count, Reverse(pair))) = self.queue.pop() {
            let current = self.counts.get(&pair).copied().unwrap_or_default();
            if current < MIN_COUNT || self.length(pair) > MAX_WORD_LENGTH {
                continue;
            }
            if current == count {
                return Some(pair);
            }
            self.queue.push((current, Reverse(pair)));
        }
        None
    }

    fn length(&self, pair: Pair) -> usize {
        self.words[pair.0 as usize].len() + self.words[pair.1 as usize].len()
    }

    fn join(&mut self, pair: Pair) {
        let joined = self.words.len() as u32;
        let word = [self.words[pair.0 as usize].as_slice(), &self.words[pair.1 as usize]].concat();
        self.words.push(word);
        let slots = self.pairs.remove(&pair).unwrap_or_default();
        let mut created = Vec::new();
        for slot in slots {
            if self.pair_at(slot) != Some(pair) {
                continue;
            }
            let second = self.after[slot];
            let (before, after) = (self.before[slot], self.after[second]);
            self.remove(before);
            self.remove(second);
            self.symbols[slot] = joined;
            self.symbols[second] = BREAK;
            self.after[slot] = after;
            self.before[after] = slot;
            created.extend(self.add(before));
            created.extend(self.add(slot));
        }
        self.counts.remove(&pair);
        created.sort_unstable();
        created.dedup();
        for pair in created {
            let count = self.counts.get(&pair).copied().unwrap_or_default();
            self.queue.push((count, Reverse(pair)));
        }
    }
}
