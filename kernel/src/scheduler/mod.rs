use crate::process::{Process, Pid, ProcessState};
use alloc::collections::VecDeque;
use alloc::vec::Vec;

/// Scheduler Trait, defining the scheduling interface
pub trait Scheduler {
    /// Initialize the scheduler
    fn init(&mut self);
    
    /// Add a new process to the scheduling queue
    fn add_process(&mut self, process: Process);
    
    /// Get the next process to run
    /// Returns Option<&mut Process>, returns None if no runnable process exists
    fn schedule(&mut self) -> Option<&mut Process>;
    
    /// Block the current process
    fn block_current(&mut self);
    
    /// Wake up a specific process
    fn wake_up(&mut self, pid: Pid);
    
    /// Exit the current process
    fn exit_current(&mut self);

    /// Get the currently running process
    fn current_process(&mut self) -> Option<&mut Process>;
}

/// Simple Round Robin Scheduler
pub struct RoundRobinScheduler {
    processes: Vec<Process>,
    current_pid: Option<Pid>,
    queue: VecDeque<Pid>, // Ready queue
}

impl RoundRobinScheduler {
    pub fn new() -> Self {
        Self {
            processes: Vec::new(),
            current_pid: None,
            queue: VecDeque::new(),
        }
    }

    fn find_process_index(&self, pid: Pid) -> Option<usize> {
        self.processes.iter().position(|p| p.pid == pid)
    }
}

impl Scheduler for RoundRobinScheduler {
    fn init(&mut self) {
        // Initialization operations, e.g., setting timer interrupt frequency
    }

    fn add_process(&mut self, process: Process) {
        let pid = process.pid;
        self.processes.push(process);
        self.queue.push_back(pid);
    }

    fn schedule(&mut self) -> Option<&mut Process> {
        // If there is a currently running process, set its state to Ready and put it back at the end of the queue
        if let Some(pid) = self.current_pid {
            if let Some(idx) = self.find_process_index(pid) {
                let p = &mut self.processes[idx];
                if p.state == ProcessState::Running {
                    p.state = ProcessState::Ready;
                    self.queue.push_back(pid);
                }
            }
        }

        // Take a process from the head of the queue to run
        if let Some(next_pid) = self.queue.pop_front() {
            if let Some(idx) = self.find_process_index(next_pid) {
                self.current_pid = Some(next_pid);
                let p = &mut self.processes[idx];
                p.state = ProcessState::Running;
                return Some(p);
            }
        }
        
        self.current_pid = None;
        None
    }

    fn block_current(&mut self) {
        if let Some(pid) = self.current_pid {
            if let Some(idx) = self.find_process_index(pid) {
                self.processes[idx].state = ProcessState::Blocked;
                // Note: Do not put back into queue here, because it is in blocked state
                // Only rejoin the queue after being woken up by wake_up
            }
        }
        // Trigger rescheduling
        // In a real system, schedule() is usually called directly here or a scheduling flag is set
    }

    fn wake_up(&mut self, pid: Pid) {
        if let Some(idx) = self.find_process_index(pid) {
            let p = &mut self.processes[idx];
            if p.state == ProcessState::Blocked {
                p.state = ProcessState::Ready;
                self.queue.push_back(pid);
            }
        }
    }

    fn exit_current(&mut self) {
        if let Some(pid) = self.current_pid {
            if let Some(idx) = self.find_process_index(pid) {
                self.processes[idx].state = ProcessState::Exited;
                // Do not put back into queue
            }
        }
        self.current_pid = None;
    }

    fn current_process(&mut self) -> Option<&mut Process> {
        if let Some(pid) = self.current_pid {
            if let Some(idx) = self.find_process_index(pid) {
                return Some(&mut self.processes[idx]);
            }
        }
        None
    }
}
