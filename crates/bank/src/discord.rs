use std::time::SystemTime;

use common::common::bank::{Account, Borrow, GetAccount, MakeAccount, Refusal, Repay};
use nekobus::Service;
use nekocord::{Bot, Button, Cmd, Embed, Modal, Permissions, Press, User, command, mins, row};

use crate::db::DEBT_RATE;

const CREATE: &str = "create";
const SHOW: &str = "show";
const BORROW: &str = "borrow";
const REPAY: &str = "repay";

pub fn register(service: &mut Service) {
    let bot = Bot::new(service);
    bot.component(CREATE).handle(create);
    bot.component(SHOW).handle(show);
    bot.component(BORROW).handle(borrow);
    bot.component(REPAY).handle(repay);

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
                        cx.bot
                            .button(BORROW, "", Button::secondary("借りる").opens_modal())?,
                        cx.bot
                            .button(REPAY, "", Button::secondary("返す").opens_modal())?,
                    ]))
                    .await?;

                anyhow::Ok(())
            }),
    ]);
}

async fn create(press: Press, _: String) -> anyhow::Result<()> {
    finish(
        &press,
        press
            .request(&MakeAccount {
                id: press.user.id.0.to_string(),
            })
            .await?,
    )
    .await?;

    Ok(())
}

async fn show(press: Press, _: String) -> anyhow::Result<()> {
    finish(
        &press,
        press
            .request(&GetAccount {
                id: press.user.id.0.to_string(),
            })
            .await?,
    )
    .await?;

    Ok(())
}

async fn borrow(press: Press, _: String) -> anyhow::Result<()> {
    let question = |amount: u64| {
        let debt = amount.saturating_mul(DEBT_RATE).div_ceil(100);
        format!(
            "{}借ります。借金は手数料込みで{}増えます。よろしいですか？",
            coin(amount),
            coin(debt)
        )
    };
    let Some((submit, amount)) = ask_amount(&press, "借りる", question).await? else {
        return Ok(());
    };
    let id = press.user.id.0.to_string();
    finish(&submit, press.request(&Borrow { id, amount }).await?).await
}

async fn repay(press: Press, _: String) -> anyhow::Result<()> {
    let question = |amount: u64| format!("{}返します。よろしいですか？", coin(amount));
    let Some((submit, amount)) = ask_amount(&press, "返す", question).await? else {
        return Ok(());
    };
    let id = press.user.id.0.to_string();
    finish(&submit, press.request(&Repay { id, amount }).await?).await
}

async fn ask_amount(
    press: &Press,
    title: &str,
    question: impl Fn(u64) -> String,
) -> anyhow::Result<Option<(Press, u64)>> {
    let Some(submit) = press
        .open_modal(Modal::new(title).short("amount", "金額"))
        .timeout(mins(5))
        .await?
    else {
        return Ok(None);
    };

    let amount = match submit.get("amount").trim().replace(',', "").parse::<u64>() {
        Ok(amount) if amount > 0 => amount,
        _ => {
            submit
                .reply_private("金額は1以上の半角数字で入力してください。")
                .await?;
            return Ok(None);
        }
    };

    let yes = submit.confirm(question(amount)).timeout(mins(1)).await?;
    Ok(yes.then_some((submit, amount)))
}

async fn finish(press: &Press, result: Result<Account, Refusal>) -> anyhow::Result<()> {
    match result {
        Ok(account) => press
            .reply_private("完了しました。")
            .embed(account_embed(&account, &press.user)),
        Err(refusal) => press.reply_private(explain(&refusal)),
    }
    .await?;
    Ok(())
}

fn explain(refusal: &Refusal) -> String {
    match refusal {
        Refusal::AlreadyExists => "既に口座が存在しています。".into(),
        Refusal::NotFound => {
            "口座が見つかりません。「口座作成」ボタンから口座を作成してください。".into()
        }
        Refusal::NotEnoughBalance { balance } => {
            format!("残高が足りません。(残高: {})", coin(*balance))
        }
        Refusal::TooMuchDebt { limit, debt, .. } => {
            format!(
                "借金の上限を超えます。(今の借金: {}、手数料込みの上限: {})",
                coin(*debt),
                coin(*limit)
            )
        }
        Refusal::OverPayment { debt } => {
            format!("借金より多くは返せません。(今の借金: {})", coin(*debt))
        }
    }
}

fn account_embed(account: &Account, user: &User) -> Embed {
    Embed::new()
        .title(format!("{}のWocatuコイン口座", user.username))
        .description(format!(
            "残高: {}\n借金: {}",
            coin(account.balance),
            coin(account.debt)
        ))
        .timestamp(SystemTime::now())
}

pub fn coin(amount: u64) -> String {
    let digits = amount.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    format!("{out} WCT")
}
