#![no_std]

use common::{SyscallId, Message};

// 封装系统调用，向上层提供类似 POSIX 的接口
pub fn syscall(id: SyscallId, arg1: usize, arg2: usize, arg3: usize) -> isize {
    let ret: isize;
    
    // 实际的系统调用汇编指令 (x86_64 示例)
    // 注意：这里需要 nightly rust 或者特定的 asm feature，
    // 为了演示结构，我们暂时注释掉具体的汇编代码。
    /*
    unsafe {
        core::arch::asm!(
            "syscall",
            in("rax") id as usize,
            in("rdi") arg1,
            in("rsi") arg2,
            in("rdx") arg3,
            lateout("rax") ret,
            options(nostack)
        );
    }
    */
    
    // 模拟返回
    ret = 0;
    ret
}

// 标准输出封装 (类似 libc 的 write)
pub fn print(s: &str) {
    // 假设 stdout 的 fd 为 1
    syscall(SyscallId::Write, 1, s.as_ptr() as usize, s.len());
}

// IPC 发送
pub fn send(msg: &Message) -> isize {
    syscall(SyscallId::IpcSend, msg as *const _ as usize, 0, 0)
}

// IPC 接收
pub fn receive(msg: &mut Message) -> isize {
    syscall(SyscallId::IpcReceive, msg as *mut _ as usize, 0, 0)
}
