//! All offsets refer to the current stream. A failed read never supplies a default value.
use crate::{Error, Result};

pub fn range(data: &[u8], start: usize, len: usize) -> Result<&[u8]> {
    data.get(start..)
        .and_then(|tail| tail.get(..len))
        .ok_or(Error::Malformed(
            "A document record extends beyond its stream.",
        ))
}

fn number<const N: usize>(data: &[u8], start: usize) -> Result<[u8; N]> {
    range(data, start, N)?
        .try_into()
        .map_err(|_| Error::Internal)
}

pub fn u16le(data: &[u8], offset: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(number(data, offset)?))
}

pub fn u32le(data: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(number(data, offset)?))
}

pub fn u16be(data: &[u8], offset: usize) -> Result<u16> {
    Ok(u16::from_be_bytes(number(data, offset)?))
}

pub fn u32be(data: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_be_bytes(number(data, offset)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn read_both_orders_without_wrapping_offsets() {
        let data = [1, 2, 3, 4];
        assert_eq!(u16le(&data, 2), Ok(1027));
        assert_eq!(u16be(&data, 1), Ok(515));
        assert_eq!(u32le(&data, 0), Ok(0x04030201));
        assert_eq!(u32be(&data, 0), Ok(0x01020304));
        assert!(range(&data, usize::MAX, 1).is_err());
        assert!(range(&data, 2, usize::MAX).is_err());
        assert!(u16le(&data, 3).is_err());
    }
}
