//! 機能モジュールの骨格。`bots` の直下で `cargo run -p example`。
//! 新しいモジュールは、このクレートをコピーして `example` を置き換える。

mod api;
mod commands;
mod config;
mod db;

use common::example::SERVICE;
use nekobus::{NATS_URL, Service};
use nekocord::BOT;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. 環境変数と設定(誤りはここで止める)
    dotenv::from_filename(format!("env/{SERVICE}.env")).ok();
    config::CONFIG.load()?;

    // 2. DB
    db::init(SERVICE).await?;

    // 3〜5. Service に処理を載せる
    let mut service = Service::nats(SERVICE, NATS_URL).await?;
    api::register(&mut service);
    commands::register();
    service.add(BOT); // BOT への登録は、この行より前に済ませる

    // 6.
    service.run().await
}
