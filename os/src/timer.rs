//! Timer helpers.

use riscv::register::time;

const CLOCK_FREQ: usize = 10_000_000;

/// Convert timer ticks to milliseconds with four fractional digits.
pub fn ticks_to_ms(ticks: usize) -> (usize, usize) {
    let whole = ticks * 1000 / CLOCK_FREQ;
    let frac = ticks * 1000 * 10000 / CLOCK_FREQ % 10000;
    (whole, frac)
}

/// Read the current timer value in ticks.
pub fn get_time() -> usize {
    time::read()
}
