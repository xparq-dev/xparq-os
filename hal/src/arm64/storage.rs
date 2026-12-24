// XPARQ OS - ARM64 storage surface (STUB, Gate 1.5 compile-gap)
//
// No block device exists on ARM64 yet (no ATA/AHCI/NVMe, no virtio-blk, no
// SD/eMMC). This mirrors the x86_64 storage driver's `StorageDriver` shape
// so the kernel compiles; every operation reports `Unsupported` and no
// devices are listed, so FAT32 mounting correctly finds nothing.

use crate::storage::{
    PowerMode, StorageDevice, StorageDriver, StorageError, StorageStatistics, StorageStatus,
};
use arrayvec::ArrayVec;

pub struct Arm64StorageDriver;

impl Arm64StorageDriver {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Arm64StorageDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl StorageDriver for Arm64StorageDriver {
    fn name(&self) -> &'static str {
        "ARM64 storage (stub, no device)"
    }

    fn init(&mut self) -> Result<(), StorageError> {
        Err(StorageError::Unsupported)
    }

    fn get_devices(&self) -> ArrayVec<StorageDevice, 8> {
        ArrayVec::new()
    }

    fn read(
        &mut self,
        _device_id: u32,
        _lba: u64,
        _buffer: &mut [u8],
    ) -> Result<(), StorageError> {
        Err(StorageError::Unsupported)
    }

    fn write(
        &mut self,
        _device_id: u32,
        _lba: u64,
        _data: &[u8],
    ) -> Result<(), StorageError> {
        Err(StorageError::Unsupported)
    }

    fn flush(&mut self, _device_id: u32) -> Result<(), StorageError> {
        Err(StorageError::Unsupported)
    }

    fn get_device_status(&self, _device_id: u32) -> Option<StorageStatus> {
        None
    }

    fn get_device_statistics(&self, _device_id: u32) -> Option<StorageStatistics> {
        None
    }

    fn erase(&mut self, _device_id: u32, _lba: u64, _count: u64) -> Result<(), StorageError> {
        Err(StorageError::Unsupported)
    }

    fn trim(&mut self, _device_id: u32, _lba: u64, _count: u64) -> Result<(), StorageError> {
        Err(StorageError::Unsupported)
    }

    fn set_power_mode(
        &mut self,
        _device_id: u32,
        _mode: PowerMode,
    ) -> Result<(), StorageError> {
        Err(StorageError::Unsupported)
    }

    fn get_power_mode(&self, _device_id: u32) -> Option<PowerMode> {
        None
    }
}
