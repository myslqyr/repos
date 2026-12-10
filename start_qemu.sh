#!/usr/bin/env fish

cargo build
# 把新编好的文件拷进虚拟启动盘
cp target/x86_64-unknown-uefi/debug/bootloader.efi esp/EFI/BOOT/BOOTX64.EFI

# 启动qemu
qemu-system-x86_64 \
  -drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
  -drive if=pflash,format=raw,file=build/OVMF_VARS_4M.fd \
  -drive format=raw,file=fat:rw:esp \
  -nographic