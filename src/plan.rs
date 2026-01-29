use crate::config::AppConfig;
use crate::state::CurrentState;

#[derive(Debug)]
pub enum Action {
    Scale {
        from: u32,
        to: u32,
    },
    UpdateImage {
        from: String,
        to: String,
    },
    NoOp(String),
}

#[derive(Debug)]
pub struct ExecutionPlan {
    pub actions: Vec<Action>,
}

pub fn build_plan(cfg: &AppConfig, current: &CurrentState) -> ExecutionPlan {
    let mut actions = Vec::new();

    // Replicas diff
    if current.replicas != cfg.compute.replicas {
        actions.push(Action::Scale {
            from: current.replicas,
            to: cfg.compute.replicas,
        });
    } else {
        actions.push(Action::NoOp("Replicas already match desired state".into()));
    }

    // Image diff
    if current.image != cfg.deploy.image {
        actions.push(Action::UpdateImage {
            from: current.image.clone(),
            to: cfg.deploy.image.clone(),
        });
    } else {
        actions.push(Action::NoOp("Image already matches desired state".into()));
    }

    ExecutionPlan { actions }
}
