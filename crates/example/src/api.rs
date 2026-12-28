//! 他のモジュールから呼ばれる処理。型と名前は `common::example` に置く。

use common::example::{Count, GET_COUNT, GetCount};
use nekobus::Service;

use crate::db;

pub fn register(service: &mut Service) {
    service.handle(GET_COUNT, |_ctx, req: GetCount| async move {
        let count = db::get_count(db::get(), req.user_id).await?;
        Ok(Count { count })
    });
}
