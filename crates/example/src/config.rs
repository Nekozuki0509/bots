//! 人が編集する設定。

use nekobus_state::Shared;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Config {
    /// ボタン1回で増える数
    pub step: u32,
}

pub static CONFIG: Shared<Config> = Shared::toml("config/example.toml");
