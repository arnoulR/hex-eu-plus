//! The HUD's painter made ahead of its first frame.

use std::sync::Mutex;
use std::time::Duration;

use super::Painter;

/// The format the HUD draws in on Windows and Linux (Rune drops the
/// surface's sRGB suffix for `srgb_blend`).
const HUD_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;

/// A painter made ahead of the HUD's first frame on a device `prepare_gpu`
/// was given.
static PREBUILT: Mutex<Option<(wgpu::Device, Painter)>> = Mutex::new(None);

/// Makes the HUD's pipeline on `device` off the UI thread, for the HUD's next
/// first frame: compiling it there takes 75 to 115 ms on Windows. Unclaimed,
/// it goes after a while, since it keeps the device alive.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn prepare_gpu(device: &wgpu::Device) {
    let lock = || PREBUILT.lock().unwrap_or_else(|error| error.into_inner());
    if lock().as_ref().is_some_and(|(made, _)| made == device) {
        return;
    }
    let painter = Painter::with_color_space(device, HUD_FORMAT, false);
    *lock() = Some((device.clone(), painter));
    let device = device.clone();
    let _ = std::thread::Builder::new()
        .name("hud-prepared".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_secs(70));
            let mut slot = lock();
            if slot.as_ref().is_some_and(|(made, _)| *made == device) {
                slot.take();
            }
        });
}

/// `prepare_gpu`'s painter, when it was made on `device` for `format` and `linear`.
pub(super) fn prebuilt(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    linear: bool,
) -> Option<Painter> {
    let mut slot = PREBUILT.lock().unwrap_or_else(|error| error.into_inner());
    slot.as_ref()
        .is_some_and(|(made, painter)| {
            made == device && painter.format == format && painter.linear == linear
        })
        .then(|| slot.take().map(|(_, painter)| painter))
        .flatten()
}
