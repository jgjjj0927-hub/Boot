use core::ffi::c_void;
use uefi::prelude::*;
use uefi::table::boot::{EventType, TimerDelay, Tpl};
use uefi::{guid, Guid};

const EFI_EXIT_BOOT_SERVICES_GUID: Guid =
    guid!("27ABF055-B1B8-4C26-8048-748F37BAFAFC");

extern "efiapi" fn exit_boot_notify(_event: uefi::Event, _ctx: *mut c_void) {
    // здесь: переписать загрузочный сектор, повесить задачу в GOP и т.п.
}

pub fn install_exit_boot_hook(st: &SystemTable<Boot>) {
    let bs = st.boot_services();
    unsafe {
        let _ = bs.create_event_ex(
            EventType::NOTIFY_SIGNAL,
            Tpl::CALLBACK,
            Some(exit_boot_notify),
            None,
            Some(&EFI_EXIT_BOOT_SERVICES_GUID),
        );
    }
}

extern "efiapi" fn input_timer_notify(_event: uefi::Event, _ctx: *mut c_void) {
    // заглушка; рабочий детект DEL/F2 — в detect::bios_entry_pressed
}

pub fn install_input_hook(st: &SystemTable<Boot>) {
    let bs = st.boot_services();
    unsafe {
        if let Ok(ev) = bs.create_event(
            EventType::TIMER,
            Tpl::CALLBACK,
            Some(input_timer_notify),
            None,
        ) {
            let _ = bs.set_timer(&ev, TimerDelay::Periodic, 100_000);
        }
    }
}
