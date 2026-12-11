#![no_std]
#![no_main]
mod vga_buffer;
use core::panic::PanicInfo;
/// This function will be used on panic.
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    loop {}
}

static HELLO: &[u8] = b"Hello World!";

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello World{}", "!");
    panic!("shit man");
    loop{}
}

