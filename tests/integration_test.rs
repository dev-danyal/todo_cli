// use assert_cmd::Command;
// use std::fs;

// #[test]
// fn test_add_and_list_tasks() {
//     // Setup
//     let mut cmd = Command::cargo_bin("todo").unwrap();

//     // Test adding a task
//     cmd.arg("add").arg("Test task");
//     cmd.assert().success();

//     // Test listing tasks
//     let mut cmd = Command::cargo_bin("todo").unwrap();
//     cmd.arg("list");
//     let output = cmd.output().unwrap();
//     assert!(String::from_utf8_lossy(&output.stdout).contains("Test task"));

//     // Cleanup: Remove the config file
//     if let Some(config_dir) = dirs::config_dir() {
//         let todo_dir = config_dir.join("todo_cli");
//         let _ = fs::remove_dir_all(todo_dir);
//     }
// }
