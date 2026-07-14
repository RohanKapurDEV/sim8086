//! Handlers for the MOV instruction family.

use crate::cpu_state::CpuState;

use super::fields;
use super::operand::{
    decode_reg_rm, decode_rm_operand, format_binary_op, parse_modrm, read_mov_immediate,
    with_size_prefix, RmOperand,
};
use super::stream::{next_byte, next_i16, ByteStream};

/// MOV immediate to register (opcode `1011 w reg`).
pub fn immediate_to_register(
    byte: u8,
    i: usize,
    stream: &mut ByteStream,
    out: &mut String,
    sim: Option<&mut CpuState>,
) {
    println!("Found an immediate-to-register instruction at index {i}");

    let is_wide = (byte >> 3) & 0b1 == 0b1;
    let reg = fields::register_name(byte & 0b111, is_wide);

    let (immediate, new_value) = if is_wide {
        let value = next_i16(stream);
        (value.to_string(), value as u16)
    } else {
        let value = next_byte(stream);
        (value.to_string(), value as u16)
    };

    out.push_str(&format!("mov {reg}, {immediate}\n"));

    if let Some(cpu) = sim {
        let current_value = cpu.get_register_value(reg);
        cpu.set_new_register_value(reg, new_value);
        out.push_str(&format!(
            "; {reg}: 0x{current_value:02x} -> 0x{new_value:02x}\n"
        ));
    }
}

/// MOV register/memory to/from register (opcode `100010 d w`).
pub fn rm_to_from_register(
    byte: u8,
    i: usize,
    stream: &mut ByteStream,
    out: &mut String,
    sim: Option<&mut CpuState>,
) {
    println!("Found a register/memory-to/from-register instruction at index {i}");

    let operands = decode_reg_rm(byte, i, stream);
    out.push_str(&format_binary_op("mov", &operands));

    // Simulation is only implemented for register-to-register moves.
    if let (Some(cpu), RmOperand::Register(rm)) = (sim, &operands.rm) {
        let (dest, src) = if operands.reg_is_dest {
            (operands.reg, *rm)
        } else {
            (*rm, operands.reg)
        };

        let current_value = cpu.get_register_value(dest);
        let new_value = cpu.get_register_value(src);
        cpu.set_new_register_value(dest, new_value);

        out.push_str(&format!(
            "; {dest}: 0x{current_value:02x} -> 0x{new_value:02x}\n"
        ));
    }
}

/// MOV immediate to register/memory (opcode `1100011 w`).
pub fn immediate_to_rm(byte: u8, i: usize, stream: &mut ByteStream, out: &mut String) {
    println!("Found an immediate-to-register/memory instruction at index {i}");

    let is_wide = byte & 0b1 == 0b1;
    let modrm = parse_modrm(next_byte(stream));
    assert_eq!(modrm.reg, 0b000); // the REG field is always 0b000 for this instruction

    let rm = decode_rm_operand(&modrm, is_wide, i, stream);
    let immediate = read_mov_immediate(stream, is_wide);

    match &rm {
        RmOperand::Register(_) => {
            out.push_str(&format!("mov {rm}, {immediate}\n"));
        }
        RmOperand::Memory(_) => {
            out.push_str(&format!(
                "mov {}, {}\n",
                rm,
                with_size_prefix(&immediate, is_wide)
            ));
        }
    }
}

/// MOV memory to accumulator (opcode `1010000 w`).
pub fn memory_to_accumulator(byte: u8, i: usize, stream: &mut ByteStream, out: &mut String) {
    println!("Found a memory-to-accumulator instruction at index {i}");

    let accumulator = fields::accumulator_name(byte & 0b1 == 0b1);
    let address = next_i16(stream);

    out.push_str(&format!("mov {accumulator}, [{address}]\n"));
}

/// MOV accumulator to memory (opcode `1010001 w`).
pub fn accumulator_to_memory(byte: u8, i: usize, stream: &mut ByteStream, out: &mut String) {
    println!("Found an accumulator-to-memory instruction at index {i}");

    let accumulator = fields::accumulator_name(byte & 0b1 == 0b1);
    let address = next_i16(stream);

    out.push_str(&format!("mov [{address}], {accumulator}\n"));
}
