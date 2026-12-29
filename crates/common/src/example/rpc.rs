//! `ctx.request` で呼べる操作。

use nekobus::{Rpc, Shared};
use serde::{Deserialize, Serialize};

use crate::Service;

/// 今のカウントを読む。
#[derive(Serialize, Deserialize, Rpc)]
#[rpc(Service::Example -> Count)]
pub struct GetCount {
    pub user_id: u64,
}

#[derive(Serialize, Deserialize, Shared)]
pub struct Count {
    pub count: u32,
}
