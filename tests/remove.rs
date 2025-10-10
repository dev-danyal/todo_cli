use assert_cmd::Command;
use predicates::prelude::*;
mod common;
use common::*;

#[test]
fn test_remove_task_by_id() -> Result<(), Box<dyn std::error::Error>> {
    let (_app, file_path) = setup_test_env()?;

    // Add task
    let mut cmd = Command::cargo_bin("todo_cli")?; // used to run your compiled binary
    cmd.args(["add", "Task to remove"]).assert().success(); // it's like typing this (todo_cli add "Task to remove") in the terminal

    // Get ID
    let tasks = read_tasks(&file_path);
    let id = &tasks[0].id;

    // Remove
    let mut cmd = Command::cargo_bin("todo_cli")?;
    cmd.args(["remove", id]);
    cmd.assert()
        .success() // this actually checks if there is no error
        .stdout(predicate::str::contains("Removed task")); // checks the CLI output for the words like "Removed task with ID: 123"

    // Verify it's gone
    let tasks = read_tasks(&file_path);
    assert!(tasks.is_empty());

    Ok(())
}


