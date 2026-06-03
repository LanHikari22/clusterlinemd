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
pub struct FinU32<const m: u32> {
    pub data: u32,
    _private: (),
}

impl<const m: u32> FinU32<m> {
    pub fn create(data: u32) -> Result<FinU32<m>, FinU32Error> {
        if data >= m {
            Err(FinU32Error::Fin32Error { data, m })
        } else {
            Ok(FinU32 { data, _private: () })
        }
    }
}

/// Numbers 1 to m, non-inclusive.
pub struct FinU32Nz<const m: u32> {
    pub data: u32,
    _private: (),
}

impl<const m: u32> FinU32Nz<m> {
    pub fn create(data: u32) -> Result<FinU32Nz<m>, FinU32NzError> {
        if data < 1 || data >= m {
            Err(FinU32NzError::Fin32NzError { data, m })
        } else {
            Ok(FinU32Nz { data, _private: () })
        }
    }
}

/// Numbers 1 to m, inclusive.
pub struct FinU32NzInc<const m: u32> {
    pub data: u32,
    _private: (),
}

impl<const m: u32> FinU32NzInc<m> {
    pub fn create(data: u32) -> Result<FinU32NzInc<m>, FinU32NzIncError> {
        if data < 1 || data > m {
            Err(FinU32NzIncError::Fin32NzIncError { data, m })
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

pub type Unit = ();