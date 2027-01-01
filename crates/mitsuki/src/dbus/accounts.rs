use std::ffi::{CStr, OsStr, c_char};
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

unsafe extern "C" {
    fn mitsuki_accounts_icon_file() -> *const c_char;
}

pub fn avatar() -> Option<PathBuf> {
    let icon = unsafe { CStr::from_ptr(mitsuki_accounts_icon_file()) };
    let account = PathBuf::from(OsStr::from_bytes(icon.to_bytes()));
    let face = dirs::home_dir().map(|home| home.join(".face"));
    [Some(account), face].into_iter().flatten().find(|path| path.is_file())
}
