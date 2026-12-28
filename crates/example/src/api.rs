//! 他のモジュールから呼ばれる処理。型は `common::example` に置く。

use common::example::{Count, GetCount};
use nekobus::Service;

use crate::db;

pub fn register(service: &mut Service) {
    service.serve(|_ctx, req: GetCount| async move {
        let count = db::get_count(db::get(), req.user_id).await?;
        Ok(Count { count })
    });
}
