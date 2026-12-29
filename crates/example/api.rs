//! `example` が他のモジュールに見せる型。`common::example` として読み込まれる。
//!
//! ここは `common` の一部なので、`src` の中身は使えない。

use nekobus::{Rpc, ServiceName};
use serde::{Deserialize, Serialize};

use crate::Service;

/// 今のカウントを読む。
#[derive(Serialize, Deserialize)]
pub struct GetCount {
    pub user_id: u64,
}

#[derive(Serialize, Deserialize)]
pub struct Count {
    pub count: u32,
}

impl Rpc for GetCount {
    const SERVICE: &'static dyn ServiceName = &Service::Example;
    const OP: &'static str = "get_count";
    type Res = Count;
}
