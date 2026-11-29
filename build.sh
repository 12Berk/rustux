#!/bin/sh
set -e
cargo build -p kernel --target x86_64-unknown-none --release
cargo run -p builder --release -- target/x86_64-unknown-none/release/kernel
echo "Imaj: target/x86_64-unknown-none/release/kernel-uefi.img"
