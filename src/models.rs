use serde::{Serialize, Deserialize};
use chrono::{DateTime, Local};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
    pub id: String,
    pub description: String,
    pub completed: bool,
    pub created_at: DateTime<Local>,
}

impl Task {
    pub fn new(description: String) -> Self {
        Task {
            id: Uuid::new_v4().to_string(),
            description,
            completed: false,
            created_at: Local::now(),
        }
    }
}
