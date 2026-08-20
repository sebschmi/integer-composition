use std::{
    iter,
    ops::{AddAssign, SubAssign},
};

use num_traits::{One, Zero};

use crate::error::Error;

pub mod error;
#[cfg(test)]
mod tests;

/// An iterator that enumerates all the weak `k`-compositions of `n`.
///
/// This is can be used both as a borrowing iterator via its [`Self::next_borrowing`] method, or as an owning iterator via its [`Iterator`] implementation.
///
/// See [Wikipedia](https://en.wikipedia.org/wiki/Composition_(combinatorics)) for more information.
#[derive(Debug, Clone)]
pub struct WeakKCompositionIterator<N> {
    composition: Vec<N>,
    n: N,
    is_first: bool,
}

impl<N> WeakKCompositionIterator<N> {
    pub fn new(k: N, n: N) -> Result<Self, Error>
    where
        N: Zero + Ord + Clone + TryInto<usize>,
    {
        if k.is_zero() {
            return Err(Error::KIsZero);
        }
        let k_usize = k.try_into().map_err(|_| Error::KDoesntFitInUsize)?;

        Ok(WeakKCompositionIterator {
            composition: iter::once(n.clone())
                .chain(iter::repeat_with(N::zero).take(k_usize - 1))
                .collect(),
            n,
            is_first: true,
        })
    }

    pub fn next_borrowing(&mut self) -> Option<&[N]>
    where
        N: Ord + Zero + One + AddAssign + SubAssign,
    {
        if self.is_first {
            self.is_first = false;
            return Some(&self.composition);
        }

        if self.composition.last() == Some(&self.n) || self.composition.len() < 2 {
            return None;
        }

        let largest_finished_composition_suffix_index = self
            .composition
            .iter()
            .enumerate()
            .rev()
            .skip(1)
            .find_map(|(i, x)| if x != &N::zero() { Some(i + 1) } else { None })
            .expect("the last element is not n, hence there must be a non-zero element before it");
        let last_index = self.composition.len() - 1;

        self.composition
            .swap(largest_finished_composition_suffix_index, last_index);
        self.composition[largest_finished_composition_suffix_index - 1] -= N::one();
        self.composition[largest_finished_composition_suffix_index] += N::one();

        Some(&self.composition)
    }
}

/// Enumerate all the weak `k`-compositions of `n`.
///
/// See [Wikipedia](https://en.wikipedia.org/wiki/Composition_(combinatorics)) for more information.
pub fn weak_k_compositions<N: Zero + Ord + Clone + TryInto<usize>>(
    k: N,
    n: N,
) -> Result<WeakKCompositionIterator<N>, Error> {
    WeakKCompositionIterator::new(k, n)
}

/// Enumerate all the weak `n`-compositions of `n`.
///
/// See [Wikipedia](https://en.wikipedia.org/wiki/Composition_(combinatorics)) for more information.
pub fn weak_n_compositions<N: Zero + Ord + Clone + TryInto<usize>>(
    n: N,
) -> Result<WeakKCompositionIterator<N>, Error> {
    WeakKCompositionIterator::new(n.clone(), n)
}

impl<N: Ord + Zero + One + AddAssign + SubAssign + Clone> Iterator for WeakKCompositionIterator<N> {
    type Item = Vec<N>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_borrowing()
            .map(|k_composition| k_composition.to_vec())
    }
}
