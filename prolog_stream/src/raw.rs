use alloc::vec::Vec;
use core::mem;
#[cfg(not(target_arch = "wasm32"))]
use std::os::fd::{AsRawFd, FromRawFd};
use std::{fs, io};

use crate::BufReader4;

#[derive(Debug)]
pub enum Stream {
    Cursor(io::Cursor<Vec<u8>>),
    File(fs::File),
    Stdin { inner: BufReader4<Stdin>, eof: bool },
    Stdout { inner: io::BufWriter<Stdout> },
    Stderr { inner: io::BufWriter<Stderr> },
}

#[derive(Debug)]
pub struct Stdin(mem::ManuallyDrop<fs::File>);

impl io::Read for Stdin {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }
}

// impl io::IsTerminal for Stdin {
//     fn is_terminal(&self) -> bool {
//         self.0.is_terminal()
//     }
// }

impl Stdin {
    pub fn is_terminal(&self) -> bool {
        use std::io::IsTerminal;

        self.0.is_terminal()
    }
}

#[derive(Debug)]
pub struct Stdout(mem::ManuallyDrop<fs::File>);

impl io::Write for Stdout {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

// impl io::IsTerminal for Stdout {
//     fn is_terminal(&self) -> bool {
//         self.0.is_terminal()
//     }
// }

#[derive(Debug)]
pub struct Stderr(mem::ManuallyDrop<fs::File>);

impl io::Write for Stderr {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

// impl io::IsTerminal for Stderr {
//     fn is_terminal(&self) -> bool {
//         self.0.is_terminal()
//     }
// }

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn stdin() -> Stdin {
    let file = unsafe { fs::File::from_raw_fd(io::stdin().as_raw_fd()) };
    Stdin(mem::ManuallyDrop::new(file))
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn stdout() -> Stdout {
    let file = unsafe { fs::File::from_raw_fd(io::stdout().as_raw_fd()) };
    Stdout(mem::ManuallyDrop::new(file))
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn stderr() -> Stderr {
    let file = unsafe { fs::File::from_raw_fd(io::stderr().as_raw_fd()) };
    Stderr(mem::ManuallyDrop::new(file))
}
