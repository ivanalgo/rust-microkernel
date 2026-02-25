pub mod context;
use self::context::Context;

pub type Pid = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    Ready,
    Running,
    Blocked,
    Exited,
}

/// Process Control Block (PCB)
pub struct Process {
    pub pid: Pid,
    pub state: ProcessState,
    pub context: Context,
    pub page_table_root: usize, // CR3 register value (physical address)
    pub kernel_stack_top: usize, // Kernel stack top (used for privilege level switching)
    // Other fields like open file descriptor table, signal handling, etc...
}

impl Process {
    pub fn new(pid: Pid, entry_point: usize, stack_top: usize, page_table_root: usize) -> Self {
        Self {
            pid,
            state: ProcessState::Ready,
            context: Context::new(entry_point, stack_top),
            page_table_root,
            kernel_stack_top: 0, // Usually 0 at initialization, allocated at runtime
        }
    }
    
    pub fn is_runnable(&self) -> bool {
        self.state == ProcessState::Ready || self.state == ProcessState::Running
    }
}
