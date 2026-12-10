#!/usr/bin/env fish

# 编译 bootloader（编译失败则立即退出，避免启动旧镜像）
cargo build -p bootloader; or exit 1

# 自动准备 esp 和 build 目录
mkdir -p esp/EFI/BOOT build
if not test -f build/OVMF_VARS_4M.fd
    cp /usr/share/OVMF/OVMF_VARS_4M.fd build/OVMF_VARS_4M.fd
end

# 把新编好的文件拷进虚拟启动盘
cp target/x86_64-unknown-uefi/debug/bootloader.efi esp/EFI/BOOT/BOOTX64.EFI

# 启动 QEMU
qemu-system-x86_64 \
  -drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
  -drive if=pflash,format=raw,file=build/OVMF_VARS_4M.fd \
  -drive format=raw,file=fat:rw:esp \
  -nographic
