//! サービスの一覧。モジュールを足したら、ここにも足す。

use nekobus::{NATS_URL, ServiceName};

/// NATS 上の名前の先頭に付ける。
const PROJECT: &str = "bots";

/// 通信名は snake_case になる(`AutoVc` → `auto_vc`)。
/// DB 名、DB ユーザー名、スラッシュコマンドの先頭にも使うので、後から変えない。
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub enum Service {
    Discord,
    Example,
}

impl Service {
    /// このモジュールとして NATS につなぐ。返ったものに処理を載せて `run` する。
    pub async fn connect(self) -> anyhow::Result<nekobus::Service> {
        nekobus::Service::nats(PROJECT, self.name(), NATS_URL).await
    }
}

impl ServiceName for Service {
    fn name(&self) -> &'static str {
        self.into()
    }
}
