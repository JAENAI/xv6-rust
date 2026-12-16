// This file contains definitions for the
// x86 memory management unit (MMU).

// Eflags register
pub const FL_IF: u32 = 0x00000200; // Interrupt enable

// Control registers
pub const CR0_PE: u32 = 0x00000001; // Protection Enable
pub const CR0_WP: u32 = 0x00010000; // Write Protect
pub const CR0_PG: u32 = 0x80000000; // Paging

pub const CR4_PSE: u32 = 0x00000010; // Page Size Extension

// various segment selectors
pub const SEG_KCODE: u16 = 1; // kernel code
pub const SEG_KDATA: u16 = 2; // kernel data+stack
pub const SEG_UCODE: u16 = 3; // user code
pub const SEG_UDATA: u16 = 4; // user data+stack
pub const SEG_TSS: u16 = 5; // this process's task state

// cpu->gdt[NSEGS] gives us the above selectors

pub const NSEGS: usize = 6; // number of segments in GDT

#[repr(C)]
#ifndef __ASSEMBLER__
pub struct segdesc {
    pub lim_15_0: u16 = 16,
    pub base_15_0: u16 = 16,
    pub base_23_16: u8 = 8,
    pub type_: u8 = 4,
    pub s: u8 = 1,
    pub dpl: u8 = 2,
    pub p: u8 = 1,
    pub lim_19_16: u8 = 4,
    pub avl: u8 = 1,
    pub rsv1: u8 = 1,
    pub db: u8 = 1,
    pub g: u8 = 1,
    pub base_31_24: u8 = 8,
}
