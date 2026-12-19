pub(crate) const NPROC: usize = 64; // maximum number of processes
pub(crate) const KSTACKSIZE: usize = 4096; // size of per-process kernel stack
pub(crate) const NCPU: usize = 8; // maximum number of CPUs
pub(crate) const NOFILE: usize = 16; // open files per process
pub(crate) const NFILE: usize = 100; // open files per system
pub(crate) const NINODE: usize = 50; // maximum number of active inodes
pub(crate) const NDEV: usize = 10; // maximum major device number
pub(crate) const ROOTDEV: u32 = 1; // device number of file system
pub(crate) const MAXARG: usize = 32; // max exec arguments
pub(crate) const MAXOPBLOCKS: usize = 10; // max # of blocks any FS op writes
pub(crate) const LOGSIZE: usize = 30; // max data blocks in on-disk log
pub(crate) const NBUF: usize = 30; // size of disk block cache
pub(crate) const FSSIZE: usize = 1000; // size of file system in blocks 
    