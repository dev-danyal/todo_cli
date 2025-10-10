use assert_cmd::Command;
use predicates::prelude::*;
mod common;
use common::*;

#[test]
fn test_add_task_creates_entry() -> Result<(), Box<dyn std::error::Error>> {
    // Setup isolated environment
    let (_app, file_path) = setup_test_env()?;

    // Run CLI command to add a task
    let mut cmd = Command::cargo_bin("todo_cli")?;
    cmd.args(["add", "Write integration tests"]);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Added task"));

    // Verify the task exists in storage
    let tasks = read_tasks(&file_path);
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].description, "Write integration tests");
    assert!(!tasks[0].completed); // ?

    Ok(())
}
