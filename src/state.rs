#[derive(Debug, Clone)]
pub struct CurrentState {
    pub replicas: u32,
    pub image: String,
}

pub fn fetch_current_state() -> CurrentState {
    // Fake cloud response — this simulates drift
    CurrentState {
        replicas: 1,
        image: "nginx:1.25".to_string(),
    }
}