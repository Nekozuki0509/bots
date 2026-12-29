pub mod nats;
mod service;
pub mod structs;

pub use service::{PROJECT, Service};

// 各モジュールの api.rs(build.rs が集める)
include!(concat!(env!("OUT_DIR"), "/modules.rs"));
