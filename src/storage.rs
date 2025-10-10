use crate::models::Task;
use serde_json;
use std::fs;
use std::path::PathBuf;
use anyhow::{Result, Context};
use dirs::config_dir;

pub struct Storage {
   pub file_path: PathBuf,
}

impl Storage {

    pub fn new() -> Result<Self> {
    // 👇 1. If env var is set, use it (for tests)
    if let Ok(custom_path) = std::env::var("TODO_FILE") {
        return Ok(Storage { file_path: PathBuf::from(custom_path) });
    }

    // 👇 2. Otherwise, default to ~/.config/todo_cli/tasks.json
    let config_path = config_dir().context("Could not find config directory")?;
    let todo_dir = config_path.join("todo_cli");
    fs::create_dir_all(&todo_dir)?;
    let file_path = todo_dir.join("tasks.json");

    Ok(Storage { file_path })
}

    pub fn save_tasks(&self, tasks: &Vec<Task>) -> Result<()> {
        let json = serde_json::to_string_pretty(tasks)?; // converting content into Json format
        fs::write(&self.file_path, json)?; // writing content at the provided path
        Ok(())
    }

    pub fn load_tasks(&self) -> Result<Vec<Task>> {
        if !self.file_path.exists() {
            return Ok(Vec::new());
        }
        let json = fs::read_to_string(&self.file_path)?; // read the data on this path
        let tasks: Vec<Task> = serde_json::from_str(&json)?; // converting from Json String to Rust type
        Ok(tasks)
    }
}