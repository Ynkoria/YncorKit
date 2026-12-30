use super::train::train;
use super::{MAX_WORDS, short_codes};
use std::cmp::Reverse;
use std::collections::HashMap;

const SAMPLE_SIZE: usize = 512 * 1024;
const ROUNDS: usize = 4;

pub struct Encoder {
    words: Vec<Vec<u8>>,
    steps: HashMap<(u32, u8), u32>,
    codes: Vec<Option<usize>>,
    short: usize,
}

impl Encoder {
    pub fn new(texts: &[&str]) -> Self {
        let sample = sample(texts);
        let mut used = [false; 256];
        texts.iter().flat_map(|text| text.bytes()).for_each(|byte| used[usize::from(byte)] = true);
        let mut words = train(&sample);
        words.retain(|word| word.len() > 1 || used[usize::from(word[0])]);
        let mut encoder = Self::with_words(words, 0);
        for _ in 0..ROUNDS {
            encoder = encoder.keep(&sample, |_, count| count > 0);
            encoder = encoder.keep(&sample, |code, count| encoder.is_useful(code, count));
        }
        encoder
    }

    fn keep(&self, sample: &[&str], wanted: impl Fn(usize, usize) -> bool) -> Self {
        let mut counts = vec![0_usize; self.words.len()];
        for text in sample {
            self.codes(text.as_bytes(), None).into_iter().for_each(|code| counts[code] += 1);
        }
        let mut ranked: Vec<_> = (0..self.words.len()).collect();
        ranked.sort_by_key(|code| (Reverse(counts[*code]), *code));
        let mut room = MAX_WORDS - self.words.iter().filter(|word| word.len() == 1).count();
        ranked.retain(|code| {
            if self.words[*code].len() == 1 {
                return true;
            }
            let keep = room > 0 && wanted(*code, counts[*code]);
            room -= usize::from(keep);
            keep
        });
        let words: Vec<_> = ranked.into_iter().map(|code| self.words[code].clone()).collect();
        let short = short_codes(words.len());
        Self::with_words(words, short)
    }

    fn is_useful(&self, code: usize, count: usize) -> bool {
        let word = &self.words[code];
        let replacement = self.codes(word, Some(code)).into_iter().map(|code| self.cost(code)).sum::<usize>();
        count * replacement.saturating_sub(self.cost(code)) > word.len() + 1
    }

    fn cost(&self, code: usize) -> usize {
        2 - usize::from(code < self.short)
    }

    fn with_words(words: Vec<Vec<u8>>, short: usize) -> Self {
        let mut steps = HashMap::new();
        let mut codes = vec![None];
        for (code, word) in words.iter().enumerate() {
            let mut node = 0;
            for byte in word {
                let next = codes.len() as u32;
                node = *steps.entry((node, *byte)).or_insert(next);
                if node == next {
                    codes.push(None);
                }
            }
            codes[node as usize] = Some(code);
        }
        Self { words, steps, codes, short }
    }

    pub fn table(&self) -> Vec<u8> {
        let mut table = (self.words.len() as u32).to_le_bytes().to_vec();
        table.extend(self.words.iter().map(|word| word.len() as u8));
        table.extend(self.words.iter().flatten());
        table
    }

    pub fn encode(&self, text: &str) -> Vec<u8> {
        let mut packed = Vec::new();
        for code in self.codes(text.as_bytes(), None) {
            if code < self.short {
                packed.push(code as u8);
            } else {
                let rest = code - self.short;
                packed.push((self.short + rest / 256) as u8);
                packed.push((rest % 256) as u8);
            }
        }
        packed
    }

    fn codes(&self, text: &[u8], except: Option<usize>) -> Vec<usize> {
        let mut best = vec![(0_usize, 0_usize, 0_usize); text.len() + 1];
        for start in (0..text.len()).rev() {
            best[start].0 = usize::MAX;
            let mut node = 0;
            for (end, byte) in (start + 1..).zip(&text[start..]) {
                let Some(next) = self.steps.get(&(node, *byte)) else {
                    break;
                };
                node = *next;
                if let Some(code) = self.codes[node as usize].filter(|code| Some(*code) != except) {
                    let cost = best[end].0.saturating_add(self.cost(code));
                    if cost <= best[start].0 {
                        best[start] = (cost, code, end);
                    }
                }
            }
        }
        let mut codes = Vec::new();
        let mut start = 0;
        while start < text.len() {
            let (_, code, end) = best[start];
            codes.push(code);
            start = end;
        }
        codes
    }
}

fn sample<'a>(texts: &[&'a str]) -> Vec<&'a str> {
    let size: usize = texts.iter().map(|text| text.len()).sum();
    let step = size.div_ceil(SAMPLE_SIZE).max(1);
    let step = if step.is_multiple_of(3) { step + 1 } else { step };
    texts.iter().step_by(step).copied().collect()
}
