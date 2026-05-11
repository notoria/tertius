use crate::{Machine, Pa};

pub(super) fn run(mchn: &mut Machine) -> Option<Pa> {
    mchn.gc(true);
    None
}
