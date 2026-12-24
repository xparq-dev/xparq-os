#!/usr/bin/env bash
# XPARQ OS Linux CI runner (Gate 1.5): check + host tests + build + QEMU boot.
# Linux equivalent of the gate1 scenario in tools/build-x86_64.ps1.
# Exit codes: 0 success, 1 dependency/build/layout failure,
#             2 boot timeout, 3 boot failure or early QEMU exit.
set -euo pipefail

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="$PROJECT_ROOT/build/x86-64"
TARGET="x86_64-unknown-none"
TIMEOUT_SECONDS="${XPARQ_CI_TIMEOUT_SECONDS:-30}"

KERNEL_LOAD_SECTORS=960
SECTOR_SIZE=512
KERNEL_MAX_BYTES=$((KERNEL_LOAD_SECTORS * SECTOR_SIZE))
FAT32_START_LBA=2048

REQUIRED_MARKERS=(
    "XPARQ_TEST:GATE1:WRITE_OK"
    "XPARQ_TEST:GATE1:SLEEP_OK"
    "XPARQ_TEST:GATE1:ERRORS_OK"
    "XPARQ_TEST:GATE1:FILE_OK"
    "XPARQ_TEST:GATE1:IPC_OK"
    "XPARQ_TEST:GATE1_PASS"
    "XPARQ_TEST:GATE1:EXIT_ENTERED"
)
FAILURE_MARKERS=(
    "XPARQ_TEST:FAIL:"
    "XPARQ_TEST:GATE1_FAIL:"
    "[XPARQ OS] Failed to load init.elf!"
    "[XPARQ OS] HAL init failed!"
    "[XPARQ OS] ERROR: user_rip or user_rsp is zero!"
)

stage() { printf '\n=== [CI] %s ===\n' "$1"; }
fail() { printf '[CI][ERROR] %s\n' "$1" >&2; exit 1; }

cd "$PROJECT_ROOT"

stage "Checking dependencies"
for cmd in cargo rustc nasm qemu-system-x86_64 python3; do
    command -v "$cmd" >/dev/null 2>&1 || fail "$cmd was not found in PATH."
done
# llvm-objcopy ships with the pinned toolchain (llvm-tools component).
OBJCOPY=""
if command -v llvm-objcopy >/dev/null 2>&1; then
    OBJCOPY="$(command -v llvm-objcopy)"
elif command -v rustup >/dev/null 2>&1; then
    RUSTC_BIN="$(rustup which rustc)"
    TOOLCHAIN_ROOT="$(dirname "$(dirname "$RUSTC_BIN")")"
    CANDIDATE="$(find "$TOOLCHAIN_ROOT/lib/rustlib" -name llvm-objcopy -type f 2>/dev/null | head -n 1)"
    [ -n "$CANDIDATE" ] && OBJCOPY="$CANDIDATE"
fi
[ -n "$OBJCOPY" ] || fail "llvm-objcopy was not found (install the llvm-tools rustup component)."
rustc --version
cargo --version
nasm -v
qemu-system-x86_64 --version | head -n 1

stage "Type-checking kernel/HAL/init with static_mut_refs denied"
RUSTFLAGS="-Dstatic_mut_refs" cargo check --locked --release --target "$TARGET" \
    -p xparq-kernel -p xparq-hal
RUSTFLAGS="-Dstatic_mut_refs" cargo check --locked --release --target "$TARGET" \
    -p init --features gate1-test

stage "Type-checking kernel/HAL for aarch64 (compile gate; ARM64 does not boot yet)"
RUSTFLAGS="-Dstatic_mut_refs" cargo check --locked --release \
    --target aarch64-unknown-none -p xparq-kernel -p xparq-hal

stage "Running host tests (MBR/FAT32 parsers)"
cargo test --locked -p xparq-hal --lib

stage "Building release kernel and init (gate1-test)"
mkdir -p "$BUILD_DIR"
cargo build --locked --release --target "$TARGET" -p xparq-kernel
cargo build --locked --release --target "$TARGET" -p init --features gate1-test

KERNEL_ELF="$PROJECT_ROOT/target/$TARGET/release/xparq_kernel"
INIT_ELF="$PROJECT_ROOT/target/$TARGET/release/init"
[ -f "$KERNEL_ELF" ] || fail "Kernel ELF not found: $KERNEL_ELF"
[ -f "$INIT_ELF" ] || fail "Init ELF not found: $INIT_ELF"

stage "Assembling bootloader and kernel binary"
"$OBJCOPY" -O binary -R .bss -R .comment -R .symtab -R .shstrtab -R .strtab \
    "$KERNEL_ELF" "$BUILD_DIR/kernel.bin"
KERNEL_BYTES="$(stat -c %s "$BUILD_DIR/kernel.bin")"
echo "kernel.bin: $KERNEL_BYTES bytes (load window $KERNEL_MAX_BYTES)"
[ "$KERNEL_BYTES" -le "$KERNEL_MAX_BYTES" ] || \
    fail "Kernel is $KERNEL_BYTES bytes; bootloader load window is $KERNEL_MAX_BYTES bytes."
nasm -f bin "$PROJECT_ROOT/bootloader/x86_64/src/boot.asm" -o "$BUILD_DIR/bootloader.bin"

stage "Creating FAT32 image with INIT.ELF and GATE1.TXT"
cargo build --locked --release -p fat32-injector
INJECTOR="$PROJECT_ROOT/target/release/fat32-injector"
[ -x "$INJECTOR" ] || fail "FAT32 injector executable was not found."
rm -f "$BUILD_DIR/fat32.img"
"$INJECTOR" "$BUILD_DIR/fat32.img" "$INIT_ELF" "INIT.ELF"
printf 'XPARQ_GATE1_FILE_OK\n' > "$BUILD_DIR/gate1.txt"
"$INJECTOR" "$BUILD_DIR/fat32.img" "$BUILD_DIR/gate1.txt" "GATE1.TXT"

stage "Assembling and validating disk image"
python3 - "$BUILD_DIR" "$FAT32_START_LBA" "$KERNEL_MAX_BYTES" <<'PYEOF'
import struct
import sys
from pathlib import Path

build = Path(sys.argv[1])
fat32_start_lba = int(sys.argv[2])
kernel_max = int(sys.argv[3])
sector = 512

bootloader = bytearray((build / "bootloader.bin").read_bytes())
kernel = (build / "kernel.bin").read_bytes()
fat32 = (build / "fat32.img").read_bytes()

def fail(msg):
    print(f"[CI][ERROR] {msg}", file=sys.stderr)
    sys.exit(1)

if len(bootloader) != sector:
    fail(f"Bootloader must be exactly 512 bytes; got {len(bootloader)}.")
if bootloader[510] != 0x55 or bootloader[511] != 0xAA:
    fail("Bootloader signature 55 AA is missing.")
if len(kernel) > kernel_max:
    fail("Kernel exceeds the 960-sector load window.")
if len(fat32) % sector != 0:
    fail("FAT32 image size is not sector-aligned.")
if any(bootloader[446:510]):
    fail("Bootloader overlaps the MBR partition-table region.")

partition_sectors = len(fat32) // sector
bootloader[446] = 0x00
bootloader[450] = 0x0C
struct.pack_into("<I", bootloader, 454, fat32_start_lba)
struct.pack_into("<I", bootloader, 458, partition_sectors)
bootloader[510] = 0x55
bootloader[511] = 0xAA

fat_offset = fat32_start_lba * sector
if sector + kernel_max > fat_offset:
    fail("Kernel load window overlaps FAT32 partition.")
disk = bytearray(fat_offset + len(fat32))
disk[0:len(bootloader)] = bootloader
disk[sector:sector + len(kernel)] = kernel
disk[fat_offset:fat_offset + len(fat32)] = fat32
(build / "disk.img").write_bytes(disk)

written = (build / "disk.img").read_bytes()
start_lba, sector_count = struct.unpack_from("<II", written, 454)
if written[510] != 0x55 or written[511] != 0xAA:
    fail("Written disk image has an invalid boot signature.")
if start_lba != fat32_start_lba or sector_count != partition_sectors:
    fail("Written partition table does not match the FAT32 layout.")
if len(written) != fat_offset + len(fat32):
    fail("Written disk image has an unexpected length.")
print(f"disk.img: {len(written)} bytes, FAT32 at LBA {fat32_start_lba} ({partition_sectors} sectors)")
PYEOF

stage "Booting in QEMU (gate1 markers, timeout ${TIMEOUT_SECONDS}s)"
SERIAL_LOG="$BUILD_DIR/boot.gate1.log"
rm -f "$SERIAL_LOG"
qemu-system-x86_64 \
    -machine pc \
    -cpu qemu64 \
    -m 128M \
    -drive "format=raw,file=$BUILD_DIR/disk.img,index=0,media=disk" \
    -boot order=c \
    -display none \
    -monitor none \
    -serial "file:$SERIAL_LOG" \
    -no-reboot &
QEMU_PID=$!
trap 'kill "$QEMU_PID" 2>/dev/null || true' EXIT

deadline=$((SECONDS + TIMEOUT_SECONDS))
result=2
while [ "$SECONDS" -lt "$deadline" ]; do
    if [ -f "$SERIAL_LOG" ]; then
        for marker in "${FAILURE_MARKERS[@]}"; do
            if grep -qF "$marker" "$SERIAL_LOG"; then
                result=3
                break 2
            fi
        done
        all_found=1
        for marker in "${REQUIRED_MARKERS[@]}"; do
            grep -qF "$marker" "$SERIAL_LOG" || { all_found=0; break; }
        done
        if [ "$all_found" -eq 1 ]; then
            result=0
            break
        fi
    fi
    if ! kill -0 "$QEMU_PID" 2>/dev/null; then
        result=3
        break
    fi
    sleep 0.2
done

kill "$QEMU_PID" 2>/dev/null || true
wait "$QEMU_PID" 2>/dev/null || true
trap - EXIT

echo "--- serial log ($SERIAL_LOG) ---"
cat "$SERIAL_LOG" 2>/dev/null || echo "(no serial output)"
echo "--- end serial log ---"

case "$result" in
    0) stage "PASS: all gate1 markers reached (XPARQ_TEST:GATE1_PASS)" ;;
    2) printf '[CI][ERROR] Boot timed out after %ss before all gate1 markers.\n' "$TIMEOUT_SECONDS" >&2 ;;
    3) printf '[CI][ERROR] Boot failed before all gate1 markers.\n' >&2 ;;
esac
exit "$result"
