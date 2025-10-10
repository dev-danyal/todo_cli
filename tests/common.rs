use std::fs;
use std::path::PathBuf;
use tempfile::NamedTempFile;
use todo_cli::TodoApp;
use anyhow::Result;

/// Creates a temporary storage file for testing
pub fn setup_test_env() -> Result<(TodoApp, PathBuf)> {
    // Create a temporary file that will act as our storage
    let temp_file = NamedTempFile::new().expect("Failed to create temp file");
    let file_path = temp_file.path().to_path_buf();

    // Tell the app to use this file for storage (now safely)
    unsafe {
        std::env::set_var("TODO_FILE", &file_path);
    }

    // Initialize the app (this uses the custom env path)
    let app = TodoApp::new()?;

    Ok((app, file_path))
}

/// Reads all tasks directly from the test file
pub fn read_tasks(file_path: &PathBuf) -> Vec<todo_cli::models::Task> {
    if !file_path.exists() {
        return Vec::new();
    }
    let content = fs::read_to_string(file_path).expect("Failed to read file");
    serde_json::from_str(&content).unwrap_or_else(|_| Vec::new())
}
