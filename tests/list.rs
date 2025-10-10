use assert_cmd::Command;
use predicates::prelude::*;
mod common;
use common::*;

#[test]
fn test_list_tasks_shows_existing_tasks() -> Result<(), Box<dyn std::error::Error>> {
    let (_app, file_path) = setup_test_env()?;

    // Add first task
    Command::cargo_bin("todo_cli")?
        .args(["add", "Task A"])
        .assert()
        .success();

    // Add second task — using a new Command instance
    Command::cargo_bin("todo_cli")?
        .args(["add", "Task B"])
        .assert()
        .success();

    // Now list them
    Command::cargo_bin("todo_cli")?
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("Task A"))
        .stdout(predicate::str::contains("Task B"));

    Ok(())
}

