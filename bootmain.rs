mod x86;
mod elf;

const SECTOR_SIZE: usize = 512;

unsafe fn bootmain() {
    let elf_header = 0x10000 as *const elf::elfhdr;
    readseg(elf_header as *mut u8, 4096, 0);

    if (*elf_header).magic != elf::ELF_MAGIC {
        return; // Not a valid ELF file
    }

    let ph = (elf_header as *const u8).add((*elf_header).phoff as usize) as *const elf::proghdr;
    let phnum = (*elf_header).phnum as usize;
    for i in 0..phnum {
        let p = ph.add(i);
        if (*p).type_ != elf::ELF_PROG_LOAD {
            continue;
        }
        readseg((*p).paddr as *mut u8, (*p).filesz as usize, (*p).offset as usize);
        if (*p).memsz > (*p).filesz {
            let bss_start = ((*p).paddr + (*p).filesz) as *mut u8;
            let bss_size = ((*p).memsz - (*p).filesz) as usize;
            x86::stosb(bss_start, 0, bss_size);
        }
    }

    let entry = (*elf_header).entry as usize as *const extern "C" fn();
    (*entry)();
}

fn waitdisk() {
    // Wait for disk to be ready
    while x86::inb(0x1f7) & 0x8 != 0 {
        // Wait until the disk is ready
    }
}

fn readsect(dst: *mut u8, secno: u32) {
    // Read a sector from disk into 'dst'
    waitdisk();
    x86::outb(0x1f2, 1); // count = 1
    x86::outb(0x1f3, (secno & 0xff) as u8);
    x86::outb(0x1f4, ((secno >> 8) & 0xff) as u8);
    x86::outb(0x1f5, ((secno >> 16) & 0xff) as u8);
    x86::outb(0x1f6, ((secno >> 24) & 0xff) as u8 | 0xe0);
    x86::outb(0x1f7, 0x20); // cmd 0x20 - read sectors

    waitdisk();

    // Read the data from the disk into 'dst'
    x86::insl(0x1f0, dst as *mut u32, SECTOR_SIZE / 4);
}

fn readseg(pa: *mut u8, count: usize, offset: usize) {
    // Round down to sector boundary
    let mut pa = pa.wrapping_sub(offset % SECTOR_SIZE);

    // Translate from bytes to sectors
    let offset = (offset / SECTOR_SIZE) + 1;

    for secno in offset..(offset + (count + SECTOR_SIZE - 1) / SECTOR_SIZE) {
        readsect(pa, secno as u32);
        pa = pa.wrapping_add(SECTOR_SIZE);
    }
}