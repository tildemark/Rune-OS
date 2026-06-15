#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

use core::panic::PanicInfo;
use bootloader::{BootInfo, entry_point};

pub mod gdt;
pub mod interrupts;
pub mod pic;

const QEMU_EXIT_PORT: u16 = 0xf4;

pub fn qemu_exit(code: u32) -> ! {
    unsafe {
        core::arch::asm!(
            "out dx, eax",
            in("dx") QEMU_EXIT_PORT,
            in("eax") code,
            options(nomem, nostack)
        );
    }
    loop {
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack));
        }
    }
}

const COM1: u16 = 0x3F8;

fn serial_write_byte(byte: u8) {
    unsafe {
        core::arch::asm!(
            "out dx, al",
            in("dx") COM1,
            in("al") byte,
            options(nomem, nostack)
        );
    }
}

pub fn serial_print(s: &[u8]) {
    for &b in s {
        serial_write_byte(b);
    }
}

entry_point!(kernel_main);

fn kernel_main(_boot_info: &'static BootInfo) -> ! {
    serial_print(b"Hello from entry_point!\n");
    qemu_exit(0x31);
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    serial_print(b"KERNEL PANIC!\n");
    qemu_exit(0x3D);
}
