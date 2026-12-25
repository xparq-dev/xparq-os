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
- **ARM64 boot smoke + VBAR sync exception pass on QEMU virt; nothing
  more** (Gate 1.5 units A1+A2, 2026-12-24): per-arch linker script
  (`kernel/linker-aarch64.ld`, entry `0x40080000`), aarch64 `_start`
  (`daifset` first, boot stack, BSS clear), a PL011 early console
  (`hal::arm64::{board,uart}`), and EL1 exception vectors
  (`hal::arm64::exceptions`: 16-entry 2048-aligned table in VBAR_EL1)
  print `XPARQ_ARM:BOOT_OK CurrentEL=1 x0=0x0000000000000000` once and,
  for a deliberate `brk`, `XPARQ_ARM:VBAR_OK ec=0x3c ...` once, then
  park; CI asserts both exact counts. A1 independent audit verdict:
  pass-with-notes (findings fixed in `d789840`); hosted CI at `0289b0f`
  success. Still no GIC/timer/MMU/EL0 `svc` (DAIF stays masked),
  `kernel_main` is not entered on ARM64, HAL init still reports
  `Unsupported`, the rest of the ARM64 HAL surface is honest stubs, and
  ELF boot passes x0=0 (DTB pointer needs the Linux Image protocol).
  Do not claim ARM64 support beyond these two markers.
- The authoritative kernel entrypoint is `kernel/src/main_simple.rs`; the canonical
  x86-64 boot sector is `bootloader/x86_64/src/boot.asm` (NASM), not the Rust
  bootloader crate. `tools/build-x86_64.ps1` is the canonical Windows runner;
  `tools/ci-linux.sh` is the canonical Linux/CI runner (check + host tests +
  aarch64 build/entry check + disk image + QEMU gate1 markers + aarch64
  QEMU virt BOOT_OK+VBAR_OK smoke), run by
  `.github/workflows/ci.yml` on push/PR. Other `tools/*.sh` are legacy.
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

1. ~~Linux/CI canonical build+boot command~~ Done 2026-12-24 (`tools/ci-linux.sh`
   + GitHub Actions workflow; local run green to `GATE1_PASS`).
2. ~~Archive unreachable dead code~~ Done 2026-12-24 (`experiments/archive/`).
3. ~~A1 ARM64 boot smoke; A2 VBAR/exception vectors (`brk`, EC=0x3c)~~
   Done 2026-12-24 (A1 `811032b`/`e0d4743`, audit pass-with-notes; A2
   `d789840`/`757c1f7`; independent audit 2026-12-25 found+fixed x0-clobber in the vector entry stub, see implementation-status A2 row). Next A3 GIC, then
   timer/MMU/svc — each a small verified unit with serial markers in CI.
4. Retire obsolete phase criteria (GN/Fuchsia fork) and decide FIDL keep-or-cut.
5. Then: privilege-frame-compatible preemptive context switch (generic Ring 3
   preemption is not yet enabled), then Gate 2 demonstrator.
6. **Keep the boot path stable** unless real bug is found.

## Standing Authorization (owner, 2026-12-24)

แซค authorized continuous work per the project plan/phases without asking at
every step: implement in small verifiable units, test before commit/push
(SSH deploy key), audit each completed unit independently before the next
(incremental audit: scope, claims vs evidence, regression baseline, dead
code, warning delta, verdict recorded in `docs/implementation-status.md`),
and report progress per unit. Escalate only for product-direction forks the
plan does not settle, licensing, or spending. Claims must match evidence
(compiles != boots != works on hardware).

## Do Not Assume

- Do not assume `kernel.bin` is the x86-64 runtime image (use `disk.img`)
- Do not assume prototype files are authoritative unless `docs/implementation-status.md` says so

## If You Change Ownership

If you move an authoritative path, change the status of a subsystem, or replace the boot contract, update:

- `docs/implementation-status.md`
- `docs/build-contract.md`
- any README section that points to the old path

