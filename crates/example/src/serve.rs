//! 他のモジュールから呼ばれる処理。型は `common::example` に置く。

use common::example::GetCount;
use nekobus::Service;

use crate::db::COUNTERS;

pub fn register(service: &mut Service) {
    service.serve(|_ctx, req: GetCount| async move {
        Ok(COUNTERS.get(req.user_id).await?.unwrap_or_default().into())
    });
}
