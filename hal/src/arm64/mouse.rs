// XPARQ OS - ARM64 mouse surface (STUB, Gate 1.5 compile-gap)
//
// No pointing device exists on ARM64 yet (no PS/2, no virtio-input, no USB
// HID). This mirrors the x86_64 PS/2 mouse's `InputDriver` shape so the
// kernel compiles and can register its event callback; the callback is
// stored but never fires, `init` reports `Unsupported`, and no events are
// produced.

use crate::input::{
    CalibrationStatus, InputCapabilities, InputDeviceInfo, InputDeviceType, InputDriver,
    InputError, InputEvent, InputEventCallback, InputEventKind,
};

pub struct Ps2Mouse {
    callback: Option<InputEventCallback>,
}

impl Ps2Mouse {
    pub const fn new() -> Self {
        Self { callback: None }
    }

    /// Stub: no IRQ source exists, so this never reports an event.
    pub fn irq_handler(&mut self) -> bool {
        false
    }
}

impl Default for Ps2Mouse {
    fn default() -> Self {
        Self::new()
    }
}

impl InputDriver for Ps2Mouse {
    fn name(&self) -> &'static str {
        "ARM64 mouse (stub, no device)"
    }

    fn init(&mut self) -> Result<(), InputError> {
        Err(InputError::Unsupported)
    }

    fn get_info(&self) -> InputDeviceInfo {
        InputDeviceInfo {
            name: "ARM64 mouse (stub, no device)",
            device_type: InputDeviceType::Mouse,
            capabilities: InputCapabilities::default(),
            max_events: 0,
            supported_event_types: {
                let mut types = arrayvec::ArrayVec::new();
                types.push(InputEventKind::MouseMove);
                types.push(InputEventKind::MouseDown);
                types.push(InputEventKind::MouseUp);
                types
            },
        }
    }

    fn get_event(&mut self) -> Option<InputEvent> {
        None
    }

    fn set_event_callback(&mut self, callback: Option<InputEventCallback>) {
        self.callback = callback;
    }

    fn set_enabled(&mut self, _enabled: bool) -> Result<(), InputError> {
        Err(InputError::Unsupported)
    }

    fn is_enabled(&self) -> bool {
        false
    }

    fn calibrate(&mut self) -> Result<(), InputError> {
        Err(InputError::Unsupported)
    }

    fn get_calibration_status(&self) -> CalibrationStatus {
        CalibrationStatus::NotCalibrated
    }
}
