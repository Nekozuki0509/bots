//! 機能モジュールの骨格。`bots` の直下で `cargo run -p example`。
//! 新しいモジュールは、このクレートをコピーして `example` を置き換える。

mod api;
mod commands;
mod config;
mod db;

use common::{PROJECT, Service};
use nekocord::BOT;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::from_filename("env/example.env").ok();

    // 中で失敗したら、管理者に知らせてから終了する
    Service::Example
        .run(async |service| {
            config::CONFIG.load()?;
            db::DB.connect(PROJECT, service.name()).await?;

            api::register(service);
            commands::register();
            service.add(BOT); // BOT への登録は、この行より前に済ませる
            Ok(())
        })
        .await
}
