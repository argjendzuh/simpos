#![no_std]
#![no_main]
use core::panic::PanicInfo;
/// This function will be used on panic.
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    loop{}
}