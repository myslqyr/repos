use crate::assembly::*;

pub fn serial_write_byte(b: u8) {
    unsafe {
        // COM1 数据端口是 0x3F8，状态端口是 0x3F8 + 5
        // 发字节前先等发送缓冲区空闲
        while (inb(0x3F8 + 5) & 0x20) == 0 {}
        outb(0x3F8, b);
    }
}

pub fn serial_write_str(s: &str) {
    for b in s.bytes() {
        serial_write_byte(b);
    }
}
