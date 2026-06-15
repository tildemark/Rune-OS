# Rune OS — Full Development Roadmap

**Three long-term architectural goals:**
1. True Microkernel Architecture (zero-copy IPC via Rust ownership)
2. Capability-Based Security (Rust owned types as capabilities — inspired by Theseus OS)
3. First-Class Async/Await for Hardware (interrupts as Futures)

---

## ✅ Step 1 — "Hello World" Foundation
**Goal**: Establish the build pipeline and prove the kernel can boot and output text.

### Completed
- `Cargo.toml` — bare-metal project, `bootloader 0.9`, `panic = "abort"`
- `rust-toolchain.toml` — nightly + `rust-src` + `llvm-tools-preview`
- `.cargo/config.toml` — `x86_64-unknown-none` target, SIMD disabled via rustflags, `build-std`
- `src/main.rs`:
  - `#[no_std]` / `#[no_main]`
  - Panic handler (serial output + VGA + hlt loop)
  - `_start` entry point
  - VGA text buffer writer (0xb8000, white on black)
  - UART serial writer (COM1, port 0x3F8)
  - `isa-debug-exit` support (port 0xf4 → QEMU exits with code 99)
- `Dockerfile` — Ubuntu 24.04 + QEMU, copies `.bin` to `/tmp` to avoid Windows flock issue
- `docs/workflow.md` — build & test instructions

### Known Issues / TODOs
- Serial output not yet confirmed visible in terminal (Docker Desktop PTY issue on Windows)
- `x86_64-rune_os.json` file still present in repo (unused — can delete)

---

## 🔲 Step 2 — CPU & Interrupt Infrastructure
**Goal**: Set up the CPU descriptor tables and enable hardware interrupts.

### Why this is needed
Without an IDT, any hardware exception (page fault, divide-by-zero) causes a
**triple fault** → instant system reset. Without the GDT, we can't switch privilege
levels (ring 0 → ring 3) needed for user space.

### Tasks
- [ ] Add `x86_64` crate to `Cargo.toml`
- [ ] **GDT** (Global Descriptor Table)
  - [ ] Kernel code segment (64-bit, ring 0)
  - [ ] Kernel data segment
  - [ ] TSS (Task State Segment) — needed for stack switching on exceptions
  - [ ] Load with `lgdt` + `ltr`
- [ ] **IDT** (Interrupt Descriptor Table)
  - [ ] CPU exception handlers (at minimum: #DE, #PF, #DF, #GP)
  - [ ] Double fault on a separate stack (via TSS IST entry)
  - [ ] Hardware IRQ stubs (32–47)
  - [ ] Load with `lidt`
- [ ] **PIC** (8259 Programmable Interrupt Controller)
  - [ ] Remap master PIC to IRQ 32–39, slave to 40–47
  - [ ] Unmask timer (IRQ0) and keyboard (IRQ1)
  - [ ] EOI (End of Interrupt) signal handling
- [ ] **Timer interrupt** (IRQ0 / PIT at ~100 Hz)
  - [ ] Increment a global tick counter
  - [ ] Print tick count via serial (confirms interrupts work)
- [ ] **Keyboard interrupt** (IRQ1)
  - [ ] Read scan code from port 0x60
  - [ ] Print scan code via serial

### File plan
```
src/
├── main.rs         (entry, init sequence)
├── gdt.rs          (GDT + TSS)
├── interrupts.rs   (IDT + exception handlers)
└── pic.rs          (8259 PIC driver)
```

---

## 🔲 Step 3 — Memory Management
**Goal**: Dynamic allocation and safe memory abstractions.

### Why this is needed
No `alloc` crate = no `Vec`, `Box`, `Arc`. The kernel cannot do anything dynamic
without a heap. The heap itself needs virtual memory management.

### Tasks
- [ ] **Physical memory map** — parse `BootInfo` memory regions from bootloader
- [ ] **Frame allocator**
  - [ ] `PhysFrame` — owned type representing one 4KiB physical page
  - [ ] Bitmap allocator over usable physical ranges
  - [ ] `alloc_frame() -> Option<PhysFrame>`
  - [ ] `free_frame(PhysFrame)` — ownership = proof of exclusive access
- [ ] **Page table manipulation** (x86_64 4-level paging)
  - [ ] Walk PML4 → PDPT → PD → PT
  - [ ] `map_page(virt, phys, flags)`
  - [ ] `unmap_page(virt) -> PhysFrame` (returns frame ownership)
  - [ ] `translate(virt) -> Option<PhysAddr>`
- [ ] **`MappedRegion` type** *(core capability primitive)*
  - [ ] Struct wrapping a virtual address range
  - [ ] `Drop` impl unmaps the pages and returns frames to allocator
  - [ ] Cannot be copied — ownership = exclusive access
- [ ] **Kernel heap**
  - [ ] Linked-list allocator (simple, correct)
  - [ ] `#[global_allocator]` impl
  - [ ] Enables `extern crate alloc`

### File plan
```
src/
├── memory/
│   ├── mod.rs        (MemoryManager, init)
│   ├── frame.rs      (PhysFrame, FrameAllocator)
│   ├── paging.rs     (page table walk, map/unmap)
│   ├── region.rs     (MappedRegion — RAII virtual memory)
│   └── heap.rs       (linked list heap allocator)
```

---

## 🔲 Step 4 — Microkernel Core
**Goal**: Minimal kernel — address spaces, tasks, synchronous IPC.

### Design
The kernel provides exactly three services:
1. **Address space management** — create/destroy virtual address spaces
2. **Thread scheduling** — run tasks, preempt on timer IRQ
3. **IPC** — synchronous message passing between tasks

Everything else (device drivers, file systems) runs in user-space tasks.

### Tasks
- [ ] **`Task` type**
  - [ ] Saved register state (`RIP`, `RSP`, `RBP`, general purpose, `RFLAGS`)
  - [ ] Kernel stack (allocated from heap)
  - [ ] State machine: `Running | Ready | Blocked(endpoint) | Dead`
- [ ] **Scheduler**
  - [ ] Run queue (VecDeque of `Ready` tasks)
  - [ ] `switch_to(task)` — save current, restore next (context switch in assembly)
  - [ ] Preemption: timer IRQ triggers `schedule()`
- [ ] **Address Space**
  - [ ] Wraps a PML4 (owns the root frame)
  - [ ] Kernel upper-half mapped into every space
  - [ ] `create()` / `destroy()`
- [ ] **IPC endpoints**
  - [ ] `Endpoint` kernel object — a rendezvous point
  - [ ] `send(endpoint, message)` — blocks sender until receiver is ready
  - [ ] `recv(endpoint) -> message` — blocks receiver until sender arrives
  - [ ] Zero-copy option: transfer `MappedRegion` ownership across address spaces

### File plan
```
src/
├── task/
│   ├── mod.rs        (Task type, state machine)
│   ├── scheduler.rs  (run queue, context switch)
│   └── switch.s      (assembly context switch)
├── ipc/
│   ├── mod.rs        (Endpoint, message types)
│   └── transfer.rs   (zero-copy MappedRegion transfer)
```

---

## 🔲 Step 5 — Capability-Based Security
**Goal**: Replace all ad-hoc resource access with typed, owned capabilities.

### Inspiration from Theseus OS
Theseus uses Rust's `MappedPages` type as a memory capability:
- Owning the struct = proof of access right
- Dropping it = automatic cleanup
- Cannot use memory you don't own

Rune OS extends this to all kernel resources.

### Capability Types
```rust
struct MemoryCap(MappedRegion);           // Right to access a virtual range
struct PhysFrame(PhysAddr);               // Right to a physical page
struct IrqCap(u8);                        // Right to handle IRQ N
struct IoCap { base: u16, size: u16 }    // Right to use I/O port range
struct EndpointCap(Arc<Endpoint>);        // Right to IPC on endpoint
```

### Operations
| Operation | Rust Mechanism |
|---|---|
| Use resource | Hold owned type |
| Grant access | Transfer ownership (`move`) |
| Delegate | `Clone` (if capability is delegatable) |
| Restrict | Wrap in narrower newtype (`ReadOnlyCap<T>`) |
| Revoke | `drop()` or explicit kernel call |

### Tasks
- [ ] Define all capability types
- [ ] `CapabilityTable` per process — `Vec<Box<dyn AnyCapability>>`
- [ ] System call: `grant_cap(task, cap_slot)` — moves cap between tables
- [ ] System call: `derive_cap(cap_slot, restrictions)` — attenuated delegation
- [ ] Device driver servers: hold `IrqCap` + `IoCap` only for their device
- [ ] Audit: compiler enforces that you can't forge a capability

---

## 🔲 Step 6 — Async Hardware Executor
**Goal**: Hardware interrupts become `Future`s. `await` suspends until IRQ fires.

### Design
```rust
// Kernel init spawns the async runtime
executor::spawn(keyboard_driver());
executor::spawn(serial_driver());
executor::run(); // drives the async event loop

// Keyboard driver (runs as a task)
async fn keyboard_driver() {
    let irq = InterruptFuture::<1>::new(irq_cap); // IRQ1
    loop {
        irq.await;  // suspends until keyboard interrupt fires
        let scancode = read_port(0x60);
        process_scancode(scancode).await;
    }
}
```

### Tasks
- [ ] **Custom `RawWaker` / `Waker`**
  - [ ] `wake()` moves a `TaskId` into the scheduler's ready queue
- [ ] **`InterruptFuture<const IRQ: u8>`**
  - [ ] Registers `Waker` in a global IRQ waker table
  - [ ] IRQ handler fires → calls `waker.wake()`
  - [ ] `Poll::Pending` until IRQ fires, then `Poll::Ready`
  - [ ] Requires `IrqCap` (capability-gated)
- [ ] **`TimerFuture`** — resolves after N scheduler ticks
- [ ] **Async executor** — integrated with scheduler
  - [ ] `spawn(Future)` → creates `Task` with the future pinned inside
  - [ ] Each scheduler tick polls all ready futures
- [ ] **Async trait** for devices: `async fn read()`, `async fn write()`
- [ ] **First async drivers**: keyboard (IRQ1), serial (IRQ4/IRQ3)

---

## 🔲 Step 7 — User Space
**Goal**: First process running outside the kernel (ring 3).

### Tasks
- [ ] **ELF loader** — parse ELF64, load segments into new address space
- [ ] **Ring 3 task creation**
  - [ ] Separate user stack in user address space
  - [ ] `SYSCALL`/`SYSRET` entry point
- [ ] **System call table** — capability-checked dispatch
- [ ] **`init` process** — the first user binary
  - [ ] Receives handles to serial endpoint and keyboard endpoint via IPC
  - [ ] Prints "Hello from user space" via serial server
- [ ] **VFS skeleton** — file descriptor abstraction over IPC endpoints

---

## Theseus OS — Key Patterns to Study

| Theseus Concept | Location | Rune OS Equivalent |
|---|---|---|
| `MappedPages` | `kernel/memory/src/lib.rs` | `MappedRegion` (Step 3) |
| `PhysicalMemoryRegion` | `kernel/memory/src/` | `PhysFrame` (Step 3) |
| Task state machine | `kernel/task/src/lib.rs` | `Task` enum (Step 4) |
| IPC / channel types | `kernel/channel/src/` | `Endpoint` (Step 4) |
| IRQ handling | `kernel/interrupts/src/` | `InterruptFuture` (Step 6) |
| No global mutable state | throughout | enforced by Rust ownership |

**Reference**: https://github.com/theseus-os/Theseus
