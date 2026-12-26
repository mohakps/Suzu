//! wgpu Vulkan backend only, low-power, AutoVsync. Tests DX12 driver path.
use suzu_diag::{base_options, run, wgpu_options};
fn main() -> eframe::Result<()> {
    let mut options = base_options("stock wgpu vulkan vsync");
    options.renderer = eframe::Renderer::Wgpu;
    options.wgpu_options = wgpu_options(eframe::wgpu::Backends::VULKAN, eframe::wgpu::PresentMode::AutoVsync);
    run("stock wgpu vulkan vsync", options, false)
}
