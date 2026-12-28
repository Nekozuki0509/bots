//! 行の型とテーブル。起動時に、この定義が DB に適用される。

use nekobus_db::{Database, Table, record};

#[record]
#[derive(Debug, Clone, Default)]
pub struct Counter {
    #[key]
    pub user: u64,
    pub count: u32,
}

pub static DB: Database = Database::new().table::<Counter>();
pub static COUNTERS: Table<Counter> = Table::new(&DB);
