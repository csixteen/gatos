//! The objective of this utility is to count allocator and callback calls when running in `release`
//! mode. I already knew that `gatos` was bad, I just wanted to know how much it was. This utility
//! puts a face to the name:
//!
//! ```text
//! combinations, 1820 outputs
//!   using gatos: 19879 allocations, 807 reallocations
//!   using native:  1822 allocations,   9 reallocations
//!   using native2:  6019 allocations, 1819 reallocations
//! traverse success
//!   gatos     1 allocations,  10 reallocations, 4096 callback calls
//!   native     0 allocations,   0 reallocations, 4096 callback calls
//! traverse first error
//!   gatos     0 allocations,   0 reallocations, 8192 callback calls
//!   native     0 allocations,   0 reallocations, 1 callback calls
//! ```
//!
//! Bottom line is that there is lots of room to improve!!
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    hint::black_box,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

use gatos_bench::{
    ITEMS, PICK, checked_double, combinations_gatos, combinations_native, combinations2_native,
    traverse_gatos, traverse_input, traverse_native,
};

static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static REALLOCS: AtomicUsize = AtomicUsize::new(0);

struct CountAllocator;

#[global_allocator]
static ALLOCATOR: CountAllocator = CountAllocator;

unsafe impl GlobalAlloc for CountAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe {
            System.dealloc(ptr, layout);
        }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        REALLOCS.fetch_add(1, Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

fn measure<T>(f: impl FnOnce() -> T) -> (T, usize, usize) {
    let (a, r) = (ALLOCS.load(Relaxed), REALLOCS.load(Relaxed));
    let val = black_box(f());
    (val, ALLOCS.load(Relaxed) - a, REALLOCS.load(Relaxed) - r)
}

fn main() {
    let (val_gatos, a, r) = measure(|| combinations_gatos(black_box(PICK), black_box(&ITEMS)));
    let (_val_native, na, nr) = measure(|| combinations_native(black_box(PICK), black_box(&ITEMS)));
    let (_val_native2, nna, nnr) =
        measure(|| combinations2_native(black_box(PICK), black_box(&ITEMS)));

    println!("combinations, {} outputs", val_gatos.len());
    println!("  using gatos: {a:>5} allocations, {r:>3} reallocations");
    println!("  using native: {na:>5} allocations, {nr:>3} reallocations");
    println!("  using native2: {nna:>5} allocations, {nnr:>3} reallocations");

    let calls = Cell::new(0);
    let check = |value| {
        calls.set(calls.get() + 1);
        checked_double(value)
    };

    for (name, fail_fast) in [("traverse success", false), ("traverse first error", true)] {
        let gatos_input = traverse_input(fail_fast);
        let native_input = gatos_input.clone();

        let (_gatos_traverse, a, r) = measure(|| traverse_gatos(black_box(gatos_input), check));
        let gatos_calls = calls.replace(0);
        let (_native_traverse, na, nr) =
            measure(|| traverse_native(black_box(native_input), check));
        let native_calls = calls.get();

        println!("{name}");
        println!("  gatos {a:>5} allocations, {r:>3} reallocations, {gatos_calls} callback calls");
        println!(
            "  native {na:>5} allocations, {nr:>3} reallocations, {native_calls} callback calls"
        );
    }
}
