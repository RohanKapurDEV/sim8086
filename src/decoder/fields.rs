//! Lookup tables for instruction fields (REG, R/M, accumulator).

/// Decode a 3-bit REG (or R/M in register mode) field into a register name.
pub fn register_name(field: u8, is_wide: bool) -> &'static str {
    if is_wide {
        match field {
            0b000 => "ax",
            0b001 => "cx",
            0b010 => "dx",
            0b011 => "bx",
            0b100 => "sp",
            0b101 => "bp",
            0b110 => "si",
            0b111 => "di",
            _ => "Unknown",
        }
    } else {
        match field {
            0b000 => "al",
            0b001 => "cl",
            0b010 => "dl",
            0b011 => "bl",
            0b100 => "ah",
            0b101 => "ch",
            0b110 => "dh",
            0b111 => "bh",
            _ => "Unknown",
        }
    }
}

/// Decode a 3-bit R/M field into its effective-address base expression.
///
/// Note: in MOD=00, R/M=110 means direct addressing instead of `bp`; callers
/// must handle that case before calling this function.
pub fn effective_address_base(rm_field: u8) -> &'static str {
    match rm_field {
        0b000 => "bx+si",
        0b001 => "bx+di",
        0b010 => "bp+si",
        0b011 => "bp+di",
        0b100 => "si",
        0b101 => "di",
        0b110 => "bp",
        0b111 => "bx",
        _ => "Unknown",
    }
}

/// The accumulator register name for the given width.
pub fn accumulator_name(is_wide: bool) -> &'static str {
    if is_wide {
        "ax"
    } else {
        "al"
    }
}
