// https://rustwiki.org/zh-CN/core/
use core::arch::asm;

// 向指定的硬件 I/O 端口写入 1 字节数据
// dx:16 位数据寄存器,用来存放 I/O 端口的地址（端口号）
pub unsafe fn outb(port: u16, val: u8) {
    unsafe {
        asm!(
            "out dx, al",
            in("dx") port,
            in("al") val,
            options(nomem, nostack, preserves_flags)
        );
    }
}

// 从指定的硬件 I/O 端口读取 1 字节（8 位） 数据到 CPU 中
pub unsafe fn inb(port: u16) -> u8 {
    let val: u8;
    unsafe {
        asm!(
            "in al, dx",
            in("dx") port,
            out("al") val,
            options(nomem, nostack, preserves_flags)
        );
    }
    val
}
