//! Helpers for consuming bytes from the instruction stream.

use std::iter::Enumerate;
use std::slice::Iter;

/// The instruction byte stream: an enumerated iterator over the file buffer.
pub type ByteStream<'a> = Enumerate<Iter<'a, u8>>;

/// Consume the next byte, panicking if the stream ends mid-instruction.
pub fn next_byte(stream: &mut ByteStream) -> u8 {
    *stream
        .next()
        .expect("Unexpected end of instruction stream")
        .1
}

/// Consume the next byte as a signed 8-bit value.
pub fn next_i8(stream: &mut ByteStream) -> i8 {
    next_byte(stream) as i8
}

/// Consume the next two bytes as a little-endian signed 16-bit value.
pub fn next_i16(stream: &mut ByteStream) -> i16 {
    let lo = next_byte(stream);
    let hi = next_byte(stream);
    i16::from_le_bytes([lo, hi])
}

/// Consume the next two bytes as a little-endian unsigned 16-bit value.
pub fn next_u16(stream: &mut ByteStream) -> u16 {
    let lo = next_byte(stream);
    let hi = next_byte(stream);
    u16::from_le_bytes([lo, hi])
}
