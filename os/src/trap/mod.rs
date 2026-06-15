//! Trap handling functionality
//!
//! For rCore, we have a single trap entry point, namely `__alltraps`. At
//! initialization in [`init()`], we set the `stvec` CSR to point to it.
//!
//! All traps go through `__alltraps`, which is defined in `trap.S`. The
//! assembly language code does just enough work restore the kernel space
//! context, ensuring that Rust code safely runs, and transfers control to
//! [`trap_handler()`].
//!
//! It then calls different functionality based on what exactly the exception
//! was. For example, timer interrupts trigger task preemption, and syscalls go
//! to [`syscall()`].

mod context;

use crate::batch::{get_current_app, is_app_address, report_current_app_elapsed, run_next_app};
use crate::sync::UPSafeCell;
use crate::syscall::syscall;
use core::arch::global_asm;
use lazy_static::lazy_static;
use riscv::register::{
    mtvec::TrapMode,
    scause::{self, Exception, Trap},
    stval, stvec,
};

global_asm!(include_str!("trap.S"));

const EXCEPTION_COUNTER_SIZE: usize = 12;
const EXCEPTION_NAMES: [&str; EXCEPTION_COUNTER_SIZE] = [
    "InstructionMisaligned",
    "InstructionFault",
    "IllegalInstruction",
    "Breakpoint",
    "LoadFault",
    "StoreMisaligned",
    "StoreFault",
    "InstructionPageFault",
    "LoadPageFault",
    "StorePageFault",
    "VirtualInstruction",
    "Other",
];

lazy_static! {
    static ref EXCEPTION_COUNTER: UPSafeCell<[usize; EXCEPTION_COUNTER_SIZE]> =
        unsafe { UPSafeCell::new([0; EXCEPTION_COUNTER_SIZE]) };
}

/// initialize CSR `stvec` as the entry of `__alltraps`
pub fn init() {
    unsafe extern "C" {
        safe fn __alltraps();
    }
    unsafe {
        stvec::write(__alltraps as usize, TrapMode::Direct);
    }
}

fn exception_index(exception: Exception) -> usize {
    match exception {
        Exception::InstructionMisaligned => 0,
        Exception::InstructionFault => 1,
        Exception::IllegalInstruction => 2,
        Exception::Breakpoint => 3,
        Exception::LoadFault => 4,
        Exception::StoreMisaligned => 5,
        Exception::StoreFault => 6,
        Exception::InstructionPageFault => 7,
        Exception::LoadPageFault => 8,
        Exception::StorePageFault => 9,
        Exception::VirtualInstruction => 10,
        _ => 11,
    }
}

fn exception_name(exception: Exception) -> &'static str {
    EXCEPTION_NAMES[exception_index(exception)]
}

fn record_exception(exception: Exception) {
    EXCEPTION_COUNTER.exclusive_access()[exception_index(exception)] += 1;
}

fn read_fault_instruction(sepc: usize) -> Option<usize> {
    if !is_app_address(sepc) || !is_app_address(sepc.saturating_add(1)) {
        return None;
    }
    let inst16 = unsafe { (sepc as *const u16).read_unaligned() };
    if inst16 & 0b11 == 0b11 {
        if !is_app_address(sepc.saturating_add(3)) {
            return None;
        }
        Some(unsafe { (sepc as *const u32).read_unaligned() as usize })
    } else {
        Some(inst16 as usize)
    }
}

fn print_exception_info(cx: &TrapContext, exception: Exception, stval: usize) {
    let app_id = get_current_app().saturating_sub(1);
    let exception_name = exception_name(exception);
    match read_fault_instruction(cx.sepc) {
        Some(instruction) => {
            ERROR!(
                "[kernel] app_{} exception {} (raw={:?}): sepc={:#x}, stval={:#x}, instruction={:#x}",
                app_id,
                exception_name,
                exception,
                cx.sepc,
                stval,
                instruction
            );
        }
        None => {
            ERROR!(
                "[kernel] app_{} exception {} (raw={:?}): sepc={:#x}, stval={:#x}, instruction=unavailable",
                app_id,
                exception_name,
                exception,
                cx.sepc,
                stval
            );
        }
    }
}

fn kill_current_app(cx: &TrapContext, exception: Exception, stval: usize) -> ! {
    record_exception(exception);
    print_exception_info(cx, exception, stval);
    report_current_app_elapsed();
    run_next_app();
}

/// Print exception usage counters.
pub fn print_exception_counter() {
    let counter = EXCEPTION_COUNTER.exclusive_access();
    println!("[kernel] exception counter:");
    for (index, name) in EXCEPTION_NAMES.iter().enumerate() {
        if counter[index] != 0 {
            println!("  {}: {}", name, counter[index]);
        }
    }
}

#[unsafe(no_mangle)]
/// handle an interrupt, exception, or system call from user space
pub fn trap_handler(cx: &mut TrapContext) -> &mut TrapContext {
    let scause = scause::read(); // get trap cause
    let stval = stval::read(); // get extra value
    match scause.cause() {
        Trap::Exception(Exception::UserEnvCall) => {
            cx.sepc += 4;
            cx.x[10] = syscall(cx.x[17], [cx.x[10], cx.x[11], cx.x[12]]) as usize;
        }
        Trap::Exception(exception) => kill_current_app(cx, exception, stval),
        _ => {
            panic!(
                "Unsupported trap {:?}, stval = {:#x}!",
                scause.cause(),
                stval
            );
        }
    }
    cx
}

pub use context::TrapContext;
