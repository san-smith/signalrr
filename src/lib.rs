//! Rust client for ASP.NET Core SignalR.
//!
//! # Quick start
//!
//! ```no_run
//! use signalrr::HubConnection;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), signalrr::Error> {
//!     let connection = HubConnection::builder("https://example.com/signalr")
//!         .with_access_token(|| async { Ok(String::new()) })
//!         .build();
//!
//!     connection.start().await?;
//!     println!("Connected: {:?}", connection.connection_id().await);
//!     connection.close().await?;
//!     Ok(())
//! }
//! ```

mod access_token;
mod bus;
mod connection;
mod error;
mod framing;
mod handshake;
mod hub;
mod negotiate;
mod transport;

pub mod builder;
pub mod hub_connection;
#[cfg(feature = "test-support")]
pub mod test_support;

pub use access_token::{AccessTokenFactory, factory as access_token_factory};
pub use builder::HubConnectionBuilder;
pub use bus::{
    ClientHandlerId, ClientMethodHandler, ClientMethodOutput, INVOCATION_CANCELED_MESSAGE,
    MessageBus,
};
pub use error::{Error, FramingError};
pub use framing::{BinaryMessageFormat, RECORD_SEPARATOR, TextMessageFormat};
pub use handshake::{
    HandshakeInput, HandshakeProtocol, HandshakeRequest, HandshakeResponse, HandshakeResult,
    LEGACY_HANDSHAKE_VERSION, RemainingData, resolve_handshake_version,
};
#[cfg(feature = "messagepack")]
pub use hub::MessagePackProtocol;
pub use hub::{
    AckMessage, Arguments, CancelInvocationMessage, CloseMessage, CompletionMessage, HubMessage,
    HubProtocol, HubProtocolInput, InvocationMessage, JsonProtocol, MessageType, PingMessage,
    ProtocolError, SequenceMessage, StreamInvocationMessage, StreamItemMessage,
};
#[cfg(feature = "messagepack-brotli")]
pub use hub::{BrotliDecoder, DefaultBrotliDecoder, MessagePackBrotliProtocol};
#[cfg(feature = "messagepack-zstd")]
pub use hub::{DefaultZstdDecoder, MessagePackZstdProtocol, ZstdDecoder};
pub use hub_connection::{
    ClientUploadStream, CloseCallback, DEFAULT_KEEP_ALIVE_INTERVAL, DEFAULT_SERVER_TIMEOUT,
    DEFAULT_STATEFUL_RECONNECT_BUFFER_SIZE, DefaultReconnectPolicy, HubArgument, HubConnection,
    HubConnectionState, HubMethodStream, ReconnectedCallback, ReconnectingCallback, RetryContext,
    RetryPolicy, TransportCloseInfo,
};
pub use negotiate::{
    NegotiateOptions, NegotiateResponse, NegotiateResult, build_websocket_url, negotiate,
    negotiate_with_client, negotiate_with_token_factory,
};
pub use transport::{
    TransferFormat, TransportMessage, TransportSendQueue, WebSocketConnectOptions,
    WebSocketTransport,
};
