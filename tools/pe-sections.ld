/* Agrupa os objetos ELF em seções convencionais antes do link PE32+.
   Os objetos dos testes Linux conservam a nota GNU-stack não executável. */
SECTIONS {
    .text : { *(.text .text.*) }
    .rdata : { *(.rodata .rodata.* .rdata .rdata.*) }
    .data : { *(.data .data.*) }
    .bss : { *(.bss .bss.*) *(COMMON) }
    /DISCARD/ : { *(.eh_frame*) *(.comment*) *(.note*) *(.llvm_addrsig) }
}
