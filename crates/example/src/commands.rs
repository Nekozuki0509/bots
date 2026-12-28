//! コマンド、イベント、ボタンや選択メニュー。

use nekocord::*;

use crate::{config::CONFIG, db};

const ADD: &str = "example.add";

pub fn register() {
    BOT.command("count", "カウンターを表示する").handle(count);
    // 再起動後も動くボタン
    BOT.component(ADD).handle(add);
}

async fn count(cx: Cmd) -> anyhow::Result<()> {
    let user = cx.user.id.0;
    let now = db::get_count(db::get(), user).await?;
    let button = BOT.button(ADD, &user.to_string(), Button::primary("増やす"))?;
    cx.reply(format!("今は {now}"))
        .components([BOT.row([button])])
        .await?;
    Ok(())
}

/// `owner` はボタンを作ったときに入れたキー
async fn add(press: Press, owner: String) -> anyhow::Result<()> {
    let owner: u64 = owner.parse()?;
    // 押した人に権利があるかは、処理の中で確かめる
    if press.user.id.0 != owner {
        press
            .reply_private("自分のカウンターだけ増やせます")
            .await?;
        return Ok(());
    }
    let now = db::add_count(db::get(), owner, CONFIG.get().step).await?;
    press.update_message(format!("今は {now}")).await?;
    Ok(())
}
