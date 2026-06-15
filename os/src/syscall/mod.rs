//! Implementation of syscalls
//!
//! The single entry point to all system calls, [`syscall()`], is called
//! whenever userspace wishes to perform a system call using the `ecall`
//! instruction. In this case, the processor raises an 'Environment call from
//! U-mode' exception, which is handled as one of the cases in
//! [`crate::trap::trap_handler`].
//!
//! For clarity, each single syscall is implemented as its own function, named
//! `sys_` then the name of the syscall. You can find functions like this in
//! submodules, and you should also implement syscalls this way.
use crate::sync::UPSafeCell;
use lazy_static::lazy_static;

const SYSCALL_WRITE: usize = 64;
const SYSCALL_EXIT: usize = 93;
const SYSCALL_GET_TASK_INFO: usize = 1000;
const MAX_SYSCALL_ID: usize = 1000;

lazy_static! {
    static ref SYSCALL_COUNTER: UPSafeCell<[usize; MAX_SYSCALL_ID + 1]> =
        unsafe { UPSafeCell::new([0; MAX_SYSCALL_ID + 1]) };
}
mod fs;
mod process;

use fs::*;
use process::*;

/// handle syscall exception with `syscall_id` and other arguments
pub fn syscall(syscall_id: usize, args: [usize; 3]) -> isize {
    record_syscall(syscall_id);

    match syscall_id {
        SYSCALL_WRITE => sys_write(args[0], args[1] as *const u8, args[2]),
        SYSCALL_EXIT => sys_exit(args[0] as i32),
        SYSCALL_GET_TASK_INFO => get_task_info(args[0] as *mut usize),
        _ => panic!("Unsupported syscall_id: {}", syscall_id),
    }
}
fn record_syscall(syscall_id: usize) {
    if syscall_id <= MAX_SYSCALL_ID {
        SYSCALL_COUNTER.exclusive_access()[syscall_id] += 1;
        return;
    }
    panic!("unsupported syscall_id: {}", syscall_id);
}
/// Print syscall usage counters.
pub fn print_syscall_counter() {
    let counter = SYSCALL_COUNTER.exclusive_access();
    println!("[kernel] syscall counter:");
    println!("  write: {}", counter[SYSCALL_WRITE]);
    println!("  exit: {}", counter[SYSCALL_EXIT]);
    println!("  get_task_info: {}", counter[SYSCALL_GET_TASK_INFO]);
}
