use aoc2026::DAYS;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counting;

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static TOTAL: AtomicUsize = AtomicUsize::new(0);
static COUNT: AtomicUsize = AtomicUsize::new(0);

fn track_alloc(size: usize) {
    let now = CURRENT.fetch_add(size, Relaxed) + size;
    PEAK.fetch_max(now, Relaxed);
    TOTAL.fetch_add(size, Relaxed);
    COUNT.fetch_add(1, Relaxed);
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        track_alloc(layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        CURRENT.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        CURRENT.fetch_sub(layout.size(), Relaxed);
        track_alloc(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

fn human(bytes: usize) -> String {
    match bytes {
        b if b >= 1 << 20 => format!("{:.2} MiB", b as f64 / (1 << 20) as f64),
        b if b >= 1 << 10 => format!("{:.2} KiB", b as f64 / (1 << 10) as f64),
        b => format!("{b} B"),
    }
}

fn main() {
    println!("{:<12} {:>12} {:>12} {:>10}", "benchmark", "peak", "total", "allocs");
    for (i, parts) in DAYS.iter().enumerate() {
        let day = i + 1;
        let contents = std::fs::read_to_string(format!("data/{day}"))
            .unwrap_or_else(|_| panic!("Failed to read data for day {day}"));
        let lines: Vec<&str> = contents.lines().collect();

        for (p, f) in parts.iter().enumerate() {
            let input = lines.clone();
            // Measure only what the day itself allocates, excluding the input.
            let base = CURRENT.load(Relaxed);
            PEAK.store(base, Relaxed);
            TOTAL.store(0, Relaxed);
            COUNT.store(0, Relaxed);

            black_box(f(black_box(input)));

            println!(
                "{:<12} {:>12} {:>12} {:>10}",
                format!("day{day}/part{}", p + 1),
                human(PEAK.load(Relaxed) - base),
                human(TOTAL.load(Relaxed)),
                COUNT.load(Relaxed)
            );
        }
    }
}
