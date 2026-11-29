#!/bin/sh
# Once ./build.sh calistir. OVMF yolu dagitima gore degisebilir.
qemu-system-x86_64 -m 512M \
  -bios /usr/share/ovmf/OVMF.fd \
  -drive format=raw,file=target/x86_64-unknown-none/release/kernel-uefi.img
