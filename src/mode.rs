//! Parsing and normalization for POSIX permission bits.

use crate::error::ModeError;

/// Largest mode accepted: the classic `0o7777`, special bits included.
pub const MAX_BITS: u32 = 0o7777;

const SPECIAL_BITS: u32 = 0o7000;

/// A validated permission mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileMode {
    bits: u32,
}

impl FileMode {
    /// Parse an octal string such as `755`, `0755` or `0o755`.
    pub fn parse(raw: &str) -> Result<Self, ModeError> {
        let trimmed = raw.trim();
        let digits = trimmed.strip_prefix("0o").unwrap_or(trimmed);
        if digits.is_empty() {
            return Err(ModeError::EmptyInput);
        }
        let mut value: u32 = 0;
        for (index, ch) in digits.chars().enumerate() {
            if value > MAX_BITS {
                return Err(ModeError::OutOfRange { value });
            }
            let digit = ch.to_digit(8).ok_or(ModeError::InvalidDigit { ch, index })?;
            value = value * 8 + digit;
        }
        Self::from_bits(value)
    }

    /// Build a mode from raw bits, rejecting anything past `0o7777`.
    pub fn from_bits(bits: u32) -> Result<Self, ModeError> {
        if bits > MAX_BITS {
            return Err(ModeError::OutOfRange { value: bits });
        }
        Ok(FileMode { bits })
    }

    /// Raw permission bits.
    pub fn bits(self) -> u32 {
        self.bits
    }

    /// Canonical octal text: three digits, or four when special bits are set.
    pub fn octal(self) -> String {
        if self.bits & SPECIAL_BITS != 0 {
            format!("{:04o}", self.bits)
        } else {
            format!("{:03o}", self.bits)
        }
    }

    /// Clear the bits named by `mask`, the way a process umask would.
    pub fn masked(self, mask: u32) -> Self {
        FileMode {
            bits: self.bits & !mask & MAX_BITS,
        }
    }

    /// Triplet for one class: shift 6 for owner, 3 for group, 0 for other.
    pub fn class(self, shift: u32) -> u32 {
        (self.bits >> shift) & 0o7
    }

    /// Nine character symbolic form, for example `rwxr-xr-x`.
    pub fn symbolic(self) -> String {
        let mut out = String::with_capacity(9);
        for shift in [6u32, 3, 0] {
            let triplet = self.class(shift);
            out.push(if triplet & 0o4 != 0 { 'r' } else { '-' });
            out.push(if triplet & 0o2 != 0 { 'w' } else { '-' });
            out.push(if triplet & 0o1 != 0 { 'x' } else { '-' });
        }
        out
    }

    /// Comma separated special bits, or `none` when all three are clear.
    pub fn special_flags(self) -> String {
        let mut flags: Vec<&str> = Vec::new();
        if self.bits & 0o4000 != 0 {
            flags.push("setuid");
        }
        if self.bits & 0o2000 != 0 {
            flags.push("setgid");
        }
        if self.bits & 0o1000 != 0 {
            flags.push("sticky");
        }
        if flags.is_empty() {
            "none".to_string()
        } else {
            flags.join(",")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_three_and_four_digit_modes() {
        assert_eq!(FileMode::parse("755").unwrap().bits(), 0o755);
        assert_eq!(FileMode::parse("0755").unwrap().bits(), 0o755);
        assert_eq!(FileMode::parse("0o755").unwrap().bits(), 0o755);
    }

    #[test]
    fn rejects_digits_outside_octal() {
        assert_eq!(
            FileMode::parse("75a").unwrap_err(),
            ModeError::InvalidDigit { ch: 'a', index: 2 }
        );
    }

    #[test]
    fn rejects_values_above_the_range() {
        assert_eq!(
            FileMode::parse("17777").unwrap_err(),
            ModeError::OutOfRange { value: 0o17777 }
        );
    }

    #[test]
    fn renders_symbolic_triplets() {
        let mode = FileMode::parse("0754").unwrap();
        assert_eq!(mode.symbolic(), "rwxr-xr--");
    }

    #[test]
    fn masking_matches_umask_behaviour() {
        let mode = FileMode::parse("0666").unwrap();
        assert_eq!(mode.masked(0o022).bits(), 0o644);
    }

    #[test]
    fn special_bits_extend_the_octal_form() {
        let mode = FileMode::parse("4755").unwrap();
        assert_eq!(mode.octal(), "4755");
        assert_eq!(mode.special_flags(), "setuid");
    }
}
