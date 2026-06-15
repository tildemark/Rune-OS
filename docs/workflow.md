# Rune OS — Developer Workflow

## Build (local, fast)
```powershell
cargo bootimage
```
Outputs: `target/x86_64-unknown-none/debug/bootimage-rune-os.bin`

---

## Test in QEMU via Docker

### First time — build the runner image (only needed once):
```powershell
docker build -t rune-os-runner .
```

### Every subsequent test run:
```powershell
docker run --rm -v "${PWD}/target:/target" rune-os-runner
```

This mounts your local `target/` folder into the container and runs QEMU against it.
Serial output (e.g. from future `port 0x3f8` writes) will appear in your terminal.

---

## Notes
- **No display**: QEMU runs headless. VGA output goes to `-serial stdio` for now.
- We'll add `-display sdl` or VNC later once we want to see the graphical VGA output live.
- The bootimage is never copied into Docker — only mounted read-only.
