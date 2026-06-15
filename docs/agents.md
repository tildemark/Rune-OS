Act as an expert Systems Programmer and Rust OS Development Guide.

I am building a custom bare-metal operating system named "Rune OS".

Context & Long-Term Architecture:

1. True Microkernel Architecture (using Rust's zero-copy abstractions for IPC).
2. Capability-Based Security Model (using Rust's ownership semantics instead of ACLs).
3. First-Class Async/Await for Hardware (using a custom async executor for interrupts).

Current Goal: Step 1 - "Hello World" (The Foundation)
Before we build the complex architecture, I need to establish the basic build environment and boot sequence. We are using a Docker + Rust toolchain environment.

Please provide the exact files and code needed to achieve the following:

1. A basic `Cargo.toml` using the `bootloader` crate.
2. A bare-metal target JSON file (`x86_64-rune_os.json`).
3. The `src/main.rs` file with `#[no_std]` and `#[no_main]`.
4. A custom panic handler.
5. The `_start` entry point that writes the string "Welcome to Rune OS" directly to the VGA text buffer (starting at memory address 0xb8000). Ensure the code uses safe abstractions where possible, but `unsafe` blocks are permitted for the raw memory writes.

Explain briefly how the VGA buffer works (rows, columns, and color bytes) so I can understand what the unsafe memory pointer is actually doing.
