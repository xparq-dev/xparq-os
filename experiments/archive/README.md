# Archived dead code (2026-12-24)

This directory holds source files that were unreachable from any crate root and
not compiled by the build, archived on 2026-12-24 following the phase audit
(`docs/implementation-status.md` tracks current status; the audit classified
these as safe-to-archive dead code). They are kept as reference material only:

- **Not part of the build.** Nothing here is a Cargo workspace member, and no
  active crate, script, or manifest references these paths.
- **Paths are preserved.** Each file sits at its original repository-relative
  path under `experiments/archive/` (for example,
  `kernel/src/memory_old.rs` → `experiments/archive/kernel/src/memory_old.rs`),
  so its origin is obvious and `git log --follow` traces its history.
- **Contents are frozen as-is.** Files may reference modules or APIs that no
  longer exist; do not expect them to compile.

## Restoring a file

Move it back with git so history follows:

```bash
git mv experiments/archive/kernel/src/memory_old.rs kernel/src/memory_old.rs
```

or recover any earlier version from history:

```bash
git log --follow -- experiments/archive/kernel/src/memory_old.rs
git show <commit>:kernel/src/memory_old.rs
```

If a restored file is meant to live again, wire it into the active crate root
(`kernel/src/main_simple.rs` module tree) and verify with the canonical build
and QEMU gate markers before committing.
