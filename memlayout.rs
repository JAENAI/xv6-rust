// Memory layout

pub(crate) const EXTMEM: u32 = 0x100000; // Start of extended memory
pub(crate) const PHYSTOP: u32 = 0xE000000; // Top physical memory
pub(crate) const DEVSPACE: u32 = 0xFE000000; // Other devices are at high addresses

// Key addresses for address space layout
pub(crate) const KERNBASE: u32 = 0x80000000; // First kernel virtual address
pub(crate) const KERNLINK: u32 = (KERNBASE + EXTMEM); // Address where kernel is linked

pub(crate) const V2P: fn(u32) -> u32 = |x| x - KERNBASE; // Virtual to physical
pub(crate) const P2V: fn(u32) -> u32 = |x| x + KERNBASE; // Physical to virtual

pub(crate) const V2P_WO: fn(u32) -> u32 = |x| x - KERNBASE; // Virtual to physical, without checking if it's in kernel space
pub(crate) const P2V_WO: fn(u32) -> u32 = |x| x + KERNBASE; // Physical to virtual, without checking if it's in kernel space
