#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280., 800.])
            .with_min_inner_size([420., 520.]),
        ..Default::default()
    };
    eframe::run_native(
        "Torus Studio",
        options,
        Box::new(|cc| Ok(Box::new(torus_studio::Studio::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {}
