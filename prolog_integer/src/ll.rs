/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Traits.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub(crate) mod traits {
    #[cfg(feature = "num")]
    pub(crate) use num_integer::Integer as _;
    #[cfg(feature = "num")]
    pub(crate) use num_traits::{
        FromPrimitive, Num, One, Signed, ToPrimitive, Zero,
    };
    #[cfg(feature = "rug")]
    pub(crate) use rug::ops::Pow;
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Int.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

#[cfg(feature = "num")]
pub(crate) use num_bigint::BigInt as Int;
#[cfg(feature = "rug")]
pub(crate) use rug::Integer as Int;
