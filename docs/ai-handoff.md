# XPARQ OS AI Handoff (updated 2026-12-24)

This document is a short, machine-readable handoff for the next AI agent or teammate taking over the repository.

## Read First

1. `docs/implementation-status.md` (most important!)
2. `docs/build-contract.md`
3. `README.md`

## Current Truth

- **Gate 0 + bounded Gate 1 pass** on x86-64 QEMU (see gate reports); Gate 1 core
  scenario re-verified on Linux 2026-12-24 (`XPARQ_TEST:GATE1_PASS`).
- **Phase 1/2 are NOT complete** by their written criteria (audit 2026-12-24:
  Phase 1 ~60%, Phase 2 ~25%, Phase 3 ~12%). README checkmarks were corrected.
- **ARM64 kernel does not compile** (x86 asm throughout kernel); HAL builds for
  aarch64 since the cfg-gate fix. Do not claim ARM64 support until it boots.
- The authoritative kernel entrypoint is `kernel/src/main_simple.rs`; the canonical
  x86-64 boot sector is `bootloader/x86_64/src/boot.asm` (NASM), not the Rust
  bootloader crate. `tools/build-x86_64.ps1` is the canonical runner (Windows);
  `tools/windows/*` and `tools/*.sh` are legacy.
- `x86_64` runtime uses `build/x86-64/disk.img`.
- Toolchain is pinned in `rust-toolchain.toml`; `Cargo.lock` is committed. Use
  `cargo check --locked`.
- The unreachable dead code found by the 2026-12-24 audit (~42% of Rust lines:
  `arch/`, `kernel/arch/`, *_old, *.disabled, duplicate bootloader variants) was
  archived to `experiments/archive/` on 2026-12-24, preserving original paths.
  It is reference material only, not part of the build; do not build on it.
  See `experiments/archive/README.md`.

## Authoritative Paths

- Workspace root: `Cargo.toml`
- Kernel: `kernel/`
- HAL: `hal/`
  - Display subsystem: `hal/src/display/`
  - Input subsystem: `hal/src/input/`
  - x86_64 arch-specific HAL: `hal/src/x86_64/`
- FIDL interfaces: `interfaces/fidl/`
- ARM64 bootloader: `bootloader/arm64/`
- x86-64 bootloader: `bootloader/x86_64/` (built with NASM)

## Current Phase 3 Status

- ✅ Stable HAL architecture with `x86_64/arm64` modules
- ✅ Static driver instances in `x86_64/mod.rs` for VGA, PS2 Keyboard, PS2 Mouse
- ✅ DisplayManager + InputManager updated to use static drivers
- ✅ Kernel uses HAL subsystems for input/display

## Safe Next Steps (Gate 1.5: reproducible baseline + cleanup)

1. Linux/CI canonical build+boot command (today only the PowerShell runner is canonical).
2. Archive unreachable dead code in one reviewed commit; re-run Gate 0/1 scenarios.
3. Decide ARM64: arch-abstraction work to make the kernel compile/boot, or drop the claim.
4. Then: privilege-frame-compatible preemptive context switch (generic Ring 3
   preemption is not yet enabled), then Gate 2 demonstrator.
5. **Keep the boot path stable** unless real bug is found.

## Do Not Assume

- Do not assume `kernel.bin` is the x86-64 runtime image (use `disk.img`)
- Do not assume prototype files are authoritative unless `docs/implementation-status.md` says so

## If You Change Ownership

If you move an authoritative path, change the status of a subsystem, or replace the boot contract, update:

- `docs/implementation-status.md`
- `docs/build-contract.md`
- any README section that points to the old path

