//! App management syscalls
use crate::batch::{get_current_app, report_current_app_elapsed, run_next_app};
/// task exits and submit an exit code
pub fn sys_exit(exit_code: i32) -> ! {
    println!("[kernel] Application exited with code {}", exit_code);
    report_current_app_elapsed();
    run_next_app()
}
/// get task info by task id, and write it to the pointer provided by user
pub fn get_task_info(info_ptr: *mut usize) -> isize {
    unsafe {
        *info_ptr = get_current_app().saturating_sub(1);
    }
    0
}
