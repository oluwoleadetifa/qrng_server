use std::fs::File;
use std::io::{Read, Result};

/// Reads `num_bytes` of high-entropy random data from /dev/qrandom0
pub fn read_qrng_bytes(num_bytes: usize) -> Result<Vec<u8>> {
    let mut file = File::open("/dev/qrandom0")?;
    let mut buffer = vec![0u8; num_bytes];
    file.read_exact(&mut buffer)?;
    Ok(buffer)
}
