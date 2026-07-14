//! Shared ModRM / operand / immediate decoding.
//!
//! Every multi-byte 8086 instruction with a ModRM byte shares the same
//! addressing-mode logic; this module implements it once so the per-family
//! handlers (`mov`, `arithmetic`) only deal with mnemonics and simulation.

use std::fmt;

use super::fields;
use super::stream::{next_byte, next_i16, next_i8, next_u16, ByteStream};

/// The MOD / REG / R/M fields of a ModRM byte.
pub struct ModRm {
    pub mode: u8,
    pub reg: u8,
    pub rm: u8,
}

pub fn parse_modrm(byte: u8) -> ModRm {
    ModRm {
        mode: (byte >> 6) & 0b11,
        reg: (byte >> 3) & 0b111,
        rm: byte & 0b111,
    }
}

/// A decoded R/M operand: either a register or a memory expression.
pub enum RmOperand {
    Register(&'static str),
    Memory(String),
}

impl fmt::Display for RmOperand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RmOperand::Register(name) => write!(f, "{name}"),
            RmOperand::Memory(expr) => write!(f, "{expr}"),
        }
    }
}

/// Decode the R/M operand for the given ModRM byte, consuming any
/// displacement bytes from the stream.
pub fn decode_rm_operand(
    modrm: &ModRm,
    is_wide: bool,
    i: usize,
    stream: &mut ByteStream,
) -> RmOperand {
    match modrm.mode {
        0b11 => {
            println!("Register mode found at index {i}");
            RmOperand::Register(fields::register_name(modrm.rm, is_wide))
        }

        0b10 => {
            println!("Memory mode (16bit displacement) found at index {i}");
            let displacement = next_i16(stream);
            RmOperand::Memory(format_effective_address(
                fields::effective_address_base(modrm.rm),
                displacement as i32,
            ))
        }

        0b01 => {
            println!("Memory mode (8bit displacement) found at index {i}");
            let displacement = next_i8(stream);
            RmOperand::Memory(format_effective_address(
                fields::effective_address_base(modrm.rm),
                displacement as i32,
            ))
        }

        0b00 => {
            println!("Memory mode (no displacement)* found at index {i}");
            if modrm.rm == 0b110 {
                // Special case: direct addressing
                let address = next_i16(stream);
                RmOperand::Memory(format!("[{address}]"))
            } else {
                RmOperand::Memory(format!("[{}]", fields::effective_address_base(modrm.rm)))
            }
        }

        _ => panic!("Unhandled mod field at index {i}"),
    }
}

fn format_effective_address(base: &str, displacement: i32) -> String {
    if displacement.is_negative() {
        format!("[{base}{displacement}]")
    } else {
        format!("[{base}+{displacement}]")
    }
}

/// The fully decoded operands of a "reg/memory with register to either"
/// instruction (MOV, ADD, SUB, CMP all share this encoding).
pub struct RegRmOperands {
    pub reg: &'static str,
    pub rm: RmOperand,
    pub reg_is_dest: bool,
}

/// Decode the D and W fields from the opcode byte, then the ModRM byte and
/// any displacement.
pub fn decode_reg_rm(byte: u8, i: usize, stream: &mut ByteStream) -> RegRmOperands {
    let reg_is_dest = (byte >> 1) & 0b1 == 0b1; // D field
    let is_wide = byte & 0b1 == 0b1; // W field

    let modrm = parse_modrm(next_byte(stream));
    let reg = fields::register_name(modrm.reg, is_wide);
    let rm = decode_rm_operand(&modrm, is_wide, i, stream);

    RegRmOperands {
        reg,
        rm,
        reg_is_dest,
    }
}

/// Format a two-operand instruction, honoring the direction (D) field.
pub fn format_binary_op(mnemonic: &str, operands: &RegRmOperands) -> String {
    if operands.reg_is_dest {
        format!("{} {}, {}\n", mnemonic, operands.reg, operands.rm)
    } else {
        format!("{} {}, {}\n", mnemonic, operands.rm, operands.reg)
    }
}

/// Read an immediate operand for the ADD/SUB/CMP immediate-to-r/m encoding,
/// where the S field determines signedness and the W field determines width.
pub fn read_arith_immediate(stream: &mut ByteStream, is_wide: bool, is_signed: bool) -> String {
    match (is_wide, is_signed) {
        (true, true) => next_i16(stream).to_string(),
        (true, false) => next_u16(stream).to_string(),
        (false, true) => next_i8(stream).to_string(),
        (false, false) => next_byte(stream).to_string(),
    }
}

/// Read an immediate operand for the MOV immediate-to-r/m encoding.
pub fn read_mov_immediate(stream: &mut ByteStream, is_wide: bool) -> String {
    if is_wide {
        next_i16(stream).to_string()
    } else {
        next_byte(stream).to_string()
    }
}

/// Prefix an immediate with an explicit size when the destination is memory,
/// since the assembler cannot infer the operand width.
pub fn with_size_prefix(immediate: &str, is_wide: bool) -> String {
    if is_wide {
        format!("word {immediate}")
    } else {
        format!("byte {immediate}")
    }
}
