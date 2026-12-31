//! The opt-in resolve of the screen probes' light (`LARP_STEADY_LIGHT=1`), compiled by `build.rs`
//! from `shaders/steady-light/`: what runs and when is `larp_gpu::shader_replace::steady_light`'s.

static CODE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/steady_light.dxil"));

/// Hands the program to the shader replacements when the switch asks for it. Call before
/// `shader_replace::open`.
pub fn offer() {
    larp_gpu::shader_replace::steady_light::offer(CODE);
}
