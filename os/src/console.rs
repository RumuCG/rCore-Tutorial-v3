//! SBI console driver, for text output

use crate::sbi::console_putchar;
use core::fmt::{self, Write};

struct Stdout;

impl Write for Stdout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            console_putchar(c as usize);
        }
        Ok(())
    }
}

pub fn print(args: fmt::Arguments) {
    Stdout.write_fmt(args).unwrap();
}

/// print string macro
#[macro_export]
macro_rules! print {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!($fmt $(, $($arg)+)?));
    }
}

/// println string macro
#[macro_export]
macro_rules! println {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!(concat!($fmt, "\n") $(, $($arg)+)?));
    }
}

/// print a trace-level colored line
#[macro_export]
macro_rules! TRACE {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!(
            concat!("\x1B[90m[TRACE] ", $fmt, "\x1B[0m\n") $(, $($arg)+)?
        ));
    }
}

/// print a debug-level colored line
#[macro_export]
macro_rules! DEBUG {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!(
            concat!("\x1B[32m[DEBUG] ", $fmt, "\x1B[0m\n") $(, $($arg)+)?
        ));
    }
}

/// print an info-level colored line
#[macro_export]
macro_rules! INFO {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!(
            concat!("\x1B[34m[ INFO] ", $fmt, "\x1B[0m\n") $(, $($arg)+)?
        ));
    }
}

/// print a warn-level colored line
#[macro_export]
macro_rules! WARN {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!(
            concat!("\x1B[93m[ WARN] ", $fmt, "\x1B[0m\n") $(, $($arg)+)?
        ));
    }
}

/// print an error-level colored line
#[macro_export]
macro_rules! ERROR {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!(
            concat!("\x1B[31m[ERROR] ", $fmt, "\x1B[0m\n") $(, $($arg)+)?
        ));
    }
}
