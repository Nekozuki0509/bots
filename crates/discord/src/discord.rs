use std::env;

use anyhow::Result;
use dotenv::dotenv;
use serenity::model::gateway::Ready;
use serenity::{async_trait, prelude::*};

use crate::nats;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, _: Context, ready: Ready) {
        println!("{} is connected!", ready.user.name);
        nats::init();
    }
}

pub async fn init() -> Result<()> {
    dotenv()?;

    let mut client = Client::builder(&env::var("TOKEN")?, GatewayIntents::non_privileged())
        .event_handler(Handler)
        .await?;

    client
        .start()
        .await
        .map_err(|e| anyhow::anyhow!("start error: {e}"))
}
