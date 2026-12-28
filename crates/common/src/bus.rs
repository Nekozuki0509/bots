use nekobus::{ServiceName, nats_url};

pub const PROJECT: &str = "bots";

#[derive(Clone, Copy, strum::IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub enum Service {
    Discord,
}

impl Service {
    pub async fn connect(self) -> anyhow::Result<nekobus::Service> {
        nekobus::Service::nats(PROJECT, self.name(), &nats_url()).await
    }
}

impl ServiceName for Service {
    fn name(&self) -> &'static str {
        self.into()
    }
}
