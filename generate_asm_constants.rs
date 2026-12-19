mod memlayout;
mod mmu;
mod param;

fn main() {
    println!("#ifndef XV6_ASM_CONSTANTS_INC");
    println!("#define XV6_ASM_CONSTANTS_INC");
    println!();

    println!("#define CR0_PE      0x{:08x}", mmu::CR0_PE);
    println!("#define CR0_WP      0x{:08x}", mmu::CR0_WP);
    println!("#define CR0_PG      0x{:08x}", mmu::CR0_PG);
    println!("#define CR4_PSE     0x{:08x}", mmu::CR4_PSE);
    println!();

    println!("#define SEG_KCODE   {}", mmu::SEG_KCODE);
    println!("#define SEG_KDATA   {}", mmu::SEG_KDATA);
    println!("#define SEG_UCODE   {}", mmu::SEG_UCODE);
    println!("#define SEG_UDATA   {}", mmu::SEG_UDATA);
    println!("#define SEG_TSS     {}", mmu::SEG_TSS);
    println!("#define NSEGS       {}", mmu::NSEGS);
    println!();

    println!("#define STA_X       0x{:x}", mmu::STA_X);
    println!("#define STA_W       0x{:x}", mmu::STA_W);
    println!("#define STA_R       0x{:x}", mmu::STA_R);
    println!();

    println!("#define EXTMEM      0x{:08x}", memlayout::EXTMEM);
    println!("#define PHYSTOP     0x{:08x}", memlayout::PHYSTOP);
    println!("#define DEVSPACE    0x{:08x}", memlayout::DEVSPACE);
    println!("#define KERNBASE    0x{:08x}", memlayout::KERNBASE);
    println!("#define KERNLINK    0x{:08x}", memlayout::KERNLINK);
    println!("#define V2P(a)      ((a) - KERNBASE)");
    println!("#define P2V(a)      ((a) + KERNBASE)");
    println!("#define V2P_WO(a)   ((a) - KERNBASE)");
    println!("#define P2V_WO(a)   ((a) + KERNBASE)");
    println!();

    println!("#define KSTACKSIZE  {}", param::KSTACKSIZE);
    println!();

    println!("#define SEG_NULLASM .word 0, 0, 0, 0");
    println!();
    println!("#define SEG_ASM(type, base, limit) \\");
    println!("  .byte (((limit) >> 12) & 0xff), \\");
    println!("        (((limit) >> 20) & 0xff), \\");
    println!("        ((base) & 0xff), \\");
    println!("        (((base) >> 8) & 0xff), \\");
    println!("        (((base) >> 16) & 0xff), \\");
    println!("        (0x90 | (type)), \\");
    println!("        (0xc0 | (((limit) >> 28) & 0x0f)), \\");
    println!("        (((base) >> 24) & 0xff)");
    println!();
    println!("#endif");
}
