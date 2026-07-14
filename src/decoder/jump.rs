//! Handlers for conditional jump instructions.

use super::stream::{next_i8, ByteStream};

/// Conditional jump with an 8-bit signed displacement (JE, JL, JLE, JB, JBE, ...).
pub fn conditional(mnemonic: &str, i: usize, stream: &mut ByteStream, out: &mut String) {
    println!(
        "Found a {} instruction at index {}",
        mnemonic.to_uppercase(),
        i
    );

    let displacement = next_i8(stream);
    out.push_str(&format!("{mnemonic} {displacement}\n"));
}
