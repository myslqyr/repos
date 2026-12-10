#![no_std]
#![no_main]

// https://docs.rs/uefi/latest/uefi/
use common::serial::serial_write_str;
use uefi::prelude::*;
use uefi::table::cfg::ConfigTableEntry;
use uefi::mem::memory_map::MemoryMap;

// 主板把硬件信息写在ACPI表中，RSDP是这个表的首地址，所以要找到这个表的首地址后续使用
fn find_acpi() {
    let rsdp_addr = uefi::system::with_config_table(|entries| {
        entries
            .iter()
            .find(|entry| entry.guid == ConfigTableEntry::ACPI2_GUID)
            .map(|entry| entry.address as usize)
    }).expect("ACPI2 RSDP not found");

    uefi::println!("ACPI RSDP addr: {:#x}", rsdp_addr);
}


#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();
    uefi::println!("Hello, UEFI!");
    find_acpi();
    let memory_map = unsafe { uefi::boot::exit_boot_services(None) };
    serial_write_str("Hello from bare-metal x86_64!\r\n");
    loop {
        core::hint::spin_loop();
    }
}