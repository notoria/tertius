// #[cfg(any(target_os = "linux", target_os = "windows"))]
// core::arch::global_asm!(include_str!("desc.s"));
// core::arch::global_asm!(concat!(
//     include_str!("desc.s"),
//     include_str!("table.s"),
// ));

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
compile_error!(
    "unsupported target OS for x86-64 interpreter; \
     you may want to disable the 'native' feature"
);
#[cfg(not(target_arch = "x86_64"))]
compile_error!(
    "unsupported target ARCH, only a x86-64 interpreter is available; \
     you may want to disable the 'native' feature"
);
#[cfg(feature = "cell32")]
compile_error!(
    "unsupported feature `cell32`; \
     you may want to disable the 'native' feature"
);

pub mod decl;
pub mod desc;

pub use decl::*;
