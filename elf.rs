pub(crate) const ELF_MAGIC: u32 = 0x464c457f; // "\x7fELF" in little endian

// File header
#[repr(C)]
pub(crate) struct elfhdr {
    pub(crate) magic: u32,      // must equal ELF_MAGIC
    pub(crate) elf: [u8; 12],
    pub(crate) r#type: u16,
    pub(crate) machine: u16,
    pub(crate) version: u32,
    pub(crate) entry: u32,
    pub(crate) phoff: u32,
    pub(crate) shoff: u32,
    pub(crate) flags: u32,
    pub(crate) ehsize: u16,
    pub(crate) phentsize: u16,
    pub(crate) phnum: u16,
    pub(crate) shentsize: u16,
    pub(crate) shnum: u16,
    pub(crate) shstrndx: u16,
}

// Program section header
#[repr(C)]
pub(crate) struct proghdr {
    pub(crate) type_: u32,
    pub(crate) offset: u32,
    pub(crate) vaddr: u32,
    pub(crate) paddr: u32,
    pub(crate) filesz: u32,
    pub(crate) memsz: u32,
    pub(crate) flags: u32,
    pub(crate) align: u32,
}

// Values for Proghdr.type_
pub(crate) const ELF_PROG_LOAD: u32 = 1;

// Flag bits for Proghdr.flags
const ELF_PROG_FLAG_EXEC: u32 = 1;
const ELF_PROG_FLAG_WRITE: u32 = 2;
const ELF_PROG_FLAG_READ: u32 = 4;


   