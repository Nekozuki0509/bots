//! サービスの一覧。モジュールを足したら、ここにも足す。

use nekobus::ServiceName;

/// 通信名は snake_case になる(`AutoVc` → `auto_vc`)。
/// DB 名、DB ユーザー名、スラッシュコマンドの先頭にも使うので、後から変えない。
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub enum Service {
    Discord,
    Example,
}

impl ServiceName for Service {
    fn name(&self) -> &'static str {
        self.into()
    }
}
