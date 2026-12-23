use std::fmt::{self, Error};

use console::style;
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum RegisterError {
    #[error("No such register: {0}")]
    NoSuchRegister(u8),
}

/// The highest register number that maps to a real register. Register 0 is
/// hardwired to zero, so the array holds registers 1..=MAX_REGISTER.
const MAX_REGISTER: u8 = 15;

/// Collection of read-write registers
#[derive(Default)]
pub struct Registers([u8; MAX_REGISTER as usize]);

impl Registers {
    /// Read a value from a register.
    /// Returns `Err` if no such register
    #[inline]
    pub fn r(&self, reg: u8) -> Result<u8, RegisterError> {
        match reg {
            0 => Ok(0),
            1..=MAX_REGISTER => Ok(self.0[(reg as usize) - 1]),
            _ => Err(RegisterError::NoSuchRegister(reg)),
        }
    }

    /// Write a value to a register.
    /// Returns `Err` if no such register
    #[inline]
    pub fn w(&mut self, reg: u8, v: u8) -> Result<(), RegisterError> {
        match reg {
            0 => Ok(()),
            1..=MAX_REGISTER => {
                self.0[(reg as usize) - 1] = v;
                Ok(())
            }
            _ => Err(RegisterError::NoSuchRegister(reg)),
        }
    }
}

impl fmt::Display for Registers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for i in 0..=7 {
            let left = self.r(i).map_err(|_| Error)?;
            let right = self.r(i + 8).map_err(|_| Error)?;
            write!(f, "{:<3}: 0x{:02x} ", style(format!("r{}", i)).bold(), left)?;
            writeln!(
                f,
                "{:<3}: 0x{:02x} ",
                style(format!("r{}", i + 8)).bold(),
                right
            )?;
        }
        Ok(())
    }
}

/// Collection of ALU flags
pub struct Flags {
    pub zero: bool,
    pub overflow: bool,
}

impl Default for Flags {
    fn default() -> Self {
        (true, false).into()
    }
}

impl fmt::Display for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "zero: {}, overflow: {}", self.zero, self.overflow)
    }
}

impl From<(bool, bool)> for Flags {
    #[inline]
    fn from(value: (bool, bool)) -> Self {
        Self {
            zero: value.0,
            overflow: value.1,
        }
    }
}

/// Virtual machine state
#[derive(Default)]
pub struct State {
    /// Program counter
    pub pc: u16,
    /// Registers
    pub regs: Registers,
    /// ALU Flags
    pub flags: Flags,
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "PC:    0x{:04x}", self.pc)?;
        writeln!(f, "Flags: {}", self.flags)?;
        writeln!(f, "Registers:")?;
        write!(f, "{}", self.regs)
    }
}

impl State {
    pub fn new() -> Self {
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_zero_is_always_zero() {
        let mut regs = Registers::default();

        // Register 0 reads as zero, and writes to it are accepted but ignored.
        assert_eq!(regs.r(0), Ok(0));
        assert!(regs.w(0, 42).is_ok());
        assert_eq!(regs.r(0), Ok(0));
    }

    #[test]
    fn test_registers_one_to_fifteen() {
        let mut regs = Registers::default();

        // Write each register a distinct value and read it back.
        for i in 1..=15 {
            assert!(regs.w(i, i * 2).is_ok());
            assert_eq!(regs.r(i), Ok(i * 2));
        }

        // Overwriting a single register does not affect the others.
        assert!(regs.w(7, 0xff).is_ok());
        assert_eq!(regs.r(7), Ok(0xff));
        assert_eq!(regs.r(6), Ok(12));
        assert_eq!(regs.r(8), Ok(16));
    }

    #[test]
    fn test_invalid_registers_fail() {
        let mut regs = Registers::default();

        // Any register above 15 fails on read and write.
        for i in 16..=u8::MAX {
            assert!(matches!(
                regs.r(i),
                Err(RegisterError::NoSuchRegister(n)) if n == i
            ));
            assert!(matches!(
                regs.w(i, 0x42),
                Err(RegisterError::NoSuchRegister(n)) if n == i
            ));
        }
    }
}
