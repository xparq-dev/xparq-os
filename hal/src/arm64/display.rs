// XPARQ OS - ARM64 Display Driver
// Simple QEMU framebuffer implementation for ARM64 (virtio-gpu or simple framebuffer)

use crate::display::{DisplayDriver, DisplayInfo, DisplayMode, PixelFormat, DisplayError, Framebuffer, DisplayCapabilities};

/// QEMU Simple Framebuffer Driver for ARM64
pub struct QemuFramebufferDisplay {
    framebuffer_addr: usize,
    width: u32,
    height: u32,
    stride: u32,
    pixel_format: PixelFormat,
    initialized: bool,
}

impl QemuFramebufferDisplay {
    /// Create a new QEMU framebuffer display driver
    pub fn new(framebuffer_addr: usize, width: u32, height: u32, stride: u32) -> Self {
        Self {
            framebuffer_addr,
            width,
            height,
            stride,
            pixel_format: PixelFormat::Rgb32, // Default for QEMU
            initialized: false,
        }
    }
}

impl DisplayDriver for QemuFramebufferDisplay {
    fn name(&self) -> &'static str {
        "QEMU ARM64 Framebuffer"
    }

    fn init(&mut self) -> Result<(), DisplayError> {
        self.initialized = true;
        Ok(())
    }

    fn get_info(&self) -> DisplayInfo {
        DisplayInfo {
            name: "QEMU ARM64 Framebuffer",
            width: self.width,
            height: self.height,
            supported_modes: {
                let mut modes = arrayvec::ArrayVec::new();
                modes.push(DisplayMode {
                    width: self.width,
                    height: self.height,
                    refresh_rate: 60,
                    pixel_format: self.pixel_format,
                    flags: Default::default(),
                });
                modes
            },
            supported_formats: {
                let mut formats = arrayvec::ArrayVec::new();
                formats.push(PixelFormat::Rgb32);
                formats.push(PixelFormat::Argb32);
                formats
            },
            capabilities: DisplayCapabilities::default(),
        }
    }

    fn set_mode(&mut self, _mode: &DisplayMode) -> Result<(), DisplayError> {
        // For simple framebuffer, mode is fixed at initialization
        Ok(())
    }

    fn get_mode(&self) -> DisplayMode {
        DisplayMode {
            width: self.width,
            height: self.height,
            refresh_rate: 60,
            pixel_format: self.pixel_format,
            flags: Default::default(),
        }
    }

    fn create_framebuffer(&mut self, _width: u32, _height: u32, _format: PixelFormat) -> Result<Framebuffer, DisplayError> {
        Ok(Framebuffer {
            width: self.width,
            height: self.height,
            stride: self.stride,
            format: self.pixel_format,
            address: self.framebuffer_addr,
            size: (self.stride * self.height) as usize,
            flags: Default::default(),
        })
    }

    fn present_framebuffer(&mut self, _framebuffer: &Framebuffer) -> Result<(), DisplayError> {
        // For simple framebuffer, the framebuffer is directly displayed
        Ok(())
    }

    fn set_backlight(&mut self, _brightness: u8) -> Result<(), DisplayError> {
        // QEMU framebuffer doesn't have backlight control
        Ok(())
    }

    fn get_backlight(&self) -> u8 {
        100 // 100% brightness by default
    }

    fn set_power(&mut self, _enabled: bool) -> Result<(), DisplayError> {
        Ok(())
    }

    fn is_powered(&self) -> bool {
        true
    }
}

/// Architecture-neutral display type the kernel desktop draws through.
///
/// STUB (Gate 1.5 compile-gap): no framebuffer is discovered on ARM64 yet
/// (no virtio-gpu, no simple-framebuffer from firmware), so width/height are
/// 0, `is_framebuffer` is false, drawing calls drop their pixels, and
/// `DisplayDriver::init` reports `DeviceNotFound`. Only the pure pixel math
/// (`make_pixel`/`alpha_blend`, same BGRX packing as x86_64) and clip-rect
/// bookkeeping are real.
pub struct ArchDisplay {
    clip_rect: Option<(u32, u32, u32, u32)>,
}

impl ArchDisplay {
    pub fn new() -> Self {
        Self { clip_rect: None }
    }

    /// Stub: no framebuffer exists on ARM64 yet.
    pub fn is_framebuffer(&self) -> bool {
        false
    }

    /// Create pixel value (RGBA -> BGRX, same packing as x86_64).
    #[inline(always)]
    pub fn make_pixel(r: u8, g: u8, b: u8) -> u32 {
        (b as u32) | ((g as u32) << 8) | ((r as u32) << 16)
    }

    pub fn set_clip_rect(&mut self, x: u32, y: u32, w: u32, h: u32) {
        self.clip_rect = Some((x, y, w, h));
    }

    pub fn get_clip_rect(&self) -> Option<(u32, u32, u32, u32)> {
        self.clip_rect
    }

    pub fn clear_clip_rect(&mut self) {
        self.clip_rect = None;
    }

    /// Stub: pixels are dropped; there is nowhere to draw yet.
    pub fn set_pixel(&mut self, _x: u32, _y: u32, _color: u32) {}

    /// Stub: always black; no framebuffer to read back.
    pub fn get_pixel(&self, _x: u32, _y: u32) -> u32 {
        0
    }

    /// Blend a foreground color with alpha (0-255) onto a background color.
    pub fn alpha_blend(bg: u32, fg: u32, alpha: u32) -> u32 {
        if alpha == 0 {
            return bg;
        }
        if alpha == 255 {
            return fg;
        }
        let inv_alpha = 255 - alpha;
        let out_r = (((fg >> 16) & 0xFF) * alpha + ((bg >> 16) & 0xFF) * inv_alpha) / 255;
        let out_g = (((fg >> 8) & 0xFF) * alpha + ((bg >> 8) & 0xFF) * inv_alpha) / 255;
        let out_b = ((fg & 0xFF) * alpha + (bg & 0xFF) * inv_alpha) / 255;
        out_b | (out_g << 8) | (out_r << 16)
    }

    /// Stub: characters are dropped; no framebuffer/font path yet.
    pub fn draw_char(&mut self, _x: u32, _y: u32, _c: u8, _fg: u32, _bg: u32) {}

    /// Stub: nothing to clear.
    pub fn clear_screen(&mut self, _color: u32) {}

    /// Stub: no double buffer is installed.
    pub fn enable_double_buffering(&mut self, _buffer_addr: usize) {}

    /// Stub: nothing to present.
    pub fn flush(&mut self) {}

    pub fn get_width(&self) -> u32 {
        0
    }

    pub fn get_height(&self) -> u32 {
        0
    }

    pub fn get_pitch(&self) -> u32 {
        0
    }
}

impl Default for ArchDisplay {
    fn default() -> Self {
        Self::new()
    }
}

impl core::fmt::Write for ArchDisplay {
    /// Stub: text is discarded; no ARM64 console/display backend yet.
    fn write_str(&mut self, _s: &str) -> core::fmt::Result {
        Ok(())
    }
}

impl DisplayDriver for ArchDisplay {
    fn name(&self) -> &'static str {
        "ARM64 display (stub, no framebuffer)"
    }

    fn init(&mut self) -> Result<(), DisplayError> {
        Err(DisplayError::DeviceNotFound)
    }

    fn get_info(&self) -> DisplayInfo {
        DisplayInfo {
            name: "ARM64 display (stub, no framebuffer)",
            width: 0,
            height: 0,
            supported_modes: arrayvec::ArrayVec::new(),
            supported_formats: arrayvec::ArrayVec::new(),
            capabilities: DisplayCapabilities::default(),
        }
    }

    fn set_mode(&mut self, _mode: &DisplayMode) -> Result<(), DisplayError> {
        Err(DisplayError::DeviceNotFound)
    }

    fn get_mode(&self) -> DisplayMode {
        DisplayMode {
            width: 0,
            height: 0,
            refresh_rate: 0,
            pixel_format: PixelFormat::Rgb32,
            flags: Default::default(),
        }
    }

    fn create_framebuffer(
        &mut self,
        _width: u32,
        _height: u32,
        _format: PixelFormat,
    ) -> Result<Framebuffer, DisplayError> {
        Err(DisplayError::DeviceNotFound)
    }

    fn present_framebuffer(&mut self, _framebuffer: &Framebuffer) -> Result<(), DisplayError> {
        Err(DisplayError::DeviceNotFound)
    }

    fn set_backlight(&mut self, _brightness: u8) -> Result<(), DisplayError> {
        Err(DisplayError::DeviceNotFound)
    }

    fn get_backlight(&self) -> u8 {
        0
    }

    fn set_power(&mut self, _enabled: bool) -> Result<(), DisplayError> {
        Err(DisplayError::DeviceNotFound)
    }

    fn is_powered(&self) -> bool {
        false
    }
}
