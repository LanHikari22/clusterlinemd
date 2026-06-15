#![allow(dead_code)]
//! Basic constrained types
//! For example U32NZ does not allow 0 for a u32.

use crate::errors::*;

/// There is also std::num::NonZeroU32;
#[derive(Clone, Copy)]
pub struct U32Nz {
    pub data: u32,
    _private: (),
}

impl U32Nz {
    pub fn create(n: u32) -> Result<U32Nz, U32NzError> {
        if n == 0 {
            Err(U32NzError::U32NzError)
        } else {
            Ok(U32Nz {
                data: n,
                _private: (),
            })
        }
    }
}

/// Numbers 0 to m, non-inclusive.
#[derive(Debug)]
pub struct FinU32<const M: u32> {
    pub data: u32,
    _private: (),
}

impl<const M: u32> FinU32<M> {
    pub fn create(data: u32) -> Result<FinU32<M>, FinU32Error> {
        if data >= M {
            Err(FinU32Error::Fin32Error { data, m: M })
        } else {
            Ok(FinU32 { data, _private: () })
        }
    }
}

/// Numbers 1 to m, non-inclusive.
pub struct FinU32Nz<const M: u32> {
    pub data: u32,
    _private: (),
}

impl<const M: u32> FinU32Nz<M> {
    pub fn create(data: u32) -> Result<FinU32Nz<M>, FinU32NzError> {
        if data < 1 || data >= M {
            Err(FinU32NzError::Fin32NzError { data, m: M })
        } else {
            Ok(FinU32Nz { data, _private: () })
        }
    }
}

/// Numbers 1 to m, inclusive.
#[derive(Debug)]
pub struct FinU32NzInc<const M: u32> {
    pub data: u32,
    _private: (),
}

impl<const M: u32> FinU32NzInc<M> {
    pub fn create(data: u32) -> Result<FinU32NzInc<M>, FinU32NzIncError> {
        if data < 1 || data > M {
            Err(FinU32NzIncError::Fin32NzIncError { data, m: M })
        } else {
            Ok(FinU32NzInc { data, _private: () })
        }
    }
}

#[derive(Debug)]
pub enum Either<L, R> {
    Left(L),
    Right(R),
}

#[derive(Debug)]
pub struct Then<B, A> {
    pub before: B,
    pub after: A,
}

pub type Unit = ();

#[derive(Debug)]
pub struct Mark<T> {
    _phantom: std::marker::PhantomData<T>
}

impl<T> Mark<T> {
    pub fn new() -> Self {
        Mark {
            _phantom: std::marker::PhantomData,
        }
    }
}