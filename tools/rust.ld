/* Agrupa as seções do núcleo ELF para os testes de integração no Linux. */
SECTIONS {
    .text : { *(.text .text.*) }
    .rodata : { *(.rodata .rodata.*) }
    .data : { *(.data .data.*) }
    .bss : { *(.bss .bss.*) }
    .note.GNU-stack 0 : { *(.note.GNU-stack) }
    /DISCARD/ : { *(.eh_frame*) *(.comment*) *(.note*) *(.llvm_addrsig) }
}
