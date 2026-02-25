#![no_std]
#![no_main]
#![feature(alloc_error_handler)]

// Import alloc library to use collections like Vec
extern crate alloc;

use core::panic::PanicInfo;
// use alloc::boxed::Box;

#[macro_use]
mod drivers;
mod process;
mod scheduler;

// use process::{Process, Pid};
use scheduler::{Scheduler, RoundRobinScheduler};

// Define Global Allocator (Stub for now)
// In a real system, GlobalAlloc needs to be implemented
use core::alloc::GlobalAlloc;
use core::alloc::Layout;

struct DummyAllocator;

unsafe impl GlobalAlloc for DummyAllocator {
    unsafe fn alloc(&self, _layout: Layout) -> *mut u8 {
        core::ptr::null_mut() // Just an example, real physical memory management is needed
    }
    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // do nothing
    }
}

#[global_allocator]
static ALLOCATOR: DummyAllocator = DummyAllocator;

#[alloc_error_handler]
fn alloc_error_handler(layout: Layout) -> ! {
    panic!("allocation error: {:?}", layout)
}


pub trait KernelService {
    fn init(&mut self);
    fn handle_syscall(&mut self, id: usize, args: [usize; 6]) -> isize;
}

pub trait MemoryManager {
    fn map_page(&mut self, vaddr: usize, paddr: usize, flags: usize) -> Result<(), &'static str>;
    fn unmap_page(&mut self, vaddr: usize) -> Result<(), &'static str>;
}

pub trait IpcManager {
    fn send(&mut self, sender: u64, receiver: u64, msg: &[u8]) -> Result<(), &'static str>;
    fn receive(&mut self, receiver: u64) -> Result<(u64, [u8; 256]), &'static str>;
}

// Simple Kernel Entry
#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Output to both VGA and Serial Port
    println!("Hello World{}", "!");
    serial_println!("Hello World{}", "!");
    
    println!("Rust Microkernel OS is booting...");
    serial_println!("Rust Microkernel OS is booting...");
    
    // 1. Initialize Hardware (GDT, IDT, Paging)
    // init_hardware();
    
    // 2. Initialize Memory Management (Kernel part only)
    // let mut mm = KernelMemoryManager::new();
    // mm.init();
    
    // 3. Initialize IPC System
    // let mut ipc = MicrokernelIpc::new();
    
    // 4. Initialize Scheduler
    let mut scheduler = RoundRobinScheduler::new();
    scheduler.init();
    
    println!("Scheduler initialized.");
    
    // 5. Load initial user space service (init process / fs_service)
    // Create an init process (simulation)
    // let init_process = Process::new(1, 0x1000, 0x8000, 0x10000);
    // scheduler.add_process(init_process);
    
    // 6. Enter Scheduling Loop
    loop {
        if let Some(_process) = scheduler.schedule() {
            // Switch to the next process
            // switch_context(&current_ctx, &next_ctx);
            // Just a simulation here
            // Actually execute user space code
        } else {
            // Idle Loop (HLT)
            // cpu_relax();
        }
        
        // Simulate interrupt triggering scheduling
        // The scheduler here is responsible for switching between user space processes
        // Control returns to kernel when interrupt or system call occurs
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    serial_println!("{}", info);
    loop {}
}
