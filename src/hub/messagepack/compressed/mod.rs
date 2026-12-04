//! Frames shared by the custom compressed MessagePack hub protocols (`messagepack+brotli`,
//! `messagepack+zstd`). They differ from `messagepack` by a compression flag before the
//! payload; with `1` the payload is msgpack `bin` holding the compressed msgpack. Only the
//! codec differs between them.

mod parse;
mod write;

pub(crate) use write::write_message;

use crate::framing::BinaryMessageFormat;
use crate::hub::message::HubMessage;
use crate::hub::messagepack::parse::decode_message;
use crate::hub::protocol::{HubProtocolInput, ProtocolError};

/// Decompresses one payload.
pub(crate) type Decode<'a> = &'a dyn Fn(&[u8]) -> Result<Vec<u8>, ProtocolError>;

/// Parses the frames of a compressed protocol; `name` goes into the error on text input.
pub(crate) fn parse_messages(
    name: &str,
    input: HubProtocolInput<'_>,
    decode: Decode<'_>,
) -> Result<Vec<HubMessage>, ProtocolError> {
    let HubProtocolInput::Binary(bytes) = input else {
        return Err(ProtocolError::InvalidInput(format!(
            "invalid input for {name} hub protocol; expected binary"
        )));
    };

    let frames = BinaryMessageFormat::parse(bytes)?;
    if frames.is_empty() {
        return Err(ProtocolError::InvalidPayload(
            "cannot encode message which is null".into(),
        ));
    }

    let mut messages = Vec::new();
    for frame in frames {
        if frame.is_empty() {
            return Err(ProtocolError::InvalidPayload(
                "cannot encode message which is null".into(),
            ));
        }

        let (items, raw_arguments) = decode_message(&frame, 5)?;
        if items.is_empty() {
            return Err(ProtocolError::InvalidPayload(
                "cannot encode message which is null".into(),
            ));
        }

        if let Some(message) = parse::parse_message(&items, raw_arguments, decode)? {
            messages.push(message);
        }
    }

    Ok(messages)
}
