//! 行の型とテーブル。起動時に、この定義が DB に適用される。

use common::example::Count;
use nekobus::Share;
use nekobus_db::{Database, Table, record};

#[record]
#[derive(Debug, Clone, Default, Share)]
#[share(Count)] // 他のモジュールに見せる型
pub struct Counter {
    #[key]
    #[share(skip)]
    pub user: u64,
    pub count: u32,
}

pub static DB: Database = Database::new().table::<Counter>();
pub static COUNTERS: Table<Counter> = Table::new(&DB);
