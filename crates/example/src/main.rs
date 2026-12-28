//! 機能モジュールの骨格。`bots` の直下で `cargo run -p example`。
//! 新しいモジュールは、このクレートをコピーして `example` を置き換える。

mod api;
mod commands;
mod config;
mod db;

use common::Service;
use nekobus::ServiceName;
use nekocord::BOT;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let me = Service::Example;

    // 1. 環境変数と設定(誤りはここで止める)
    dotenv::from_filename(format!("env/{}.env", me.name())).ok();
    config::CONFIG.load()?;

    // 2. DB
    db::init(me.name()).await?;

    // 3〜5. Service に処理を載せる
    let mut service = me.connect().await?;
    api::register(&mut service);
    commands::register();
    service.add(BOT); // BOT への登録は、この行より前に済ませる

    // 6.
    service.run().await
}
