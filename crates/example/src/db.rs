//! 行の型とクエリ。DB に触るのはこのファイルだけ。

use std::sync::OnceLock;

use anyhow::Context as _;
use surrealdb::{
    Surreal,
    engine::any::{self, Any},
    opt::auth::Database,
    types::SurrealValue,
};

pub type Db = Surreal<Any>;

static DB: OnceLock<Db> = OnceLock::new();

#[derive(SurrealValue)]
struct Counter {
    count: u32,
}

/// 接続して、テーブル定義を適用する。
pub async fn init(module: &str) -> anyhow::Result<()> {
    let db = connect(module).await?;
    apply_schema(&db).await?;
    DB.set(db).ok().context("DB は初期化済みです")
}

/// # Panics
/// `init` より前に呼んだ場合。
pub fn get() -> &'static Db {
    DB.get().expect("db::init を先に呼ぶ")
}

/// TODO: `nekobus-db` が反映されたら、`nekobus_db::connect(module)` に置き換える。
async fn connect(module: &str) -> anyhow::Result<Db> {
    let var = |name: &str, default: &str| std::env::var(name).unwrap_or_else(|_| default.into());
    let url = var("NEKOBUS_DB_URL", "ws://127.0.0.1:8000");
    let namespace = var("NEKOBUS_DB_NS", "bots");
    let password = std::env::var("NEKOBUS_DB_PASSWORD")
        .context("環境変数 NEKOBUS_DB_PASSWORD がありません")?;

    let db = any::connect(url.as_str()).await?;
    db.signin(Database {
        namespace: namespace.clone(),
        database: module.into(),
        username: module.into(),
        password,
    })
    .await?;
    db.use_ns(namespace).use_db(module).await?;
    Ok(db)
}

async fn apply_schema(db: &Db) -> anyhow::Result<()> {
    db.query(include_str!("../schema.surql")).await?.check()?;
    Ok(())
}

pub async fn get_count(db: &Db, user: u64) -> anyhow::Result<u32> {
    let row: Option<Counter> = db.select(("counter", user.to_string())).await?;
    Ok(row.map_or(0, |c| c.count))
}

/// 読んでから書くのでトランザクションにする。競合などで失敗したら読み直す。
pub async fn add_count(db: &Db, user: u64, step: u32) -> anyhow::Result<u32> {
    let mut attempt = 0;
    loop {
        match try_add_count(db, user, step).await {
            Ok(count) => return Ok(count),
            Err(_) if attempt < 3 => attempt += 1,
            Err(e) => return Err(e.into()),
        }
    }
}

async fn try_add_count(db: &Db, user: u64, step: u32) -> surrealdb::Result<u32> {
    let id = user.to_string();
    let tx = db.clone().begin().await?;
    let row: Option<Counter> = tx.select(("counter", id.as_str())).await?;
    let count = row.map_or(0, |c| c.count) + step;
    let _: Option<Counter> = tx
        .upsert(("counter", id.as_str()))
        .content(Counter { count })
        .await?;
    tx.commit().await?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(flavor = "multi_thread")]
    async fn counts() -> anyhow::Result<()> {
        let db = any::connect("mem://").await?;
        db.use_ns("test").use_db("example").await?;
        apply_schema(&db).await?;
        apply_schema(&db).await?; // 再起動しても通る

        assert_eq!(get_count(&db, 1).await?, 0);
        assert_eq!(add_count(&db, 1, 2).await?, 2);
        assert_eq!(add_count(&db, 1, 2).await?, 4);
        assert_eq!(get_count(&db, 1).await?, 4);
        assert_eq!(get_count(&db, 2).await?, 0);
        Ok(())
    }
}
