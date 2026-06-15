# Rune OS — Architecture & Design Decisions

This document captures the key architectural decisions, their rationale, and the
lessons learned during development. It is a living document — update it whenever
a significant decision is made.

---

## Core Philosophy

Rune OS is an experiment in **intralingual OS design**: using Rust's type system and
ownership semantics to enforce OS invariants at *compile time* instead of runtime.

The guiding principle, borrowed from Theseus OS:
> *"If you can hold it, you can use it. If you drop it, you lose it."*

Every resource — a physical memory frame, an IRQ line, an I/O port range — is
represented as an owned Rust type. Holding the type is proof of authorization.

---

## Decision Log

### ADR-001: Target — `x86_64-unknown-none` over custom JSON

**Context**: The original plan used a custom target JSON file (`x86_64-rune_os.json`)
matching the blog_os tutorial setup.

**Problem**: Rust nightly 1.98.0 (June 2026) requires `-Zjson-target-spec` to use
`.json` target files. The `bootimage 0.10.4` tool calls cargo internally and does not
pass this flag, making it incompatible with current nightly.

**Decision**: Switch to the built-in `x86_64-unknown-none` tier-2 target.

**Consequences**:
- ✅ No `-Z` flags needed — just works with `bootimage`
- ✅ `disable_redzone` is already `true` in this target
- ✅ Future-proof (maintained by the Rust compiler team)
- ✅ Removed `x86_64-rune_os.json` dependency
- ⚠️  Some features differ (e.g., `soft-float` not available as a named feature)

**SIMD disable**: Applied via `.cargo/config.toml` rustflags:
```toml
rustflags = ["-C", "target-feature=-sse,-sse2,-sse3,-ssse3,-sse4.1,-sse4.2,-avx,-avx2"]
```
Rationale: The kernel cannot save/restore SIMD registers on interrupts without an OS
to help. Disabling them forces the compiler not to generate SIMD instructions.

---

### ADR-002: Docker for QEMU, local toolchain for builds

**Decision**: Split the development environment:
- **Build**: Local Rust nightly toolchain (fast iteration, no overhead)
- **Test**: Docker container running QEMU (no QEMU install on Windows host)

**Workflow**:
```
cargo bootimage          →  produces .bin on host
docker run rune-os-runner →  mounts .bin, runs QEMU
```

**Problem encountered**: Docker Desktop on Windows mounts volumes using SMB-backed
storage. QEMU uses `flock()` POSIX file locks when opening disk images, which are
not supported over SMB.

**Solution**: The Dockerfile `CMD` copies the `.bin` to `/tmp/rune-os.bin` inside
the container (local ext4 filesystem) before passing it to QEMU:
```dockerfile
CMD cp /target/.../bootimage-rune-os.bin /tmp/rune-os.bin && \
    qemu-system-x86_64 -drive format=raw,file=/tmp/rune-os.bin ...
```

---

### ADR-003: `isa-debug-exit` for clean QEMU exits in tests

**Decision**: Add QEMU's `isa-debug-exit` device (`-device isa-debug-exit,iobase=0xf4,iosize=0x04`).

**Rationale**: Without an exit mechanism, QEMU runs forever after the kernel halts.
This makes automated testing impossible (you can't tell pass from hang).

**Usage in kernel**:
```rust
const QEMU_EXIT_PORT: u16 = 0xf4;

fn qemu_exit(code: u32) -> ! {
    unsafe { core::arch::asm!("out dx, eax", in("dx") QEMU_EXIT_PORT, in("eax") code) }
    loop { x86_hlt(); }
}

// Success: exit code (0x31 << 1) | 1 = 99
qemu_exit(0x31);
```

**Note**: QEMU exit code = `(written_value << 1) | 1`. Use `0x31` for a clear
"success" sentinel (99) that won't collide with `0` or `1`.

---

### ADR-004: `write_volatile` for VGA buffer writes

**Rationale**: The compiler may optimize away writes to memory that nothing in the
Rust program ever reads back. The VGA buffer is read by hardware, not by Rust.
`write_volatile` prevents this optimization.

```rust
VGA_BUFFER.add(offset).write_volatile(byte);
VGA_BUFFER.add(offset + 1).write_volatile(COLOR_WHITE_ON_BLACK);
```

---

### ADR-005: Capability model — Rust ownership as capabilities (planned, Step 5)

**Inspiration**: Theseus OS's `MappedPages` type — owning the struct = owning the
memory region. You cannot access memory without holding the `MappedPages` value.

**Rune OS plan**:
- Each resource type (memory frame, IRQ line, I/O port range) is an owned struct
- `PhysFrame` — owns a physical memory page
- `MappedRegion` — owns a virtual→physical mapping (RAII unmap on drop)
- `IrqCap(u8)` — right to register a handler for that IRQ
- `IoCap { base, size }` — right to use that I/O port range
- `EndpointCap` — right to send/recv on an IPC endpoint

**Key properties**:
| Operation | Rust mechanism |
|---|---|
| Grant access | Transfer ownership (`move`) |
| Delegate | `Clone` (if allowed) |
| Restrict | Wrap in narrower newtype |
| Revoke | `drop()` |
| Audit | Rust borrow checker (compile time) |

---

### ADR-006: Async/await as the interrupt model (planned, Step 6)

**Inspiration**: Standard OS design polls or uses callbacks for hardware events.
Rust's async/await gives us a structured, composable alternative.

**Design**:
```rust
// Hardware interrupt becomes a Future
let key = InterruptFuture::<1>::new(irq_cap).await; // IRQ1 = keyboard

// Timer becomes a Future
TimerFuture::new(100).await; // wait 100ms

// Device I/O is async
let n = serial.read(&mut buf).await?;
```

**Mechanism**:
- Interrupt fires → sets `Waker` → scheduler polls the waiting `Future`
- The scheduler loop IS the async executor
- `IrqCap` is required to construct `InterruptFuture` (capability-gated)

---

## Key x86_64 Hardware Notes

### VGA Text Buffer (0xb8000)
- 80 columns × 25 rows = 2000 cells
- Each cell: 2 bytes — `[ASCII, color_attribute]`
- Color byte: high nibble = background, low nibble = foreground
- `0x0F` = white on black

### UART Serial (COM1, port 0x3F8)
- Write byte to port 0x3F8 = transmit character
- QEMU's `-serial stdio` routes COM1 to stdout
- No UART init needed for QEMU basic output

### x86 `hlt` Instruction
- Halts the CPU until the next interrupt fires
- Use instead of busy-spinning in idle loops (saves power, reduces thermal load)

### Red Zone (x86_64 ABI)
- The System V ABI reserves 128 bytes below RSP as a "red zone" for leaf functions
- On a hardware interrupt, the CPU saves state to the current stack — if the red zone
  is in use, this corrupts data
- Kernels must disable it: our target (`x86_64-unknown-none`) does this by default

---

## Reference Links

| Resource | URL |
|----------|-----|
| Theseus OS repo | https://github.com/theseus-os/Theseus |
| Theseus design book | https://theseus-os.github.io/Theseus/book |
| blog_os (Phil Oppermann) | https://os.phil-opp.com |
| OSDev Wiki — x86 | https://wiki.osdev.org |
| bootloader 0.9 crate | https://crates.io/crates/bootloader/0.9.34 |
| x86_64 crate | https://crates.io/crates/x86_64 |
