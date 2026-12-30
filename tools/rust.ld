/* O ld PE recebe a saída ELF parcial com as seções agrupadas como no app em C. */
SECTIONS {
    .text : { *(.text .text.*) }
    .rodata : { *(.rodata .rodata.*) }
    .data : { *(.data .data.*) }
    .bss : { *(.bss .bss.*) }
    .note.GNU-stack 0 : { *(.note.GNU-stack) }
    /DISCARD/ : { *(.eh_frame*) *(.comment*) *(.note*) *(.llvm_addrsig) }
}
