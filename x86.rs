use std::arch::asm;

pub(crate) fn inb(port: u16) -> u8 {
    let mut data: u8;
    unsafe {
        asm!("in al, dx", in("dx") port, out("al") data);
    }
    data
}

pub(crate) fn outb(port: u16, data: u8) {
    unsafe {
        asm!("out dx, al", in("dx") port, in("al") data);
    }
}

pub(crate) fn insl(port: u16, dst: *mut u32, count: usize) {
    unsafe {
        asm!("cld; rep insl", in("dx") port, in("edi") dst, in("ecx") count);   
    }
}

pub(crate) fn stosb(dst: *mut u8, data: u8, count: usize) {
    unsafe {
        asm!("cld; rep stosb", in("edi") dst, in("al") data, in("ecx") count);
    }
}

pub(crate) fn outw(port: u16, data: u16) {
    unsafe {
        asm!("out dx, ax", in("dx") port, in("ax") data);
    }
}

pub(crate) fn outsl(port: u16, src: *const u32, count: usize) {
    unsafe {
        asm!("cld; rep outsl", in("dx") port, in("esi") src, in("ecx") count);
    }
}

pub(crate) fn stosl(dst: *mut u32, data: u32, count: usize) {
    unsafe {
        asm!("cld; rep stosl", in("edi") dst, in("eax") data, in("ecx") count);
    }
}

pub(crate) fn lgdt(gdtr: *const u16, size: usize) {
    unsafe {
        let pd: *const [u16; 3] = gdtr.cast();
        pd[0] = size as u16 - 1;
        pd[1] = gdtr as u16;
        pd[2] = (gdtr as u32 >> 16) as u16;
        asm!("lgdt [{}]", in(reg) pd);
    }
}

pub(crate) fn lidt(idtr: *const u16, size: usize) {
    unsafe {
        let pd: *const [u16; 3] = idtr.cast();
        pd[0] = size as u16 - 1;
        pd[1] = idtr as u16;
        pd[2] = (idtr as u32 >> 16) as u16;
        asm!("lidt [{}]", in(reg) pd);
    }
}

pub(crate) fn ltr(selector: u16) {
    unsafe {
        asm!("ltr {}", in(reg) selector);
    }
}

pub(crate) fn readeflags() -> u32 {
    let eflags: u32;
    unsafe {
        asm!("pushfd; pop {}", out(reg) eflags);
    }
    eflags
}

pub(crate) fn loadgs(selector: u16) {
    unsafe {
        asm!("mov gs, {}", in(reg) selector);
    }
}

pub(crate) fn cli() {
    unsafe {
        asm!("cli");
    }
}

pub(crate) fn sti() {
    unsafe {
        asm!("sti");
    }
}

pub(crate) fn xchg(a: &mut u32, b: &mut u32) {
    unsafe {
        asm!("xchg [{}], {}", in(reg) a, inout(reg) *b);
    }
}

pub (crate) fn rcr2() -> u32 {
    let cr2: u32;
    unsafe {
        asm!("mov {}, cr2", out(reg) cr2);
    }
    cr2
}

pub(crate) fn lcr3(cr3: u32) {
    unsafe {
        asm!("mov cr3, {}", in(reg) cr3);
    }
}

//PAGEBREAK: 36
// Layout of the trap frame built on the stack by the
// hardware and by trapasm.S, and passed to trap().

#[repr(C)]
pub(crate) struct trapframe {
    // registers as pushed by pusha
    pub(crate) edi: u32,
    pub(crate) esi: u32,
    pub(crate) ebp: u32,
    pub(crate) oesp: u32, // useless & ignored
    pub(crate) ebx: u32,
    pub(crate) edx: u32,
    pub(crate) ecx: u32,
    pub(crate) eax: u32,

    // rest of trap frame
    pub(crate) gs: u16,
    pub(crate) padding1: u16,
    pub(crate) fs: u16,
    pub(crate) padding2: u16,
    pub(crate) es: u16,
    pub(crate) padding3: u16,
    pub(crate) ds: u16,
    pub(crate) padding4: u16,

    pub(crate) trapno: u32,

    // below here defined by x86 hardware
    pub(crate) err: u32,
    pub(crate) eip: u32,
    pub(crate) cs: u16,
    pub(crate) padding5: u16,
    pub(crate) eflags: u32,

    // below here only when crossing rings, such as from user to kernel
    pub(crate) esp: u32,
    pub(crate) ss: u16,
    pub(crate) padding6: u16,
}