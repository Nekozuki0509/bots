//! サービスの一覧。モジュールを足したら、ここにも足す。

use nekobus::{ServiceName, nats_url};

/// プロジェクト名。NATS 上の名前の先頭と、DB の Namespace に使う。
pub const PROJECT: &str = "bots";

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
        nekobus::Service::nats(PROJECT, self.name(), &nats_url()).await
    }
}

impl ServiceName for Service {
    fn name(&self) -> &'static str {
        self.into()
    }
}
