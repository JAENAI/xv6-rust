//
// assembler macros to create x86 segments
//
pub const fn seg_descriptor(kind: u8, base: u32, limit: u32) -> [u8; 8] {
    [
        ((limit >> 12) & 0xff) as u8,
        ((limit >> 20) & 0xff) as u8,
        (base & 0xff) as u8,
        ((base >> 8) & 0xff) as u8,
        ((base >> 16) & 0xff) as u8,
        0x90 | kind,
        0xc0 | (((limit >> 28) & 0x0f) as u8),
        ((base >> 24) & 0xff) as u8,
    ]
}

const GDT: [[u8; 8]; 3] = [
    [0; 8], // SEG_NULLASM
    seg_descriptor(STA_X | STA_R, 0, u32::MAX),
    seg_descriptor(STA_W, 0, u32::MAX),
];

pub(crate) const STA_X: u8 = 0x8; // Executable segment
pub(crate) const STA_W: u8 = 0x2; // Writeable (non-executable) segment
pub(crate) const STA_R: u8 = 0x2; // Readable (executable) segment  