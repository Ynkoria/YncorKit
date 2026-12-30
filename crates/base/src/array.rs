use std::fmt::{self, Debug, Formatter};
use std::mem::MaybeUninit;
use std::ops::{Deref, DerefMut};
use std::ptr;

pub struct ArrayVec<T, const N: usize> {
    slots: [MaybeUninit<T>; N],
    len: u8,
}

impl<T, const N: usize> ArrayVec<T, N> {
    const FITS: () = assert!(N <= u8::MAX as usize);

    pub const fn new() -> Self {
        let () = Self::FITS;
        Self { slots: [const { MaybeUninit::uninit() }; N], len: 0 }
    }

    pub fn is_full(&self) -> bool {
        self.len() == N
    }

    pub fn push(&mut self, value: T) -> Result<(), T> {
        let at = usize::from(self.len);
        match self.slots.get_mut(at) {
            Some(slot) => {
                slot.write(value);
                self.len += 1;
                Ok(())
            }
            None => Err(value),
        }
    }

    pub fn pop(&mut self) -> Option<T> {
        self.len = self.len.checked_sub(1)?;
        Some(unsafe { self.slots[usize::from(self.len)].assume_init_read() })
    }

    pub fn clear(&mut self) {
        let all: *mut [T] = &mut **self;
        self.len = 0;
        unsafe { ptr::drop_in_place(all) };
    }

    pub fn insert(&mut self, at: usize, value: T) -> Result<(), T> {
        self.push(value)?;
        self[at..].rotate_right(1);
        Ok(())
    }

    pub fn take_front(&mut self, count: usize) -> Self {
        let mut rest = std::mem::take(self).into_iter();
        let front = rest.by_ref().take(count).collect();
        *self = rest.collect();
        front
    }

    pub fn truncate(&mut self, len: usize) {
        while self.len() > len {
            self.pop();
        }
    }
}

impl<T, const N: usize> Default for ArrayVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const N: usize> Drop for ArrayVec<T, N> {
    fn drop(&mut self) {
        self.clear();
    }
}

impl<T, const N: usize> Deref for ArrayVec<T, N> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        unsafe { std::slice::from_raw_parts(self.slots.as_ptr().cast(), usize::from(self.len)) }
    }
}

impl<T, const N: usize> DerefMut for ArrayVec<T, N> {
    fn deref_mut(&mut self) -> &mut [T] {
        unsafe { std::slice::from_raw_parts_mut(self.slots.as_mut_ptr().cast(), usize::from(self.len)) }
    }
}

impl<T: Clone, const N: usize> Clone for ArrayVec<T, N> {
    fn clone(&self) -> Self {
        self.iter().cloned().collect()
    }
}

impl<T: Debug, const N: usize> Debug for ArrayVec<T, N> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<T, const N: usize> Extend<T> for ArrayVec<T, N> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, values: I) {
        for value in values {
            assert!(self.push(value).is_ok(), "more than {N} values");
        }
    }
}

impl<T, const N: usize> FromIterator<T> for ArrayVec<T, N> {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        let mut all = Self::new();
        all.extend(values);
        all
    }
}

impl<'a, T, const N: usize> IntoIterator for &'a ArrayVec<T, N> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

pub struct IntoIter<T, const N: usize> {
    values: ArrayVec<T, N>,
    next: usize,
    end: usize,
}

impl<T, const N: usize> IntoIterator for ArrayVec<T, N> {
    type Item = T;
    type IntoIter = IntoIter<T, N>;

    fn into_iter(mut self) -> IntoIter<T, N> {
        let end = self.len();
        self.len = 0;
        IntoIter { values: self, next: 0, end }
    }
}

impl<T, const N: usize> Iterator for IntoIter<T, N> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        if self.next == self.end {
            return None;
        }
        self.next += 1;
        Some(unsafe { self.values.slots[self.next - 1].assume_init_read() })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.end - self.next;
        (left, Some(left))
    }
}

impl<T, const N: usize> ExactSizeIterator for IntoIter<T, N> {}

impl<T, const N: usize> Drop for IntoIter<T, N> {
    fn drop(&mut self) {
        self.for_each(drop);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn every_value_is_dropped_once() {
        let value = Rc::new(());
        let mut all: ArrayVec<Rc<()>, 4> = (0..4).map(|_| value.clone()).collect();
        assert!(all.is_full() && all.push(value.clone()).is_err());
        assert_eq!(Rc::strong_count(&value), 5);
        assert!(all.pop().is_some());
        let copy = all.clone();
        assert_eq!(Rc::strong_count(&value), 7);
        let mut taken = all.into_iter();
        assert!(taken.next().is_some());
        assert_eq!(taken.len(), 2);
        drop(taken);
        assert_eq!(Rc::strong_count(&value), 4);
        drop(copy);
        assert_eq!(Rc::strong_count(&value), 1);
    }
}
