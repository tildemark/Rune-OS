# Rune OS — QEMU Test Runner
# This image is used ONLY for running the compiled .bin image in QEMU.
# Building is done locally with cargo bootimage.
#
# Usage:
#   docker build -t rune-os-runner .
#   docker run --rm -v "%cd%/target:/target" rune-os-runner

FROM ubuntu:24.04

RUN apt-get update && apt-get install -y \
    qemu-system-x86 \
    && rm -rf /var/lib/apt/lists/*

# The compiled bootimage will be mounted from the host at /target
WORKDIR /run

# Use a shell script so we can copy the binary to /tmp first.
# Docker Desktop on Windows uses SMB-backed volume mounts which don't support
# POSIX flock() — QEMU needs a real local file for its lock mechanism.
CMD cp /target/x86_64-unknown-none/debug/bootimage-rune-os.bin /tmp/rune-os.bin && \
    (sleep 2; echo "screendump /tmp/screen.ppm"; sleep 1; echo "quit") | qemu-system-x86_64 \
        -drive format=raw,file=/tmp/rune-os.bin \
        -device isa-debug-exit,iobase=0xf4,iosize=0x04 \
        -display none \
        -monitor stdio \
        -no-reboot && \
    cp /tmp/screen.ppm /target/screen.ppm
