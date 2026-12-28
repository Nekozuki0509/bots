use common::bus::Service;
use nekocord::{BOT, Cmd, Discord, Intents};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::from_filename("env/discord.env").ok();

    let mut service = Service::Discord.connect().await?;
    service.add(Discord::host(std::env::var("TOKEN")?).intents(Intents::all()));

    BOT.command("ping", "connection test")
        .handle(|cx: Cmd| async move {
            cx.reply("pong").await?;
            anyhow::Ok(())
        });
    service.add(BOT);

    service.run().await
}
