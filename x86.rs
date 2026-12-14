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