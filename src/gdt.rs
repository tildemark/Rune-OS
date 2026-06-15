use x86_64::structures::gdt::{GlobalDescriptorTable, Descriptor, SegmentSelector};
use x86_64::structures::tss::TaskStateSegment;
use x86_64::VirtAddr;

pub const DOUBLE_FAULT_IST_INDEX: u16 = 0;

pub struct Selectors {
    pub code_selector: SegmentSelector,
    pub data_selector: SegmentSelector,
    pub tss_selector: SegmentSelector,
}

pub static mut GDT: GlobalDescriptorTable = GlobalDescriptorTable::new();
pub static mut SELECTORS: Selectors = Selectors {
    code_selector: SegmentSelector::new(0, x86_64::PrivilegeLevel::Ring0),
    data_selector: SegmentSelector::new(0, x86_64::PrivilegeLevel::Ring0),
    tss_selector: SegmentSelector::new(0, x86_64::PrivilegeLevel::Ring0),
};
pub static mut TSS: TaskStateSegment = TaskStateSegment::new();

pub fn init() {
    use x86_64::instructions::tables::load_tss;
    use x86_64::instructions::segmentation::{CS, DS, ES, SS, Segment};

    unsafe {
        // Set up the double fault stack in the TSS IST
        const STACK_SIZE: usize = 4096 * 5;
        static mut STACK: [u8; STACK_SIZE] = [0; STACK_SIZE];
        let stack_start = VirtAddr::from_ptr(&raw const STACK as *const u8);
        let stack_end = stack_start + STACK_SIZE;
        TSS.interrupt_stack_table[DOUBLE_FAULT_IST_INDEX as usize] = stack_end;

        // Add GDT entries
        let code_selector = GDT.add_entry(Descriptor::kernel_code_segment());
        let data_selector = GDT.add_entry(Descriptor::kernel_data_segment());
        let tss_selector = GDT.add_entry(Descriptor::tss_segment(&TSS));
        SELECTORS = Selectors { code_selector, data_selector, tss_selector };

        // Load GDT, reload CS register, load TSS
        GDT.load();
        CS::set_reg(SELECTORS.code_selector);
        load_tss(SELECTORS.tss_selector);

        // Reload data and stack segment registers to point to the new GDT data segment
        SS::set_reg(SELECTORS.data_selector);
        DS::set_reg(SELECTORS.data_selector);
        ES::set_reg(SELECTORS.data_selector);
    }
}
