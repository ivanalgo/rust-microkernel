#![no_std]

// Define system call numbers to ensure consistency between kernel and user space
// To be compatible with Linux ABI, it is recommended to use Linux syscall numbers here
// For example, on x86_64:
// 0: read
// 1: write
// ...
#[repr(usize)]
#[derive(Debug, Clone, Copy)]
pub enum SyscallId {
    Read = 0,
    Write = 1,
    Open = 2,
    Close = 3,
    // Microkernel-specific IPC calls, using high numbers not occupied by Linux
    IpcSend = 1001,
    IpcReceive = 1002,
    Yield = 1003,
    Mmap = 9, // Linux mmap
}

// IPC message structure, fixed size, convenient for passing
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Message {
    pub sender_pid: u64,
    pub target_pid: u64,
    pub msg_type: u16,
    pub payload_len: u16,
    pub payload: [u8; 256],
}

// POSIX compatible error code definition (Example)
#[repr(isize)]
pub enum Error {
    Success = 0,
    PermissionDenied = -1,
    NotFound = -2,
    IOError = -5,
}
