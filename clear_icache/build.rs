use std::env::var;

fn main() {
    let enable_c = var("CARGO_FEATURE_C").is_ok();
    let is_windows = var("CARGO_CFG_WINDOWS").is_ok();
    let target_vendor = var("CARGO_CFG_TARGET_VENDOR").unwrap();

    if !enable_c {
        return;
    }
    if is_windows || target_vendor == "apple" {
        return;
    }
    cc::Build::new()
        .file("clear_cache.c")
        .compile("clear_cache")
}
