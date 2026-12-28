pub mod example;
pub mod nats;
mod service;
pub mod structs;

pub use service::Service;

/// NATS 上の名前の先頭に付ける。全サービスで `service.prefix(PREFIX)` を指定する。
pub const PREFIX: &str = "bots";
