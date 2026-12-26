//! wgpu DX12, Mailbox present mode. Tests swapchain queueing vs AutoVsync.
use suzu_diag::{base_options, run, wgpu_options};
fn main() -> eframe::Result<()> {
    let mut options = base_options("stock wgpu dx12 mailbox");
    options.renderer = eframe::Renderer::Wgpu;
    options.wgpu_options = wgpu_options(eframe::wgpu::Backends::DX12, eframe::wgpu::PresentMode::Mailbox);
    run("stock wgpu dx12 mailbox", options, false)
}
