//! Instruction decoder for 8086 machine code.
//!
//! [`decode`] walks the binary instruction stream, dispatches each opcode to
//! the matching handler and returns the disassembled listing. When simulation
//! is enabled, register/flag effects are applied to the given [`CpuState`] and
//! annotated as comments in the output.

mod arithmetic;
mod fields;
mod jump;
mod mov;
mod operand;
mod stream;

use crate::cpu_state::CpuState;
use stream::ByteStream;

/// Decode (and optionally simulate) a buffer of 8086 machine code, returning
/// the disassembled listing.
pub fn decode(buffer: &[u8], should_sim: bool, cpu_state: &mut CpuState) -> String {
    let mut out = String::from("bits 16\n\n");
    let mut stream: ByteStream = buffer.iter().enumerate();

    while let Some((i, &byte)) = stream.next() {
        decode_instruction(byte, i, &mut stream, &mut out, should_sim, cpu_state);
    }

    out
}

/// Dispatch a single instruction based on its opcode prefix. Opcodes are
/// matched from the shortest prefix (4 bits) to the full byte; unknown bytes
/// are silently skipped.
fn decode_instruction(
    byte: u8,
    i: usize,
    stream: &mut ByteStream,
    out: &mut String,
    should_sim: bool,
    cpu_state: &mut CpuState,
) {
    let first_four_bits = byte >> 4;
    let first_six_bits = byte >> 2;
    let first_seven_bits = byte >> 1;

    // 4-bit opcodes
    if first_four_bits == 0b1011 {
        let sim = if should_sim { Some(cpu_state) } else { None };
        return mov::immediate_to_register(byte, i, stream, out, sim);
    }

    // 6-bit opcodes
    match first_six_bits {
        0b100010 => {
            let sim = if should_sim { Some(cpu_state) } else { None };
            return mov::rm_to_from_register(byte, i, stream, out, sim);
        }
        0b000000 => return arithmetic::rm_with_register("add", byte, i, stream, out),
        0b001010 => return arithmetic::rm_with_register("sub", byte, i, stream, out),
        0b001110 => return arithmetic::rm_with_register("cmp", byte, i, stream, out),
        0b100000 => {
            let sim = if should_sim { Some(cpu_state) } else { None };
            return arithmetic::immediate_to_rm(byte, i, stream, out, sim);
        }
        _ => {}
    }

    // 7-bit opcodes
    match first_seven_bits {
        0b0000010 => return arithmetic::immediate_to_accumulator("add", byte, i, stream, out),
        0b0010110 => return arithmetic::immediate_to_accumulator("sub", byte, i, stream, out),
        0b0011110 => return arithmetic::cmp_immediate_to_accumulator(byte, i, stream, out),
        0b1100011 => return mov::immediate_to_rm(byte, i, stream, out),
        0b1010000 => return mov::memory_to_accumulator(byte, i, stream, out),
        0b1010001 => return mov::accumulator_to_memory(byte, i, stream, out),
        _ => {}
    }

    // Full-byte opcodes (conditional jumps)
    match byte {
        0b01110100 => jump::conditional("je", i, stream, out),
        0b01111100 => jump::conditional("jl", i, stream, out),
        0b01111110 => jump::conditional("jle", i, stream, out),
        0b01110010 => jump::conditional("jb", i, stream, out),
        0b01110110 => jump::conditional("jbe", i, stream, out),
        _ => {}
    }
}
