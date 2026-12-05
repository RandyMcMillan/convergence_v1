use convergence_v1::convergence_v1;

#[cfg(target_arch = "wasm32")]
fn main() -> std::io::Result<()> {
    convergence_v1::run()
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    convergence_v1::run_native();
}
