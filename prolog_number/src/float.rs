use core::fmt::{self, Debug, Display};
use core::ops::Neg;
use core::ops::{Add, Div, Mul, Rem, Sub};
use core::ops::{AddAssign, DivAssign, MulAssign, RemAssign, SubAssign};

use crate::ll;

#[repr(transparent)]
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Flt(pub(crate) ll::Flt);

impl Debug for Flt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl Display for Flt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let flt = if *self.0 != 0.0 { *self.0 } else { 0.0 };
        let mut formatter = ryu::Buffer::new();
        debug_assert!(flt.is_finite());
        let s = formatter.format_finite(flt);
        match s.find('.') {
            Some(_) => write!(f, "{}", s),
            None => match s.find('e') {
                Some(i) => {
                    let (s0, s1) = s.split_at(i);
                    write!(f, "{}.0{}", s0, s1)
                }
                None => write!(f, "{}.0", s),
            },
        }
    }
}

// impl<T: Into<ll::Flt>> From<T> for Flt {
//     fn from(f: T) -> Flt {
//         Flt(f.into())
//     }
// }

impl TryFrom<f64> for Flt {
    type Error = f64;
    fn try_from(f: f64) -> Result<Flt, Self::Error> {
        if !f.is_nan() { Ok(Flt(f.into())) } else { Err(f) }
    }
}

impl Flt {
    #[inline]
    pub fn to_f64(&self) -> Option<f64> {
        Some(*self.0)
    }
}

impl Neg for Flt {
    type Output = Flt;

    fn neg(self) -> Self::Output {
        Flt(ll::Flt::from(-self.0))
    }
}

impl Neg for &Flt {
    type Output = Flt;

    fn neg(self) -> Self::Output {
        Flt(ll::Flt::from(-self.0))
    }
}

// Not the best handling of NaN but good enough.
//*
impl_trait_method_op_out_val_val!(Flt, Add, add, +, Flt, Flt, Flt);
impl_trait_method_op_out_ref_val!(Flt, Add, add, +, Flt, Flt, Flt);
impl_trait_method_op_out_val_ref!(Flt, Add, add, +, Flt, Flt, Flt);

impl_trait_method_op_val_val!(AddAssign, add_assign, +=, Flt, Flt);
impl_trait_method_op_ref_val!(AddAssign, add_assign, +=, Flt, Flt);

impl_trait_method_op_out_val_val!(Flt, Sub, sub, -, Flt, Flt, Flt);
impl_trait_method_op_out_ref_val!(Flt, Sub, sub, -, Flt, Flt, Flt);
impl_trait_method_op_out_val_ref!(Flt, Sub, sub, -, Flt, Flt, Flt);

impl_trait_method_op_val_val!(SubAssign, sub_assign, -=, Flt, Flt);
impl_trait_method_op_ref_val!(SubAssign, sub_assign, -=, Flt, Flt);

impl_trait_method_op_out_val_val!(Flt, Mul, mul, *, Flt, Flt, Flt);
impl_trait_method_op_out_ref_val!(Flt, Mul, mul, *, Flt, Flt, Flt);
impl_trait_method_op_out_val_ref!(Flt, Mul, mul, *, Flt, Flt, Flt);

impl_trait_method_op_val_val!(MulAssign, mul_assign, *=, Flt, Flt);
impl_trait_method_op_ref_val!(MulAssign, mul_assign, *=, Flt, Flt);

impl_trait_method_op_out_val_val!(Flt, Div, div, /, Flt, Flt, Flt);
impl_trait_method_op_out_ref_val!(Flt, Div, div, /, Flt, Flt, Flt);
impl_trait_method_op_out_val_ref!(Flt, Div, div, /, Flt, Flt, Flt);

impl_trait_method_op_val_val!(DivAssign, div_assign, /=, Flt, Flt);
impl_trait_method_op_ref_val!(DivAssign, div_assign, /=, Flt, Flt);

impl_trait_method_op_out_val_val!(Flt, Rem, rem, %, Flt, Flt, Flt);
impl_trait_method_op_out_ref_val!(Flt, Rem, rem, %, Flt, Flt, Flt);
impl_trait_method_op_out_val_ref!(Flt, Rem, rem, %, Flt, Flt, Flt);

impl_trait_method_op_val_val!(RemAssign, rem_assign, %=, Flt, Flt);
impl_trait_method_op_ref_val!(RemAssign, rem_assign, %=, Flt, Flt);
// */
