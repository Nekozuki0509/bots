mod db;
mod discord;

use common::service::Service;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::from_filename("env/bank.env").ok();

    Service::Bank
        .run(async |service| {
            db::register(service).await?;
            discord::register(service);

            Ok(())
        })
        .await
}
