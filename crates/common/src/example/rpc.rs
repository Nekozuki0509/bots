//! `ctx.request` で呼べる操作。

use nekobus::{Rpc, ServiceName, Shared};
use serde::{Deserialize, Serialize};

use crate::Service;

/// 今のカウントを読む。
#[derive(Serialize, Deserialize)]
pub struct GetCount {
    pub user_id: u64,
}

#[derive(Serialize, Deserialize, Shared)]
pub struct Count {
    pub count: u32,
}

impl Rpc for GetCount {
    const SERVICE: &'static dyn ServiceName = &Service::Example;
    const OP: &'static str = "get_count";
    type Res = Count;
}
