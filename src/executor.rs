use crate::plan::Action;
use anyhow::{Result, anyhow};
use rand::Rng;
use tokio::time::sleep;
use std::time::Duration;

pub async fn apply_action(action: &Action) -> Result<()> {
    // Simulate real-world API latency (100ms to 2s variable)
    let latency = Duration::from_millis(rand::thread_rng().gen_range(100..2000));
    sleep(latency).await;

    // Simulate flaky cloud APIs (30% failure rate)
    // This models real scenarios: rate limiting, transient network issues,
    // temporary service unavailability, regional outages
    if rand::thread_rng().gen_bool(0.3) {
        return Err(anyhow!("Simulated cloud API failure"));
    }

    match action {
        Action::Scale { from, to } => {
            tracing::info!("⚡ Scaling replicas from {} → {}", from, to);
        }
        Action::UpdateImage { from, to } => {
            tracing::info!("🚀 Updating image {} → {}", from, to);
        }
        Action::NoOp(msg) => {
            tracing::info!("✓ NoOp: {}", msg);
        }
    }

    Ok(())
}
