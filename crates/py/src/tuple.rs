//! An immutable, reference-counted array behind one thin pointer, so that a
//! `Val` stays at 16 bytes and a tuple costs one allocation.

use crate::Val;
use std::alloc::{Layout, alloc, dealloc, handle_alloc_error};
use std::cell::Cell;
use std::marker::PhantomData;
use std::ops::Deref;
use std::ptr::NonNull;

#[repr(C)]
struct Header {
    count: Cell<usize>,
    len: usize,
}

pub struct Tuple(NonNull<Header>, PhantomData<Val>);

const OFFSET: usize = {
    let (size, align) = (size_of::<Header>(), align_of::<Val>());
    size.div_ceil(align) * align
};

fn layout(len: usize) -> Layout {
    let size = len.checked_mul(size_of::<Val>()).and_then(|n| n.checked_add(OFFSET)).expect("tuple too large");
    Layout::from_size_align(size, align_of::<Val>().max(align_of::<Header>())).expect("tuple too large")
}

impl Tuple {
    pub fn from_iter_exact(len: usize, mut items: impl FnMut() -> Val) -> Tuple {
        let layout = layout(len);
        // SAFETY: the layout is never empty. The length grows with the items
        // written, so a panic in `items` leaks but never drops garbage.
        unsafe {
            let raw = alloc(layout) as *mut Header;
            let Some(head) = NonNull::new(raw) else { handle_alloc_error(layout) };
            raw.write(Header { count: Cell::new(1), len });
            let first = (raw as *mut u8).add(OFFSET) as *mut Val;
            for i in 0..len {
                first.add(i).write(items());
            }
            Tuple(head, PhantomData)
        }
    }

    pub fn ptr_eq(&self, other: &Tuple) -> bool {
        self.0 == other.0
    }

    pub fn address(&self) -> usize {
        self.0.as_ptr() as usize
    }
}

impl From<Vec<Val>> for Tuple {
    fn from(items: Vec<Val>) -> Tuple {
        let (len, mut items) = (items.len(), items.into_iter());
        Tuple::from_iter_exact(len, || items.next().expect("the length was counted"))
    }
}

impl<const N: usize> From<[Val; N]> for Tuple {
    fn from(items: [Val; N]) -> Tuple {
        let mut items = items.into_iter();
        Tuple::from_iter_exact(N, || items.next().expect("the length was counted"))
    }
}

impl From<&[Val]> for Tuple {
    fn from(items: &[Val]) -> Tuple {
        let mut iter = items.iter();
        Tuple::from_iter_exact(items.len(), || iter.next().expect("the length was counted").clone())
    }
}

impl Deref for Tuple {
    type Target = [Val];
    #[inline(always)]
    fn deref(&self) -> &[Val] {
        // SAFETY: the header and `len` items were written at construction.
        unsafe {
            let first = (self.0.as_ptr() as *const u8).add(OFFSET) as *const Val;
            std::slice::from_raw_parts(first, self.0.as_ref().len)
        }
    }
}

impl Clone for Tuple {
    #[inline(always)]
    fn clone(&self) -> Tuple {
        // SAFETY: the header lives as long as any handle.
        let count = unsafe { &self.0.as_ref().count };
        count.set(count.get() + 1);
        Tuple(self.0, PhantomData)
    }
}

impl Drop for Tuple {
    #[inline(always)]
    fn drop(&mut self) {
        // SAFETY: the last handle drops the items and frees the allocation.
        unsafe {
            let count = &self.0.as_ref().count;
            let left = count.get() - 1;
            count.set(left);
            if left == 0 {
                self.free();
            }
        }
    }
}

impl Tuple {
    #[cold]
    #[inline(never)]
    unsafe fn free(&mut self) {
        unsafe {
            let len = self.0.as_ref().len;
            let first = (self.0.as_ptr() as *mut u8).add(OFFSET) as *mut Val;
            std::ptr::drop_in_place(std::ptr::slice_from_raw_parts_mut(first, len));
            dealloc(self.0.as_ptr() as *mut u8, layout(len));
        }
    }
}
