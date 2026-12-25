// main.rs

#![no_std] // Don't link Rust standard library
#![no_main] // Disable Rust entry point (retains libc)

use core::panic::PanicInfo;

// Panic handler
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Entry point
#[unsafe(no_mangle)] // Don't mangle name on compilation
pub extern "C" fn _start() -> ! {
    loop {}
}
