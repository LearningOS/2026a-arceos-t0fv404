#![no_std]

use core::{ptr::NonNull};

use allocator::{AllocError, BaseAllocator, ByteAllocator, PageAllocator};

/// Early memory allocator
/// Use it before formal bytes-allocator and pages-allocator can work!
/// This is a double-end memory range:
/// - Alloc bytes forward
/// - Alloc pages backward
///
/// [ bytes-used | avail-area | pages-used ]
/// |            | -->    <-- |            |
/// start       b_pos        p_pos       end
///
/// For bytes area, 'count' records number of allocations.
/// When it goes down to ZERO, free bytes-used area.
/// For pages area, it will never be freed!
///
pub struct EarlyAllocator<const SIZE: usize> {
    start: usize,
    end: usize,
    b_pos: usize,
    p_pos: usize,
    count: usize,
}

impl<const SIZE: usize> EarlyAllocator<SIZE> {
    pub const fn new() -> Self {
        Self {
            start: 0,
            end: 0,
            b_pos: 0,
            p_pos: 0,
            count: 0,
        }
    }
}

fn align_up(addr: usize, align: usize) -> Option<usize> {
    addr.checked_add(align - 1).map(|value| value & !(align - 1))
}

fn align_down(addr: usize, align: usize) -> usize {
    addr & !(align - 1)
}

impl<const SIZE: usize> BaseAllocator for EarlyAllocator<SIZE> {
    fn init(&mut self, start: usize, size: usize) {
        let start = align_up(start, SIZE).unwrap();
        let end = align_down(start + size, SIZE);
        *self = Self { start, end, b_pos: start, p_pos: end, count: 0 }
    }

    fn add_memory(&mut self, _start: usize, _size: usize) -> allocator::AllocResult {
        Err(allocator::AllocError::InvalidParam)
    }
}

impl<const SIZE: usize> ByteAllocator for EarlyAllocator<SIZE> {
    fn alloc(
        &mut self,
        layout: core::alloc::Layout,
    ) -> allocator::AllocResult<core::ptr::NonNull<u8>> {
        let align = layout.align();
        let size = layout.size();
        let result = self.b_pos;
        let len = align_up(size, align).ok_or(allocator::AllocError::NoMemory)?;
        let next = self.b_pos.checked_add(len).ok_or(allocator::AllocError::NoMemory)?;
        if next > self.p_pos {
            return Err(allocator::AllocError::NoMemory);
        }
        self.b_pos = next;
        self.count += 1;
        NonNull::new(result as *mut u8).ok_or(allocator::AllocError::NoMemory)
    }

    fn dealloc(&mut self, pos: core::ptr::NonNull<u8>, layout: core::alloc::Layout) {
        self.count.checked_sub(1).expect("dealloc err addr");
        if self.count == 1 {
            self.b_pos == self.start;
        }

    }

    fn total_bytes(&self) -> usize {
        self.p_pos - self.start
    }

    fn used_bytes(&self) -> usize {
        self.b_pos - self.start
    }

    fn available_bytes(&self) -> usize {
        self.p_pos - self.b_pos
    }
}

impl<const SIZE: usize> PageAllocator for EarlyAllocator<SIZE> {
    const PAGE_SIZE: usize = SIZE;

    fn alloc_pages(
        &mut self,
        num_pages: usize,
        align_pow2: usize,
    ) -> allocator::AllocResult<usize> {
        if num_pages == 0 {
            return Err(allocator::AllocError::NoMemory);
        }
        let align = align_pow2.max(SIZE);
        let size = num_pages.checked_mul(SIZE).ok_or(allocator::AllocError::NoMemory)?;
        let addr = self.p_pos.checked_sub(size).ok_or(allocator::AllocError::NoMemory)?;
        let result = align_down(addr, align);
        if result < self.b_pos {
            return Err(allocator::AllocError::NoMemory);
        }
        self.p_pos = result;
        Ok(result)
    }

    fn dealloc_pages(&mut self, _pos: usize, _num_pages: usize) {}

    fn total_pages(&self) -> usize {
        (self.end - self.start) / SIZE
    }

    fn used_pages(&self) -> usize {
        (self.end - self.p_pos) / SIZE
    }

    fn available_pages(&self) -> usize {
        (self.p_pos - self.b_pos) / SIZE
    }
}