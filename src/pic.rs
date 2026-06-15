use pic8259::ChainedPics;
use spin::Mutex;

pub const PIC_1_OFFSET: u8 = 32;
pub const PIC_2_OFFSET: u8 = 40;

pub static PICS: Mutex<ChainedPics> = Mutex::new(unsafe {
    ChainedPics::new(PIC_1_OFFSET, PIC_2_OFFSET)
});

pub fn init() {
    unsafe {
        let mut pics = PICS.lock();
        pics.initialize();
        // Master PIC: unmask IRQ0 (timer), IRQ1 (keyboard), and IRQ2 (cascade)
        // Slave PIC: mask all interrupts (0xff)
        pics.write_masks(0xf8, 0xff);
    }
}
