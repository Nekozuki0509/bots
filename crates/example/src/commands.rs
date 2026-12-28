//! コマンド、イベント、ボタンや選択メニュー。

use nekocord::*;

use crate::{config::CONFIG, db::COUNTERS};

const ADD: &str = "add";

pub fn register(bot: Bot) {
    bot.command("count", "カウンターを表示する").handle(count);
    // 再起動後も動くボタン
    bot.component(ADD).handle(add);
}

async fn count(cx: Cmd) -> anyhow::Result<()> {
    let user = cx.user.id.0;
    let now = COUNTERS.get(user).await?.unwrap_or_default().count;
    let button = cx.bot.button(ADD, user.to_string(), Button::primary("増やす"))?;
    cx.reply(format!("今は {now}"))
        .components([row([button])])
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
    let step = CONFIG.get().step;
    let now = COUNTERS.upsert(owner, |c| c.count += step).await?.count;
    press.set_message(format!("今は {now}")).await?;
    Ok(())
}
