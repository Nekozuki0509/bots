use discord::discord::init;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init().await;

    Ok(())
}
