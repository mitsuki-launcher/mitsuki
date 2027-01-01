use std::ffi::{CStr, c_char};

unsafe extern "C" {
    fn mitsuki_login1_allows(method: *const c_char) -> bool;
    fn mitsuki_login1_request(method: *const c_char) -> *const c_char;
}

pub fn can_reboot() -> bool {
    allows(c"CanReboot")
}

pub fn can_power_off() -> bool {
    allows(c"CanPowerOff")
}

pub fn reboot() -> Result<(), String> {
    request(c"Reboot")
}

pub fn power_off() -> Result<(), String> {
    request(c"PowerOff")
}

fn allows(method: &CStr) -> bool {
    unsafe { mitsuki_login1_allows(method.as_ptr()) }
}

fn request(method: &CStr) -> Result<(), String> {
    let error = unsafe { CStr::from_ptr(mitsuki_login1_request(method.as_ptr())) };
    if error.is_empty() {
        return Ok(());
    }
    let error = error.to_string_lossy().into_owned();
    tracing::error!("login1 {}: {error}", method.to_string_lossy());
    Err(error)
}
