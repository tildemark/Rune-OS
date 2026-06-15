# Rune OS — Master Roadmap & Task List

## Goal #1: True Microkernel Architecture
## Goal #2: Capability-Based Security (Rust ownership as capabilities — inspired by Theseus)
## Goal #3: First-Class Async/Await for Hardware

---

## ✅ Step 1 — "Hello World" Foundation (DONE)
- [x] Cargo.toml + bare-metal target (`x86_64-unknown-none`)
- [x] `#[no_std]` / `#[no_main]` + panic handler
- [x] `_start` entry point
- [x] VGA text buffer write (0xb8000)
- [x] UART serial output (COM1, 0x3F8)
- [x] QEMU test runner via Docker
- [x] `isa-debug-exit` for clean QEMU exit in tests
- [ ] Confirm serial boot output in terminal (in progress — QEMU lock issue being resolved)

---

## 🔲 Step 2 — CPU & Interrupt Infrastructure
*Everything the kernel needs before it can do anything useful.*

- [ ] **GDT** (Global Descriptor Table)
  - [ ] Kernel code/data segments
  - [ ] TSS (Task State Segment) for privilege switching
- [ ] **IDT** (Interrupt Descriptor Table)
  - [ ] CPU exception handlers (divide-by-zero, page fault, double fault, etc.)
  - [ ] Hardware IRQ stubs
  - [ ] `x86_64` crate or hand-rolled descriptors
- [ ] **PIC** programming (8259 remap IRQs 0–15 above CPU exceptions)
- [ ] **Timer interrupt** (IRQ0 / PIT at 100Hz tick)
- [ ] **Keyboard interrupt** (IRQ1 — first real I/O)
- [ ] Print panic info (exception type + register dump) to serial

---

## 🔲 Step 3 — Memory Management
*No dynamic allocation = no useful OS. This unlocks everything else.*

- [ ] **Physical memory map** from bootloader `BootInfo`
- [ ] **Frame allocator** — bitmap or linked-list based
  - [ ] `PhysFrame` type (takes inspiration from Theseus's typed physical frames)
  - [ ] `alloc_frame()` / `free_frame()` — ownership-based
- [ ] **Page table manipulation** (x86_64 4-level: PML4 → PDPT → PD → PT)
  - [ ] `map_page()` / `unmap_page()` / `translate()`
- [ ] **`MappedRegion` type** *(inspired by Theseus's `MappedPages`)*
  - [ ] Owning a `MappedRegion` = proof you have access to that virtual range
  - [ ] Dropping it = automatic unmap (RAII)
- [ ] **Kernel heap** (linked list allocator → later upgrade to slab)
  - [ ] `#[global_allocator]` impl
  - [ ] Enables `alloc` crate: `Box`, `Vec`, `String`, `Arc`

---

## 🔲 Step 4 — Microkernel Core (Goal #1)
*The kernel shrinks to its minimal surface: IPC + address spaces + scheduling.*

- [ ] **Task / Thread type**
  - [ ] `Task` struct with saved register state
  - [ ] Task states: Running, Ready, Blocked, Dead
  - [ ] Stack allocation from kernel heap
- [ ] **Scheduler** (cooperative first, then preemptive via timer IRQ)
  - [ ] Run queue (simple round-robin)
  - [ ] `yield()` / `block()` / `wake()`
- [ ] **Address Space** type
  - [ ] Each process owns its PML4 root
  - [ ] Kernel is mapped into every address space (upper half)
- [ ] **Synchronous IPC** (kernel-mediated message passing)
  - [ ] `send(endpoint, msg)` / `recv(endpoint) -> msg`
  - [ ] Zero-copy: transfer ownership of `MappedRegion` across address spaces
  - [ ] Endpoints as kernel objects (capability-gated in Step 5)

---

## 🔲 Step 5 — Capability-Based Security (Goal #2)
*Inspired by Theseus: encode access rights in Rust's type system. No ACL tables.*

> **Theseus insight**: Theseus represents resources (memory, devices, IRQs) as owned
> Rust types. You physically cannot use a resource without "holding" it. Rune OS
> adopts this for its capability model.

- [ ] **Capability types** — each is an owned Rust struct:
  - [ ] `MemoryCap` — right to map a physical frame range
  - [ ] `IrqCap(u8)` — right to register a handler for IRQ N
  - [ ] `IoCap { base: u16, size: u16 }` — right to use I/O port range
  - [ ] `EndpointCap` — right to send/recv on an IPC endpoint
- [ ] **Capability table** in each process (kernel-managed `Vec<CapSlot>`)
- [ ] **Delegation** = cloning a capability (if `Clone` is derived = delegatable)
- [ ] **Attenuation** = wrapping in a restricted newtype (e.g., `ReadOnlyCap<T>`)
- [ ] **Revocation** = `drop()` or explicit revoke from parent
- [ ] **System call gate** — all resource access goes through capability check
- [ ] **Device drivers as user-space tasks** holding `IoCap` + `IrqCap`

---

## 🔲 Step 6 — Async Hardware Executor (Goal #3)
*Interrupt-driven futures. Hardware I/O becomes `await`-able.*

> **Theseus insight**: Theseus doesn't fully leverage async. Rune OS goes further:
> hardware interrupts *are* `Future`s. The scheduler *is* the async executor.

- [ ] **Custom `Waker`** — IRQ fires → wakes a task
- [ ] **`InterruptFuture<const IRQ: u8>`** — `.await` suspends until that IRQ fires
  - [ ] `IrqCap` required to construct one (capability-gated)
- [ ] **`TimerFuture`** — `.await` suspends for N ticks (uses PIT/APIC)
- [ ] **Async executor** integrated with the scheduler
  - [ ] `spawn(async_task)` → creates a new runnable
  - [ ] Poll loop driven by the timer interrupt
- [ ] **Async device trait**:
  ```rust
  trait AsyncDevice {
      async fn read(&mut self, buf: &mut [u8]) -> Result<usize>;
      async fn write(&mut self, buf: &[u8]) -> Result<usize>;
  }
  ```
- [ ] **Async keyboard driver** (first real async device — IRQ1)
- [ ] **Async serial driver** (COM1, polled → IRQ-driven)

---

## 🔲 Step 7 — User Space
*First process outside the kernel.*

- [ ] **ELF loader** — parse + load user binary into new address space
- [ ] **User/kernel privilege separation** (ring 0 vs ring 3)
  - [ ] `SYSCALL`/`SYSRET` fast path
  - [ ] System call table (capability-checked)
- [ ] **First user process** — `init` that prints via IPC to a serial server
- [ ] **VFS skeleton** — file abstraction over IPC endpoints

---

## Reference: Theseus OS Patterns to Study
| What Theseus Does | Rune OS Equivalent |
|---|---|
| `MappedPages` — owned virtual memory | `MappedRegion` (Step 3) |
| Crate-level isolation | Capability-gated resources (Step 5) |
| Typed physical frames | `PhysFrame` owned type (Step 3) |
| No global mutable state | Enforced via Rust ownership throughout |
| Task management with invariants | `Task` with state machine types (Step 4) |
| No unsafe kernel-user boundary | Capability system replaces hardware ACLs (Step 5) |

**Theseus repo**: https://github.com/theseus-os/Theseus  
**Theseus subsystems to read**: memory, task, display, IPC

---

## Current Status
- **Active**: Step 1 (Hello World) — confirming QEMU serial output
- **Next up**: Step 2 (GDT + IDT)
