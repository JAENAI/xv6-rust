// This file contains definitions for the
// x86 memory management unit (MMU).

// Eflags register
pub(crate) const FL_IF: u32 = 0x00000200; // Interrupt enable

// Control registers
pub(crate) const CR0_PE: u32 = 0x00000001; // Protection Enable
pub(crate) const CR0_WP: u32 = 0x00010000; // Write Protect
pub(crate) const CR0_PG: u32 = 0x80000000; // Paging

pub(crate) const CR4_PSE: u32 = 0x00000010; // Page Size Extension

// various segment selectors
pub(crate) const SEG_KCODE: u16 = 1; // kernel code
pub(crate) const SEG_KDATA: u16 = 2; // kernel data+stack
pub(crate) const SEG_UCODE: u16 = 3; // user code
pub(crate) const SEG_UDATA: u16 = 4; // user data+stack
pub(crate) const SEG_TSS: u16 = 5; // this process's task state

// cpu->gdt[NSEGS] gives us the above selectors

pub(crate) const NSEGS: usize = 6; // number of segments in GDT

// Descriptor privilege levels.
pub(crate) const DPL_USER: u32 = 0x3;

// Application segment type bits.
pub(crate) const STA_X: u32 = 0x8; // Executable segment
pub(crate) const STA_W: u32 = 0x2; // Writable (non-executable segment)
pub(crate) const STA_R: u32 = 0x2; // Readable (executable segment)

// System segment type bits.
pub(crate) const STS_T32A: u32 = 0x9; // Available 32-bit TSS
pub(crate) const STS_IG32: u32 = 0xE; // 32-bit interrupt gate
pub(crate) const STS_TG32: u32 = 0xF; // 32-bit trap gate

// Page and address-manipulation constants.
pub(crate) const NPDENTRIES: u32 = 1024;
pub(crate) const NPTENTRIES: u32 = 1024;
pub(crate) const PGSIZE: u32 = 4096;

pub(crate) const PTXSHIFT: u32 = 12;
pub(crate) const PDXSHIFT: u32 = 22;

pub(crate) const PTE_P: u32 = 0x001;
pub(crate) const PTE_W: u32 = 0x002;
pub(crate) const PTE_U: u32 = 0x004;
pub(crate) const PTE_PS: u32 = 0x080;

pub(crate) type pte_t = u32;

#[inline]
pub(crate) const fn pdx(va: u32) -> u32 {
    (va >> PDXSHIFT) & 0x3ff
}

#[inline]
pub(crate) const fn ptx(va: u32) -> u32 {
    (va >> PTXSHIFT) & 0x3ff
}

#[inline]
pub(crate) const fn pgaddr(d: u32, t: u32, o: u32) -> u32 {
    (d << PDXSHIFT) | (t << PTXSHIFT) | o
}

#[inline]
pub(crate) const fn pgroundup(size: u32) -> u32 {
    (size + PGSIZE - 1) & !(PGSIZE - 1)
}

#[inline]
pub(crate) const fn pgrounddown(address: u32) -> u32 {
    address & !(PGSIZE - 1)
}

#[inline]
pub(crate) const fn pte_addr(pte: u32) -> u32 {
    pte & !0xfff
}

#[inline]
pub(crate) const fn pte_flags(pte: u32) -> u32 {
    pte & 0xfff
}

/// A 64-bit x86 segment descriptor.
///
/// The value is packed in the format consumed by the hardware.  Accessing
/// individual fields through methods keeps the layout explicit while avoiding
/// implementation-defined C-style bit-field behavior.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct segdesc {
    bits: u64,
}

impl segdesc {
    #[inline]
    pub(crate) const fn from_bits(bits: u64) -> Self {
        Self { bits }
    }

    #[inline]
    pub(crate) const fn bits(self) -> u64 {
        self.bits
    }

    pub(crate) const fn lim_15_0(self) -> u16 {
        (self.bits & 0xffff) as u16
    }

    pub(crate) const fn base_15_0(self) -> u16 {
        ((self.bits >> 16) & 0xffff) as u16
    }

    pub(crate) const fn base_23_16(self) -> u8 {
        ((self.bits >> 32) & 0xff) as u8
    }

    pub(crate) const fn type_(self) -> u8 {
        ((self.bits >> 40) & 0xf) as u8
    }

    pub(crate) const fn s(self) -> u8 {
        ((self.bits >> 44) & 1) as u8
    }

    pub(crate) const fn dpl(self) -> u8 {
        ((self.bits >> 45) & 3) as u8
    }

    pub(crate) const fn p(self) -> u8 {
        ((self.bits >> 47) & 1) as u8
    }

    pub(crate) const fn lim_19_16(self) -> u8 {
        ((self.bits >> 48) & 0xf) as u8
    }

    pub(crate) const fn avl(self) -> u8 {
        ((self.bits >> 52) & 1) as u8
    }

    pub(crate) const fn rsv1(self) -> u8 {
        ((self.bits >> 53) & 1) as u8
    }

    pub(crate) const fn db(self) -> u8 {
        ((self.bits >> 54) & 1) as u8
    }

    pub(crate) const fn g(self) -> u8 {
        ((self.bits >> 55) & 1) as u8
    }

    pub(crate) const fn base_31_24(self) -> u8 {
        ((self.bits >> 56) & 0xff) as u8
    }
}

/// Normal 4-Kbyte-granular segment descriptor (`SEG`).
#[inline]
pub(crate) const fn seg(type_: u32, base: u32, limit: u32, dpl: u32) -> segdesc {
    let bits =
        ((limit >> 12) & 0xffff) as u64
        | ((base & 0xffff) as u64) << 16
        | (((base >> 16) & 0xff) as u64) << 32
        | ((type_ & 0xf) as u64) << 40
        | 1u64 << 44
        | ((dpl & 3) as u64) << 45
        | 1u64 << 47
        | (((limit >> 28) & 0xf) as u64) << 48
        | 1u64 << 54
        | 1u64 << 55
        | (((base >> 24) & 0xff) as u64) << 56;

    segdesc::from_bits(bits)
}

/// Byte-granular 16-bit segment descriptor (`SEG16`).
#[inline]
pub(crate) const fn seg16(type_: u32, base: u32, limit: u32, dpl: u32) -> segdesc {
    let bits =
        (limit & 0xffff) as u64
        | ((base & 0xffff) as u64) << 16
        | (((base >> 16) & 0xff) as u64) << 32
        | ((type_ & 0xf) as u64) << 40
        | 1u64 << 44
        | ((dpl & 3) as u64) << 45
        | 1u64 << 47
        | (((limit >> 16) & 0xf) as u64) << 48
        | 1u64 << 54
        | (((base >> 24) & 0xff) as u64) << 56;

    segdesc::from_bits(bits)
}

/// 32-bit task state segment format.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct taskstate {
    pub(crate) link: u32,
    pub(crate) esp0: u32,
    pub(crate) ss0: u16,
    pub(crate) padding1: u16,
    pub(crate) esp1: u32,
    pub(crate) ss1: u16,
    pub(crate) padding2: u16,
    pub(crate) esp2: u32,
    pub(crate) ss2: u16,
    pub(crate) padding3: u16,
    pub(crate) cr3: u32,
    pub(crate) eip: u32,
    pub(crate) eflags: u32,
    pub(crate) eax: u32,
    pub(crate) ecx: u32,
    pub(crate) edx: u32,
    pub(crate) ebx: u32,
    pub(crate) esp: u32,
    pub(crate) ebp: u32,
    pub(crate) esi: u32,
    pub(crate) edi: u32,
    pub(crate) es: u16,
    pub(crate) padding4: u16,
    pub(crate) cs: u16,
    pub(crate) padding5: u16,
    pub(crate) ss: u16,
    pub(crate) padding6: u16,
    pub(crate) ds: u16,
    pub(crate) padding7: u16,
    pub(crate) fs: u16,
    pub(crate) padding8: u16,
    pub(crate) gs: u16,
    pub(crate) padding9: u16,
    pub(crate) ldt: u16,
    pub(crate) padding10: u16,
    pub(crate) t: u16,
    pub(crate) iomb: u16,
}

/// A 64-bit x86 interrupt/trap gate descriptor.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct gatedesc {
    bits: u64,
}

impl gatedesc {
    pub(crate) const fn from_bits(bits: u64) -> Self {
        Self { bits }
    }

    pub(crate) const fn bits(self) -> u64 {
        self.bits
    }

    pub(crate) const fn off_15_0(self) -> u16 {
        (self.bits & 0xffff) as u16
    }

    pub(crate) const fn cs(self) -> u16 {
        ((self.bits >> 16) & 0xffff) as u16
    }

    pub(crate) const fn args(self) -> u8 {
        ((self.bits >> 32) & 0x1f) as u8
    }

    pub(crate) const fn rsv1(self) -> u8 {
        ((self.bits >> 37) & 7) as u8
    }

    pub(crate) const fn type_(self) -> u8 {
        ((self.bits >> 40) & 0xf) as u8
    }

    pub(crate) const fn s(self) -> u8 {
        ((self.bits >> 44) & 1) as u8
    }

    pub(crate) const fn dpl(self) -> u8 {
        ((self.bits >> 45) & 3) as u8
    }

    pub(crate) const fn p(self) -> u8 {
        ((self.bits >> 47) & 1) as u8
    }

    pub(crate) const fn off_31_16(self) -> u16 {
        ((self.bits >> 48) & 0xffff) as u16
    }
}

/// Set up an interrupt or trap gate.
///
/// `istrap == true` creates a trap gate (STS_TG32); otherwise this creates
/// an interrupt gate (STS_IG32).  Interrupt gates clear IF automatically,
/// while trap gates leave it alone.
#[inline]
pub(crate) const fn setgate(
    istrap: bool,
    sel: u16,
    off: u32,
    dpl: u32,
) -> gatedesc {
    let type_ = if istrap { STS_TG32 } else { STS_IG32 };
    let bits =
        (off & 0xffff) as u64
        | (sel as u64) << 16
        | ((type_ & 0xf) as u64) << 40
        | ((dpl & 3) as u64) << 45
        | 1u64 << 47
        | (((off >> 16) & 0xffff) as u64) << 48;

    gatedesc::from_bits(bits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_address_helpers() {
        let va = 0x80412345;
        assert_eq!(pdx(va), 0x201);
        assert_eq!(ptx(va), 0x12);
        assert_eq!(pgaddr(0x201, 0x412 & 0x3ff, 0x345), va);
        assert_eq!(pgroundup(4097), 8192);
        assert_eq!(pgrounddown(4097), 4096);
        assert_eq!(pte_addr(0x12345), 0x12000);
        assert_eq!(pte_flags(0x12345), 0x345);
    }

    #[test]
    fn segment_descriptors_pack_fields() {
        let desc = seg(STA_X | STA_R, 0x12345678, u32::MAX, DPL_USER);
        assert_eq!(desc.base_15_0(), 0x5678);
        assert_eq!(desc.base_23_16(), 0x34);
        assert_eq!(desc.base_31_24(), 0x12);
        assert_eq!(desc.lim_19_16(), 0xf);
        assert_eq!(desc.dpl(), DPL_USER as u8);
        assert_eq!(desc.g(), 1);
        assert_eq!(desc.db(), 1);

        let desc16 = seg16(STA_W, 0x12345678, 0x12345, DPL_USER);
        assert_eq!(desc16.lim_15_0(), 0x2345);
        assert_eq!(desc16.lim_19_16(), 0x1);
        assert_eq!(desc16.g(), 0);
    }

    #[test]
    fn gate_and_hardware_struct_sizes() {
        let interrupt = setgate(false, SEG_KCODE, 0x12345678, DPL_USER);
        assert_eq!(interrupt.off_15_0(), 0x5678);
        assert_eq!(interrupt.cs(), SEG_KCODE);
        assert_eq!(interrupt.type_(), STS_IG32 as u8);
        assert_eq!(interrupt.p(), 1);
        assert_eq!(interrupt.off_31_16(), 0x1234);

        assert_eq!(core::mem::size_of::<segdesc>(), 8);
        assert_eq!(core::mem::size_of::<gatedesc>(), 8);
        assert_eq!(core::mem::size_of::<taskstate>(), 104);
    }
}
