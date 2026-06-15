# Rune OS

A custom bare-metal operating system written from scratch in Rust, exploring three novel architectural ideas:

1. **True Microkernel Architecture** — kernel handles only address spaces, IPC, and scheduling. Everything else is a user-space server.
2. **Capability-Based Security** — resources (memory, IRQs, I/O ports) are Rust owned types. You cannot use a resource without holding its capability. Inspired by [Theseus OS](https://github.com/theseus-os/Theseus).
3. **First-Class Async/Await for Hardware** — hardware interrupts are `Future`s. The scheduler is the async executor.

---

## Project Status

| Milestone | Status |
|-----------|--------|
| Step 1 — Hello World (VGA + Serial, boot pipeline) | ✅ Complete |
| Step 2 — CPU & Interrupt Infrastructure (GDT, IDT, PIC) | 🔲 Next |
| Step 3 — Memory Management | 🔲 Planned |
| Step 4 — Microkernel Core (tasks, IPC) | 🔲 Planned |
| Step 5 — Capability-Based Security | 🔲 Planned |
| Step 6 — Async Hardware Executor | 🔲 Planned |
| Step 7 — User Space | 🔲 Planned |

See [`docs/roadmap.md`](docs/roadmap.md) for the full detailed plan.

---

## Repository Structure

```
Rune-OS/
├── src/
│   └── main.rs          # Kernel entry point, VGA, serial, panic handler
├── docs/
│   ├── agents.md        # Original design prompt / AI context file
│   ├── architecture.md  # Design decisions & architectural rationale
│   ├── roadmap.md       # Full step-by-step development roadmap
│   └── workflow.md      # Build & test instructions
├── Cargo.toml           # Kernel crate (no_std, bootloader 0.9)
├── rust-toolchain.toml  # Pins nightly + rust-src + llvm-tools-preview
├── .cargo/config.toml   # Default target, build-std, SIMD disable
├── Dockerfile           # QEMU test runner (build locally, test in Docker)
└── x86_64-rune_os.json  # Legacy custom target spec (replaced by x86_64-unknown-none)
```

---

## Quick Start

### Prerequisites

- [Rust](https://rustup.rs/) (nightly toolchain is auto-installed via `rust-toolchain.toml`)
- [Docker Desktop](https://www.docker.com/products/docker-desktop/) (for QEMU test runner)

### First-time setup

```powershell
# Install bootimage tool
cargo install bootimage

# Build the Docker QEMU runner (once)
docker build -t rune-os-runner .
```

### Build

```powershell
cargo bootimage
```

Output: `target/x86_64-unknown-none/debug/bootimage-rune-os.bin`

### Test (run in QEMU via Docker)

```powershell
docker run --rm -v "${PWD}/target:/target" rune-os-runner
```

See [`docs/workflow.md`](docs/workflow.md) for full details and troubleshooting.

---

## Design Reference

- [Theseus OS](https://github.com/theseus-os/Theseus) — capability model and intralingual design inspiration
- [blog_os](https://os.phil-opp.com/) — Rust OS development reference
- [OSDev Wiki](https://wiki.osdev.org/) — x86 hardware reference
