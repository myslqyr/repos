ENTRY(kernel_main)

SECTIONS
{
    /* 先将内核加载在物理地址 16 MiB 处，避开低端内存和 OVMF 常用区域 */
    . = 0x1000000;

    .text : ALIGN(4K) {
        *(.text .text.*)
    }

    .rodata : ALIGN(4K) {
        *(.rodata .rodata.*)
    }

    .data : ALIGN(4K) {
        *(.data .data.*)
    }

    .bss : ALIGN(4K) {
        *(.bss .bss.*)
        *(COMMON)
    }

    /DISCARD/ : {
        *(.eh_frame*)
        *(.note*)
    }
}
