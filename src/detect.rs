use uefi::prelude::*;
use uefi::proto::console::text::{Input, Key, KeySpecial};
use uefi::table::runtime::{VariableAttributes, VariableVendor};
use uefi::{guid, Guid};

const WORM_VAR: &str = "WormAlive";
const WORM_VENDOR_GUID: Guid = guid!("8f0f1b7a-4c2d-4e9a-9a3b-1a2b3c4d5e6f");

pub fn is_erased_from_windows(st: &SystemTable<Boot>) -> bool {
    let rt = st.runtime_services();
    let vendor = VariableVendor(WORM_VENDOR_GUID);
    let mut buf = [0u8; 4];
    let res = unsafe { rt.get_variable(WORM_VAR, &vendor, &mut buf) };
    res.is_err()
}

pub fn bios_entry_pressed(st: &SystemTable<Boot>) -> bool {
    let bs = st.boot_services();
    let res = unsafe { bs.locate_protocol::<Input>() };
    let Ok(mut scoped) = res else { return false };
    let input = scoped.get_mut();
    match input.read_key() {
        Ok(Some(Key::Special(KeySpecial::Delete))) => true,
        Ok(Some(Key::Special(KeySpecial::F2))) => true,
        _ => false,
    }
}

pub fn mark_alive(st: &SystemTable<Boot>) {
    let rt = st.runtime_services();
    let vendor = VariableVendor(WORM_VENDOR_GUID);
    let val = [1u8, 0, 0, 0];
    let attrs = VariableAttributes::NON_VOLATILE
        | VariableAttributes::BOOTSERVICE_ACCESS
        | VariableAttributes::RUNTIME_ACCESS;
    unsafe {
        let _ = rt.set_variable(WORM_VAR, &vendor, attrs, &val);
    }
}
