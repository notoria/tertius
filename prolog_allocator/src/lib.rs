#![no_std]

use core::alloc::{GlobalAlloc, Layout};
use core::sync::atomic::{AtomicIsize, Ordering};

pub struct Memory<A> {
    allocator: A,
    remaining: AtomicIsize,
}

impl<A> Memory<A> {
    pub const fn new(allocator: A) -> Self {
        let remaining = AtomicIsize::new(0);
        Self { allocator, remaining }
    }

    pub fn available(&self) -> isize {
        self.remaining.load(Ordering::SeqCst)
    }

    pub fn reserve(&self, size: usize) {
        assert!(size < isize::MAX as usize);
        self.remaining.fetch_add(size as isize, Ordering::SeqCst);
    }
}

unsafe impl<A: GlobalAlloc> GlobalAlloc for Memory<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { self.allocator.alloc(layout) };
        if !ptr.is_null() {
            let size = layout.size() as isize;
            self.remaining.fetch_sub(size, Ordering::SeqCst);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let size = layout.size() as isize;
        unsafe { self.allocator.dealloc(ptr, layout) };
        self.remaining.fetch_add(size, Ordering::SeqCst);
    }
}
