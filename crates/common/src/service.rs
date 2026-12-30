use nekobus::{ServiceName, nats_url};

pub const PROJECT: &str = "bots";

#[derive(Clone, Copy, strum::IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub enum Service {
    Discord,
    Bank,
}

impl Service {
    pub async fn run(
        self,
        setup: impl AsyncFnOnce(&mut nekobus::Service) -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        nekobus::Service::nats(PROJECT, self.name(), &nats_url())
            .await?
            .run_with(setup)
            .await
    }
}

impl ServiceName for Service {
    fn name(&self) -> &'static str {
        self.into()
    }
}
