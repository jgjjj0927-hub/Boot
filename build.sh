#!/usr/bin/env bash
set -euo pipefail

cargo build --release --target x86_64-unknown-uefi
cp target/x86_64-unknown-uefi/release/wormbios.efi ./wormbios.efi

echo "[*] wormbios.efi собран"
