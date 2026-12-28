//! 他のモジュールから呼ばれる処理。型は `common::example` に置く。

use common::example::{Count, GetCount};
use nekobus::Service;

use crate::db::COUNTERS;

pub fn register(service: &mut Service) {
    service.serve(|_ctx, req: GetCount| async move {
        let counter = COUNTERS.get(req.user_id).await?.unwrap_or_default();
        Ok(Count {
            count: counter.count,
        })
    });
}
