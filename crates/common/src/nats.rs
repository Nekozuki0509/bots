use std::{collections::HashMap, sync::Arc, time::Duration};

use async_nats::{
    Client,
    jetstream::{
        self, AckKind,
        consumer::{AckPolicy, pull},
        stream::{self, RetentionPolicy, StorageType},
    },
};
use bytes::Bytes;
use futures::{StreamExt, future::BoxFuture};
use serde::{Serialize, de::DeserializeOwned};

pub const NATS_URL: &str = "nats://127.0.0.1:4222";

const RPC_PREFIX: &str = "bots_call";
const JOB_PREFIX: &str = "bots_job";
const JOB_STREAM: &str = "bots_stream";

fn rpc_subject(service: &str, op: &str) -> String {
    format!("{RPC_PREFIX}.{service}.{op}")
}

fn job_subject(service: &str, op: &str) -> String {
    format!("{JOB_PREFIX}.{service}.{op}")
}

type Reply = Result<Vec<u8>, String>;
type Handler = Arc<dyn Fn(Client, Bytes) -> BoxFuture<'static, Reply> + Send + Sync>;

enum JobOutcome {
    Done,
    Retry(String),
    Drop(String),
}
type JobHandler = Arc<dyn Fn(Client, Bytes) -> BoxFuture<'static, JobOutcome> + Send + Sync>;

pub struct Service {
    client: Client,
    name: String,
    ops: HashMap<String, Handler>,
    jobs: HashMap<String, JobHandler>,
}

impl Service {
    pub fn new(client: Client, name: &str) -> Self {
        assert!(
            !name.is_empty() && !name.contains(['.', '*', '>', ' ']),
            "invalid service name: {name}"
        );

        Self {
            client,
            name: name.to_string(),
            ops: HashMap::new(),
            jobs: HashMap::new(),
        }
    }

    pub fn handle<Req, Resp, F, Fut>(mut self, op: &str, f: F) -> Self
    where
        Req: DeserializeOwned + Send + 'static,
        Resp: Serialize + Send + 'static,
        F: Fn(Client, Req) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = anyhow::Result<Resp>> + Send + 'static,
    {
        let f = Arc::new(f);
        let handler: Handler = Arc::new(move |client, payload: Bytes| {
            let f = f.clone();
            Box::pin(async move {
                postcard::to_allocvec(
                    &f(
                        client,
                        postcard::from_bytes(&payload).map_err(|e| format!("bad request: {e}"))?,
                    )
                    .await
                    .map_err(|e| format!("{e:#}"))?,
                )
                .map_err(|e| format!("encode failed: {e}"))
            })
        });
        let old = self.ops.insert(op.to_string(), handler);
        assert!(old.is_none(), "op registered twice: {}.{op}", self.name);

        self
    }

    pub fn handle_job<Req, F, Fut>(mut self, op: &str, f: F) -> Self
    where
        Req: DeserializeOwned + Send + 'static,
        F: Fn(Client, Req) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = anyhow::Result<()>> + Send + 'static,
    {
        let f = Arc::new(f);
        let handler: JobHandler = Arc::new(move |client, payload: Bytes| {
            let f = f.clone();
            Box::pin(async move {
                let req: Req = match postcard::from_bytes(&payload) {
                    Ok(r) => r,
                    Err(e) => return JobOutcome::Drop(format!("bad request: {e}")),
                };
                match f(client, req).await {
                    Ok(()) => JobOutcome::Done,
                    Err(e) => JobOutcome::Retry(format!("{e:#}")),
                }
            })
        });
        let old = self.jobs.insert(op.to_string(), handler);
        assert!(old.is_none(), "job registered twice: {}.{op}", self.name);

        self
    }

    pub async fn run(self) -> anyhow::Result<()> {
        let Self {
            client,
            name,
            ops,
            jobs,
        } = self;
        let rpc = run_rpc(client.clone(), name.clone(), ops);
        if jobs.is_empty() {
            return rpc.await;
        }
        let job = run_jobs(client, name, jobs);
        tokio::select! {
            r = rpc => r,
            r = job => r,
        }
    }
}

async fn run_rpc(
    client: Client,
    name: String,
    ops: HashMap<String, Handler>,
) -> anyhow::Result<()> {
    let mut sub = client
        .queue_subscribe(rpc_subject(&name, ">"), name.clone())
        .await?;
    let prefix = format!("{RPC_PREFIX}.{name}.");

    while let Some(msg) = sub.next().await {
        let Some(reply) = msg.reply.clone() else {
            continue;
        };
        let Some(op) = msg.subject.as_str().strip_prefix(prefix.as_str()) else {
            continue;
        };

        let handler = ops.get(op).cloned();
        let client = client.clone();
        let label = format!("{name}.{op}");
        tokio::spawn(async move {
            let result: Reply = match handler {
                Some(h) => h(client.clone(), msg.payload).await,
                None => Err(format!("unknown op: {label}")),
            };
            if let Ok(bytes) = postcard::to_allocvec(&result)
                && let Err(e) = client.publish(reply, bytes.into()).await
            {
                eprintln!("[{label}] reply failed: {e}");
            }
        });
    }

    Ok(())
}

async fn job_stream(js: &jetstream::Context) -> anyhow::Result<stream::Stream> {
    Ok(js
        .get_or_create_stream(stream::Config {
            name: JOB_STREAM.to_string(),
            subjects: vec![format!("{JOB_PREFIX}.>")],
            retention: RetentionPolicy::WorkQueue,
            storage: StorageType::File,
            max_age: Duration::from_secs(7 * 24 * 3600),
            duplicate_window: Duration::from_secs(120),
            ..Default::default()
        })
        .await
        .map_err(|e| anyhow::anyhow!("create stream {JOB_STREAM}: {e}"))?)
}

async fn run_jobs(
    client: Client,
    name: String,
    jobs: HashMap<String, JobHandler>,
) -> anyhow::Result<()> {
    let js = jetstream::new(client.clone());
    let stream = job_stream(&js).await?;

    let consumer = stream
        .get_or_create_consumer(
            &name,
            pull::Config {
                durable_name: Some(name.clone()),
                filter_subject: job_subject(&name, ">"),
                ack_policy: AckPolicy::Explicit,
                ack_wait: Duration::from_secs(60),
                max_deliver: 10,
                ..Default::default()
            },
        )
        .await
        .map_err(|e| anyhow::anyhow!("create consumer {name}: {e}"))?;

    let prefix = format!("{JOB_PREFIX}.{name}.");
    let mut messages = consumer
        .messages()
        .await
        .map_err(|e| anyhow::anyhow!("consume {name}: {e}"))?;

    while let Some(msg) = messages.next().await {
        let msg = match msg {
            Ok(m) => m,
            Err(e) => {
                eprintln!("[{name}] job stream error: {e}");
                continue;
            }
        };
        let Some(op) = msg.subject.as_str().strip_prefix(prefix.as_str()) else {
            continue;
        };
        let handler = jobs.get(op).cloned();
        let client = client.clone();
        let label = format!("{name}.{op}");

        tokio::spawn(async move {
            let outcome = match handler {
                Some(h) => h(client, msg.payload.clone()).await,
                None => JobOutcome::Drop(format!("unknown job: {label}")),
            };
            let ack = match outcome {
                JobOutcome::Done => msg.ack().await,
                JobOutcome::Retry(e) => {
                    eprintln!("[{label}] failed, will retry: {e}");
                    msg.ack_with(AckKind::Nak(Some(Duration::from_secs(5))))
                        .await
                }
                JobOutcome::Drop(e) => {
                    eprintln!("[{label}] dropped: {e}");
                    msg.ack_with(AckKind::Term).await
                }
            };
            if let Err(e) = ack {
                eprintln!("[{label}] ack failed: {e}");
            }
        });
    }
    Ok(())
}

fn decode<Resp: DeserializeOwned>(payload: &[u8], what: &str) -> anyhow::Result<Resp> {
    Ok(postcard::from_bytes(
        &postcard::from_bytes::<Reply>(payload)?.map_err(|e| anyhow::anyhow!("{what}: {e}"))?,
    )?)
}

pub async fn call<Resp: DeserializeOwned>(
    client: &Client,
    service: &str,
    op: &str,
    req: &impl Serialize,
) -> anyhow::Result<Resp> {
    decode(
        &client
            .request(rpc_subject(service, op), postcard::to_allocvec(req)?.into())
            .await
            .map_err(|e| anyhow::anyhow!("{service}.{op}: {e}"))?
            .payload,
        &format!("{service}.{op}"),
    )
}

pub async fn send(
    client: &Client,
    service: &str,
    op: &str,
    req: &impl Serialize,
) -> anyhow::Result<()> {
    let js = jetstream::new(client.clone());
    job_stream(&js).await?;
    js.publish(job_subject(service, op), postcard::to_allocvec(req)?.into())
        .await
        .map_err(|e| anyhow::anyhow!("send {service}.{op}: {e}"))?
        .await
        .map_err(|e| anyhow::anyhow!("send {service}.{op}: not stored: {e}"))?;

    Ok(())
}
