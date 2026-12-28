//! `example` モジュールが受け付ける操作。

use serde::{Deserialize, Serialize};

pub const SERVICE: &str = "example";
pub const GET_COUNT: &str = "get_count";

#[derive(Serialize, Deserialize)]
pub struct GetCount {
    pub user_id: u64,
}

#[derive(Serialize, Deserialize)]
pub struct Count {
    pub count: u32,
}
