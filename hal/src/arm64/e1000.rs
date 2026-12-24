// XPARQ OS - ARM64 network surface (STUB, Gate 1.5 compile-gap)
//
// There is no NIC driver on ARM64 yet (no PCI/ECAM enumeration, no virtio-net).
// This mirrors the x86_64 E1000 driver's `ConnectivityDriver` shape so the
// kernel network stack compiles, but it is honest about having no device:
// `is_connected` is false, the MAC is all-zero, and send/receive fail with
// `Unsupported` instead of pretending packets moved.

use crate::connectivity::{
    ConnectivityCapabilities, ConnectivityDeviceInfo, ConnectivityDeviceType,
    ConnectivityDriver, ConnectivityError, ConnectivityInterface,
};
use spin::Mutex;

pub struct E1000Driver {
    enabled: bool,
}

impl E1000Driver {
    pub const fn new() -> Self {
        Self { enabled: false }
    }
}

impl Default for E1000Driver {
    fn default() -> Self {
        Self::new()
    }
}

impl ConnectivityDriver for E1000Driver {
    fn name(&self) -> &'static str {
        "ARM64 network (stub, no device)"
    }

    fn init(&mut self) -> Result<(), ConnectivityError> {
        Err(ConnectivityError::Unsupported)
    }

    fn get_info(&self) -> ConnectivityDeviceInfo {
        ConnectivityDeviceInfo {
            device_type: ConnectivityDeviceType::Ethernet,
            interface: ConnectivityInterface::Integrated,
            vendor_id: 0,
            product_id: 0,
            model: "none (ARM64 stub)",
            serial: "N/A",
            mac_address: [0; 6],
            capabilities: ConnectivityCapabilities::empty(),
        }
    }

    fn is_connected(&self) -> bool {
        false
    }

    fn connect(&mut self) -> Result<(), ConnectivityError> {
        Err(ConnectivityError::Unsupported)
    }

    fn disconnect(&mut self) -> Result<(), ConnectivityError> {
        self.enabled = false;
        Ok(())
    }

    fn send(&mut self, _data: &[u8]) -> Result<usize, ConnectivityError> {
        Err(ConnectivityError::Unsupported)
    }

    fn receive(&mut self, _buffer: &mut [u8]) -> Result<usize, ConnectivityError> {
        Err(ConnectivityError::Unsupported)
    }

    fn set_enabled(&mut self, enabled: bool) -> Result<(), ConnectivityError> {
        // Record the request so `is_enabled` reflects it, but no device is
        // actually enabled; `is_connected` stays false.
        self.enabled = enabled;
        Ok(())
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }
}

pub static E1000_DRIVER: Mutex<E1000Driver> = Mutex::new(E1000Driver::new());
