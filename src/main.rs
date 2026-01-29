use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing::{info};
use rand::Rng;
use tokio::time::{sleep, Duration};
use std::time::Instant;
use tokio::sync::Semaphore;
use std::sync::Arc;

mod config;
mod plan;
mod state;
mod executor;

#[derive(Parser)]
#[command(name = "gitops")]
#[command(about = "A simple GitOps tool")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate the configuration file
    Validate {
        #[arg(short, long, default_value = "config/app.yaml")]
        config: String,
    },
    /// Apply the configuration
    Apply {
        #[arg(short, long, default_value = "config/app.yaml")]
        config: String,
    },
    /// Show status
    Status,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    
    // Start Prometheus metrics endpoint
    metrics_exporter_prometheus::PrometheusBuilder::new()
        .listen_address(([127, 0, 0, 1], 9000))
        .install()
        .expect("failed to install Prometheus recorder");
    
    info!("Prometheus metrics endpoint started at http://127.0.0.1:9000/metrics");
    
    let cli = Cli::parse();

    match cli.command {
        Commands::Validate { config } => {
            let contents = std::fs::read_to_string(&config)?;
            let desired: config::AppConfig = serde_yaml::from_str(&contents)?;
            let current = state::fetch_current_state();
            tracing::info!("Current state: {:#?}", current);
            let plan = plan::build_plan(&desired, &current);
            info!("Configuration is valid");
            info!("Loaded desired state:");
            info!("{:#?}", desired);
            info!("Execution plan:");
            for action in &plan.actions {
                info!("  {:?}", action);
            }
        }
        Commands::Apply { config } => {
            let contents = std::fs::read_to_string(&config)?;
            let desired: config::AppConfig = serde_yaml::from_str(&contents)?;
            let current = state::fetch_current_state();
            tracing::info!("Current state: {:#?}", current);
            let plan = plan::build_plan(&desired, &current);
            
            // Metrics instrumentation
            metrics::counter!("reconcile_loops_total", 1);
            let start = Instant::now();
            metrics::counter!("plans_built_total", 1);
            metrics::counter!("plan_actions_total", plan.actions.len() as u64);

            info!("Applying configuration with retry logic...");

            // Semaphore for bounded concurrency
            let semaphore = Arc::new(Semaphore::new(4)); // max 4 concurrent actions
            let mut handles = vec![];
            let mut reconcile_failed = false;
            let mut max_concurrent = 0;
            let mut current_concurrent = 0;

            // Execute actions concurrently with bounded concurrency
            for action in plan.actions {
                let permit = semaphore.clone().acquire_owned().await.unwrap();
                current_concurrent += 1;
                if current_concurrent > max_concurrent {
                    max_concurrent = current_concurrent;
                }
                let handle = tokio::spawn(async move {
                    metrics::gauge!("inflight_actions", 1.0);
                    let _permit = permit; // drops when scope ends
                    let mut attempts = 0;
                    const MAX_ATTEMPTS: u32 = 3;
                    const BASE_BACKOFF_MS: u64 = 1000;

                    loop {
                        attempts += 1;

                        match executor::apply_action(&action).await {
                            Ok(_) => {
                                metrics::counter!("action_success_total", 1);
                                tracing::info!("  ✓ Action succeeded on attempt {}", attempts);
                                metrics::gauge!("inflight_actions", -1.0);
                                return Ok(());
                            }
                            Err(e) if attempts < MAX_ATTEMPTS => {
                                metrics::counter!("action_retry_total", 1);
                                metrics::counter!("rate_limited_total", 1);
                                // Exponential backoff with jitter
                                let backoff_ms = BASE_BACKOFF_MS * (2_u64.pow(attempts - 1));
                                let jitter_ms = rand::thread_rng().gen_range(0..500);
                                let total_delay = Duration::from_millis(backoff_ms + jitter_ms);

                                tracing::warn!(
                                    "Action failed (attempt {}/{}): {}. Retrying in {}ms...",
                                    attempts,
                                    MAX_ATTEMPTS,
                                    e,
                                    total_delay.as_millis()
                                );

                                sleep(total_delay).await;
                            }
                            Err(e) => {
                                // Final attempt failed - this is a real error
                                metrics::counter!("action_failure_total", 1);
                                tracing::error!(
                                    "🚨 Action failed permanently after {} attempts: {}",
                                    attempts,
                                    e
                                );
                                metrics::gauge!("inflight_actions", -1.0);
                                return Err(e);
                            }
                        }
                    }
                });
                handles.push(handle);
            }

            // Wait for all actions to complete
            for handle in handles {
                if let Err(e) = handle.await.unwrap() {
                    reconcile_failed = true;
                }
            }

            // Set max concurrent actions gauge
            metrics::gauge!("concurrent_actions_max", max_concurrent as f64);

            // Record reconciliation outcome
            if reconcile_failed {
                metrics::counter!("reconcile_failure_total", 1);
            } else {
                metrics::counter!("reconcile_success_total", 1);
            }

            // Record reconciliation duration
            metrics::histogram!("reconcile_duration_seconds", start.elapsed().as_secs_f64());

            info!("Apply complete!");
        }
        Commands::Status => {
            info!("Status: OK");
        }
    }

    Ok(())
}
