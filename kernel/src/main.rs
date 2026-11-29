#![no_std]
#![no_main]

extern crate alloc;

#[macro_use]
mod console;
mod fs;
mod keyboard;
mod shell;

use bootloader_api::{config::Mapping, entry_point, info::MemoryRegionKind, BootInfo, BootloaderConfig};
use core::panic::PanicInfo;
use linked_list_allocator::LockedHeap;

#[global_allocator]
pub static ALLOCATOR: LockedHeap = LockedHeap::empty();

pub static BOOTLOADER_CONFIG: BootloaderConfig = {
    let mut c = BootloaderConfig::new_default();
    c.mappings.physical_memory = Some(Mapping::Dynamic);
    c
};
entry_point!(kernel_main, config = &BOOTLOADER_CONFIG);

const HEAP_SIZE: u64 = 128 * 1024 * 1024;

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    // 1) Heap: en buyuk bos RAM bolgesini kullan
    let off = *boot_info
        .physical_memory_offset
        .as_ref()
        .expect("physical memory offset yok");
    let region = boot_info
        .memory_regions
        .iter()
        .filter(|r| r.kind == MemoryRegionKind::Usable)
        .max_by_key(|r| r.end - r.start)
        .expect("kullanilabilir RAM yok");
    let size = core::cmp::min(HEAP_SIZE, region.end - region.start);
    unsafe {
        ALLOCATOR.lock().init((off + region.start) as *mut u8, size as usize);
    }

    // 2) Ekran (UEFI GOP framebuffer)
    let fb = boot_info.framebuffer.as_mut().expect("framebuffer yok");
    let info = fb.info();
    let buf = fb.buffer_mut();
    console::init(buf, info);

    // 3) Kabuk
    shell::run()
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    unsafe { console::CONSOLE.force_unlock() };
    console::set_fg(console::RED);
    println!("\n*** KERNEL PANIC ***\n{}", info);
    loop {
        unsafe { core::arch::asm!("hlt") };
    }
}
