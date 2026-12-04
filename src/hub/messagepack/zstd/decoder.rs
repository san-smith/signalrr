//! Zstd decoder used by the MessagePack+Zstd hub protocol.

use std::io::Read;

use ruzstd::decoding::StreamingDecoder;

use crate::hub::protocol::ProtocolError;

/// Decodes Zstd-compressed MessagePack field payloads.
pub trait ZstdDecoder: Send + Sync {
    fn decode(&self, data: &[u8]) -> Result<Vec<u8>, ProtocolError>;
}

/// Default Zstd decoder backed by the pure Rust `ruzstd` crate.
///
/// Decodes every frame of the payload; damaged or truncated data is an error, never a
/// partial result.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DefaultZstdDecoder;

impl ZstdDecoder for DefaultZstdDecoder {
    fn decode(&self, mut data: &[u8]) -> Result<Vec<u8>, ProtocolError> {
        let failed = |error: &dyn std::fmt::Display| {
            ProtocolError::InvalidPayload(format!("zstd decompression failed: {error}"))
        };
        let mut output = Vec::new();
        while !data.is_empty() {
            let mut frame = StreamingDecoder::new(&mut data).map_err(|error| failed(&error))?;
            frame
                .read_to_end(&mut output)
                .map_err(|error| failed(&error))?;
        }
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruzstd::encoding::{CompressionLevel, compress_to_vec};

    fn compress(data: &[u8]) -> Vec<u8> {
        compress_to_vec(data, CompressionLevel::Fastest)
    }

    #[test]
    fn decode_round_trips_payload() {
        let original = b"hello world, hello world, hello world".to_vec();
        let decoded = DefaultZstdDecoder.decode(&compress(&original)).unwrap();
        assert_eq!(decoded, original);
    }

    #[test]
    fn decode_reads_concatenated_frames() {
        let mut data = compress(b"hello ");
        data.extend(compress(b"world"));
        assert_eq!(DefaultZstdDecoder.decode(&data).unwrap(), b"hello world");
    }

    #[test]
    fn decode_rejects_truncated_data() {
        let data = compress(b"hello world, hello world, hello world");
        let error = DefaultZstdDecoder
            .decode(&data[..data.len() - 3])
            .expect_err("truncated frame must fail");
        assert!(matches!(error, ProtocolError::InvalidPayload(_)));
    }

    #[test]
    fn decode_rejects_garbage() {
        let error = DefaultZstdDecoder
            .decode(b"not zstd")
            .expect_err("garbage must fail");
        assert!(matches!(error, ProtocolError::InvalidPayload(_)));
    }
}
