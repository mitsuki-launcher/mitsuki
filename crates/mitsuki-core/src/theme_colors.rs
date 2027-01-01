use std::env;

const COLORS_VAR: &str = "MITSUKI_COLORS";

pub fn reserve_env_entry() {
    if env::var_os(COLORS_VAR).is_none() {
        share_with_children("");
    }
}

pub fn share_with_children(colors: &str) {
    // and we pray 🙏
    unsafe { env::set_var(COLORS_VAR, colors) };
}
