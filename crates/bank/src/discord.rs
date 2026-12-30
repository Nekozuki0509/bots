use std::time::SystemTime;

use common::common::bank::{GetAccount, MakeAccount, Refusal};
use nekobus::Service;
use nekocord::{Bot, Button, Cmd, Embed, Permissions, Press, command, row};

const CREATE: &str = "create";
const SHOW: &str = "show";

pub fn register(service: &mut Service) {
    let bot = Bot::new(service);
    bot.component(CREATE).handle(create);
    bot.component(SHOW).handle(show);
    bot.commands([
        command("ping", "connection test").handle(async |cx: Cmd| {
            cx.reply("pong").await?;
            anyhow::Ok(())
        }),
        command("report-test", "notify checker")
            .permission(Permissions::ADMINISTRATOR)
            .handle(async |cx: Cmd| {
                cx.notify("通知テスト: notify").await?;
                anyhow::bail!("通知テスト: bail {:?}", SystemTime::now());
            }),
        command("init", "put account management panel in this channel")
            .permission(Permissions::ADMINISTRATOR)
            .handle(async |cx: Cmd| {
                cx.reply("")
                    .embed(Embed::new().title("Wocatuコイン口座管理パネル"))
                    .components(row([
                        cx.bot.button(CREATE, "", Button::primary("口座作成"))?,
                        cx.bot.button(SHOW, "", Button::success("口座確認"))?,
                    ]))
                    .await?;

                anyhow::Ok(())
            }),
    ]);
}

async fn create(press: Press, _: String) -> anyhow::Result<()> {
    match press
        .request(&MakeAccount {
            id: press.user.id.0.to_string(),
        })
        .await?
    {
        Ok(_) => return show(press, String::new()).await,
        Err(Refusal::AlreadyExists) => {
            press
                .reply_private(
                    "既に口座が存在しています。「口座確認」ボタンで口座を確認してください。",
                )
                .await?
        }
        Err(refusal) => anyhow::bail!("UNEXPECTED FAIL IN CREATE ACCOUNT: {refusal:?}"),
    };

    Ok(())
}

async fn show(press: Press, _: String) -> anyhow::Result<()> {
    match press
        .request(&GetAccount {
            id: press.user.id.0.to_string(),
        })
        .await?
    {
        Ok(account) => press.reply_private("").embed(
            Embed::new()
                .title(format!("{}のWocatuコイン口座", press.user.username))
                .description(format!("残高: {}\n借金: {}", account.balance, account.debt))
                .timestamp(SystemTime::now()),
        ),
        Err(Refusal::NotFound) => press
            .reply_private("口座が見つかりません。「口座作成」ボタンから口座を作成してください。"),
        Err(refusal) => anyhow::bail!("UNEXPECTED FAIL IN SHOW ACCOUNT: {refusal:?}"),
    }
    .await?;

    Ok(())
}
