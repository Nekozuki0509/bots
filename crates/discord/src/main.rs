use std::time::SystemTime;

use common::service::Service;
use nekocord::{Bot, Cmd, Discord, Intents, Permissions, ReportTo, command};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::from_filename("env/discord.env").ok();

    Service::Discord
        .run(async |service| {
            let id = |name: &str| -> anyhow::Result<u64> { Ok(std::env::var(name)?.parse()?) };
            let reports = ReportTo::channel(id("REPORT_CHANNEL")?).user(id("REPORT_USER")?);
            let host = Discord::host(std::env::var("TOKEN")?);
            service.add(host.intents(Intents::all()).report_to(reports));

            let bot = Bot::new(service);
            bot.commands([
                command("ping", "connection test").handle(|cx: Cmd| async move {
                    cx.reply("pong").await?;
                    anyhow::Ok(())
                }),
                command("report-test", "notify checker")
                    .permission(Permissions::ADMINISTRATOR)
                    .handle(async |cx: Cmd| {
                        cx.notify("通知テスト: notify").await?;
                        anyhow::bail!("通知テスト: bail {:?}", SystemTime::now());
                    }),
            ]);

            Ok(())
        })
        .await
}
