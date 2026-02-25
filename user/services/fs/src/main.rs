#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

#[cfg(target_os = "none")]
extern crate core;

use ulib;
use common::Message;

// 如果是在 Linux 上测试运行，我们需要一个 main 函数
#[cfg(not(target_os = "none"))]
fn main() {
    _start();
}

#[cfg_attr(target_os = "none", no_mangle)]
pub extern "C" fn _start() -> ! {
    ulib::print("FileSystem Service Started.\n");
    
    let mut msg = Message {
        sender_pid: 0,
        target_pid: 0,
        msg_type: 0,
        payload_len: 0,
        payload: [0; 256],
    };

    loop {
        // 阻塞等待接收请求
        let res = ulib::receive(&mut msg);
        
        if res == 0 {
            ulib::print("FS: Received request\n");
            // 处理文件请求...
        }
    }
}

#[cfg(target_os = "none")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
