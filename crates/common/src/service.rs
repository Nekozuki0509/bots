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
    /// このモジュールとして NATS につなぎ、`setup` で処理を載せてから動かす。
    /// `setup` の失敗と、動かしている間の警告やエラーは、管理者に届く。
    pub async fn run(
        self,
        setup: impl AsyncFnOnce(&mut nekobus::Service) -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        nekobus::Service::nats(PROJECT, self.name(), &nats_url())
            .await?
            .run_with(setup)
            .await
    }
}

impl ServiceName for Service {
    fn name(&self) -> &'static str {
        self.into()
    }
}
