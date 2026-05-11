use alloc::collections::TryReserveError;
use alloc::vec::Vec;
use core::cmp;

// trait Storage {
//     fn len(&self) -> usize;
//     fn capacity(&self) -> usize;
//     fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError>;
// }

#[derive(Debug, Clone, Default)]
pub struct Storage<T> {
    pub(crate) values: Vec<(usize, T)>,
    pub(crate) indices: Vec<usize>,
}

impl<T> Storage<T> {
    pub fn new() -> Self {
        let values = Vec::new();
        let indices = Vec::new();
        Self { values, indices }
    }

    pub fn len(&self) -> usize {
        debug_assert_eq!(self.values.len(), self.indices.len());
        cmp::max(self.values.len(), self.indices.len())
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty() && self.indices.is_empty()
    }

    pub fn capacity(&self) -> usize {
        debug_assert_eq!(self.values.capacity(), self.indices.capacity());
        cmp::min(self.values.capacity(), self.indices.capacity())
    }

    pub fn try_reserve(
        &mut self,
        additional: usize,
    ) -> Result<(), TryReserveError> {
        Ok(())
            .and(self.indices.try_reserve(additional))
            .and(self.values.try_reserve(additional))
    }

    pub fn shrink_to(&mut self, min: usize) {
        self.indices.shrink_to(min);
        self.values.shrink_to(min);
    }
}

impl<T: Clone + Ord> Storage<T> {
    pub fn mk(&mut self, value: &T) -> usize {
        match self.indices.binary_search_by_key(&value, |&i| &self.values[i].1)
        {
            Ok(i) => self.indices[i],
            Err(i) => {
                let idx = self.values.len();
                self.indices.insert(i, idx);
                self.values.push((0, value.clone()));
                idx
            }
        }
    }
}

use alloc::collections::BTreeMap;

use crate::{cell, insn};

pub type Table<T, U> = BTreeMap<T, U>;

#[derive(Clone)]
pub(crate) struct Storages {
    pub(crate) cons: Storage<Table<cell::con::Con, insn::addr::Raw>>,
    pub(crate) strs: Storage<Table<cell::con::Pi, insn::addr::Raw>>,
    pub(crate) flts: Storage<prolog::Flt>,
    pub(crate) ints: Storage<prolog::Int>,
    pub(crate) atoms: Storage<prolog::Atom>,
}

impl Storages {
    pub fn new() -> Self {
        Self {
            cons: Storage::new(),
            strs: Storage::new(),
            flts: Storage::new(),
            ints: Storage::new(),
            atoms: Storage::new(),
        }
    }
}
