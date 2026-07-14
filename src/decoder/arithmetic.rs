//! Handlers for the arithmetic instruction family (ADD, SUB, CMP).

use crate::cpu_state::CpuState;

use super::fields;
use super::operand::{
    decode_rm_operand, format_binary_op, parse_modrm, read_arith_immediate, with_size_prefix,
    RmOperand,
};
use super::stream::{next_byte, next_i16, ByteStream};

/// ADD/SUB/CMP register/memory with register to either
/// (opcodes `000000 d w`, `001010 d w`, `001110 d w`).
pub fn rm_with_register(
    mnemonic: &str,
    byte: u8,
    i: usize,
    stream: &mut ByteStream,
    out: &mut String,
) {
    println!(
        "Found a {} reg/memory with register to either instruction at index {}",
        mnemonic.to_uppercase(),
        i
    );

    let operands = super::operand::decode_reg_rm(byte, i, stream);
    out.push_str(&format_binary_op(mnemonic, &operands));
}

/// ADD/SUB/CMP immediate to register/memory (opcode `100000 s w`); the
/// operation is selected by the REG field of the ModRM byte.
pub fn immediate_to_rm(
    byte: u8,
    i: usize,
    stream: &mut ByteStream,
    out: &mut String,
    sim: Option<&mut CpuState>,
) {
    println!("Found an (ADD/SUB/CMP) immediate to register/ memory instruction at index {i}");

    let is_signed = (byte >> 1) & 0b1 == 0b1; // S field
    let is_wide = byte & 0b1 == 0b1; // W field

    let modrm = parse_modrm(next_byte(stream));
    let mnemonic = match modrm.reg {
        0b000 => "add",
        0b101 => "sub",
        0b111 => "cmp",
        _ => "Unknown",
    };

    // NOTE: MOD determines the addressing mode as usual. W determines the size
    // of the immediate operand and S determines whether it is signed.
    let rm = decode_rm_operand(&modrm, is_wide, i, stream);
    let immediate = read_arith_immediate(stream, is_wide, is_signed);

    match &rm {
        RmOperand::Register(register) => {
            out.push_str(&format!("{mnemonic} {register}, {immediate}\n"));

            if let Some(cpu) = sim {
                simulate_register_immediate(mnemonic, register, &immediate, cpu, out);
            }
        }
        RmOperand::Memory(_) => {
            out.push_str(&format!(
                "{} {}, {}\n",
                mnemonic,
                rm,
                with_size_prefix(&immediate, is_wide)
            ));
        }
    }
}

/// Apply an immediate ADD/SUB to a register and update the zero flag.
/// (CMP simulation and the sign flag are not implemented yet.)
fn simulate_register_immediate(
    mnemonic: &str,
    register: &str,
    immediate: &str,
    cpu: &mut CpuState,
    out: &mut String,
) {
    let immediate: u16 = immediate.parse::<i32>().unwrap() as u16;

    let new_value = match mnemonic {
        "add" => cpu.get_register_value(register).wrapping_add(immediate),
        "sub" => cpu.get_register_value(register).wrapping_sub(immediate),
        _ => return,
    };

    cpu.set_new_register_value(register, new_value);
    cpu.set_flag("zero", new_value == 0);

    if new_value == 0 {
        out.push_str("; Zero flag set\n");
    }
}

/// ADD/SUB immediate to accumulator (opcodes `0000010 w`, `0010110 w`).
pub fn immediate_to_accumulator(
    mnemonic: &str,
    byte: u8,
    i: usize,
    stream: &mut ByteStream,
    out: &mut String,
) {
    println!(
        "Found a {} immediate-to-accumulator instruction at index {}",
        mnemonic.to_uppercase(),
        i
    );

    let is_wide = byte & 0b1 == 0b1;
    let accumulator = fields::accumulator_name(is_wide);

    let immediate = if is_wide {
        next_i16(stream).to_string()
    } else {
        next_byte(stream).to_string()
    };

    out.push_str(&format!("{mnemonic} {accumulator}, {immediate}\n"));
}

/// CMP immediate to accumulator (opcode `0011110 w`).
///
/// This handler currently always reads a single immediate byte, matching the
/// original implementation.
pub fn cmp_immediate_to_accumulator(byte: u8, i: usize, stream: &mut ByteStream, out: &mut String) {
    println!("Found a CMP immediate-to-accumulator instruction at index {i}");

    let accumulator = fields::accumulator_name(byte & 0b1 == 0b1);
    let immediate = next_byte(stream);

    out.push_str(&format!("cmp {accumulator}, {immediate}\n"));
}
