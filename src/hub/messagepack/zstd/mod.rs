//! MessagePack+Zstd hub protocol (`messagepack+zstd`, version 2).

mod decoder;

use std::sync::Arc;

pub use decoder::{DefaultZstdDecoder, ZstdDecoder};

use crate::hub::message::HubMessage;
use crate::hub::messagepack::compressed;
use crate::hub::protocol::{HubProtocol, HubProtocolInput, ProtocolError};
use crate::transport::TransferFormat;

/// MessagePack hub protocol with Zstd-compressed field payloads.
#[derive(Clone)]
pub struct MessagePackZstdProtocol {
    decoder: Arc<dyn ZstdDecoder>,
}

impl Default for MessagePackZstdProtocol {
    fn default() -> Self {
        Self {
            decoder: Arc::new(DefaultZstdDecoder),
        }
    }
}

impl MessagePackZstdProtocol {
    pub fn new(decoder: Arc<dyn ZstdDecoder>) -> Self {
        Self { decoder }
    }
}

impl HubProtocol for MessagePackZstdProtocol {
    fn name(&self) -> &str {
        "messagepack+zstd"
    }

    fn version(&self) -> i32 {
        2
    }

    fn transfer_format(&self) -> TransferFormat {
        TransferFormat::Binary
    }

    fn parse_messages(
        &self,
        input: HubProtocolInput<'_>,
    ) -> Result<Vec<HubMessage>, ProtocolError> {
        compressed::parse_messages(self.name(), input, &|data| self.decoder.decode(data))
    }

    fn write_message(&self, message: &HubMessage) -> Result<Vec<u8>, ProtocolError> {
        compressed::write_message(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::message::InvocationMessage;
    use ruzstd::encoding::{CompressionLevel, compress_to_vec};

    #[test]
    fn parses_invocation_with_compressed_arguments() {
        let mut arguments = Vec::new();
        rmpv::encode::write_value(
            &mut arguments,
            &rmpv::Value::Array(vec![rmpv::Value::String("arg".into())]),
        )
        .unwrap();
        let frame = rmpv::Value::Array(vec![
            rmpv::Value::from(1),
            rmpv::Value::Map(vec![]),
            rmpv::Value::Nil,
            rmpv::Value::String("target".into()),
            rmpv::Value::from(1),
            rmpv::Value::Binary(compress_to_vec(&arguments[..], CompressionLevel::Fastest)),
        ]);
        let mut packed = Vec::new();
        rmpv::encode::write_value(&mut packed, &frame).unwrap();

        let decoded = MessagePackZstdProtocol::default()
            .parse_messages(HubProtocolInput::Binary(
                &crate::BinaryMessageFormat::write(&packed),
            ))
            .unwrap();

        let [HubMessage::Invocation(message)] = decoded.as_slice() else {
            panic!("expected one invocation, got {decoded:?}");
        };
        assert_eq!(message.target, "target");
        assert_eq!(
            message.arguments.to_json().unwrap(),
            vec![serde_json::json!("arg")]
        );
    }

    #[test]
    fn round_trip_uncompressed_invocation() {
        let original = HubMessage::Invocation(InvocationMessage {
            headers: Default::default(),
            invocation_id: Some("id".into()),
            target: "target".into(),
            arguments: vec![serde_json::json!("arg")].into(),
            stream_ids: None,
        });

        let protocol = MessagePackZstdProtocol::default();
        let encoded = protocol.write_message(&original).unwrap();
        let decoded = protocol
            .parse_messages(HubProtocolInput::Binary(&encoded))
            .unwrap();

        let [HubMessage::Invocation(message)] = decoded.as_slice() else {
            panic!("expected one invocation, got {decoded:?}");
        };
        assert_eq!(message.target, "target");
        assert_eq!(
            message.arguments.to_json().unwrap(),
            vec![serde_json::json!("arg")]
        );
    }

    #[test]
    fn parse_messages_rejects_text_input() {
        let error = MessagePackZstdProtocol::default()
            .parse_messages(HubProtocolInput::Text("{}"))
            .expect_err("text input should fail");
        assert!(matches!(error, ProtocolError::InvalidInput(_)));
    }
}
