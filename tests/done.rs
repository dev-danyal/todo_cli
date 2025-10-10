use assert_cmd::Command;
use predicates::prelude::*;
mod common;
use common::*;

#[test]
fn test_mark_task_done() -> Result<(), Box<dyn std::error::Error>> {
    let (_app, file_path) = setup_test_env()?;

    // Add a task
    let mut cmd = Command::cargo_bin("todo_cli")?;
    cmd.args(["add", "Task to complete"]).assert().success();

    // Read ID of that task
    let tasks = read_tasks(&file_path);
    let id = &tasks[0].id;

    // Mark it as done
    let mut cmd = Command::cargo_bin("todo_cli")?;
    cmd.args(["done", id]);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Marked task as done"));

    // Verify storage reflects it
    let tasks = read_tasks(&file_path);
    assert!(tasks[0].completed);

    Ok(())
}


