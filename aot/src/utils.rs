use inkwell::targets::{TargetTriple, TargetMachine};

#[cfg(not(target_family = "wasm"))]
pub fn get_default_target_triple() -> TargetTriple {
    TargetMachine::get_default_triple()
}

#[cfg(not(target_family = "wasm"))]
pub fn get_host_cpu_name() -> String {
    TargetMachine::get_host_cpu_name().to_string()
}

#[cfg(not(target_family = "wasm"))]
pub fn get_host_cpu_features() -> String {
    TargetMachine::get_host_cpu_features().to_string()
}