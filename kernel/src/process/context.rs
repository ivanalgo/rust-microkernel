use core::fmt;

/// Processor context, containing registers that need to be saved and restored
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct Context {
    pub rax: usize,
    pub rbx: usize,
    pub rcx: usize,
    pub rdx: usize,
    pub rsi: usize,
    pub rdi: usize,
    pub rbp: usize,
    pub r8: usize,
    pub r9: usize,
    pub r10: usize,
    pub r11: usize,
    pub r12: usize,
    pub r13: usize,
    pub r14: usize,
    pub r15: usize,
    pub rip: usize, // Instruction Pointer
    pub rsp: usize, // Stack Pointer
    pub rflags: usize, // Flags
}

impl Context {
    pub fn new(entry_point: usize, stack_top: usize) -> Self {
        let mut ctx = Self::default();
        ctx.rip = entry_point;
        ctx.rsp = stack_top;
        // Set Interrupt Flag (IF), enable interrupts
        ctx.rflags = 0x202; 
        ctx
    }
}
