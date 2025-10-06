pub mod models;
pub mod storage;
pub mod cli;

use models::Task;
use storage::Storage;
use cli::{Cli, Commands};
use anyhow::Result;
use clap::Parser;
use colored::*;

pub struct TodoApp {
    pub storage: Storage,
}

impl TodoApp {
    pub fn new() -> Result<Self> {
        let storage = Storage::new()?;
        Ok(TodoApp { storage })
    }

    pub fn run(&self) -> Result<()> {
        let cli = Cli::parse();
        match &cli.command {
            Commands::Add { description } => {
                self.add_task(&description)?;
            }
            Commands::List => {
                self.list_tasks()?;
            }
            Commands::Done { id } => {
                self.mark_done(&id)?;
            }
            Commands::Remove { id } => {
                self.remove_task(&id)?;
            }
        }
        Ok(())
    }

    fn add_task(&self, description: &str) -> Result<()> {
        let mut tasks = self.storage.load_tasks()?;
        tasks.push(Task::new(description.to_string()));
        self.storage.save_tasks(&tasks)?;
        println!("Added task: {}", description);
        Ok(())
    }


    // fn list_tasks(&self) -> Result<()> {
    //     let tasks = self.storage.load_tasks()?;
    //     if tasks.is_empty() {
    //         println!("No tasks found.");
    //     } else {
    //         for task in tasks {
    //             let status = if task.completed { "[✓]" } else { "[]" };
    //             println!("{} {} ID: {} Date: {})", status, task.description, task.id, task.created_at.format("%Y-%m-%d %H:%M:%S"));
    //         }
    //     }
    //     Ok(())
    // }

fn list_tasks(&self) -> Result<()> {
    let tasks = self.storage.load_tasks()?;
    if tasks.is_empty() {
        println!("{}", "No tasks found.".yellow());
    } else {
        for task in tasks {
            let status = if task.completed {
                "[✓]".green()
            } else {
                "[ ]".red()
            };
            println!(
                "{} {} (ID: {}) - Created at: {}",
                status,
                task.description,
                task.id,
                task.created_at.format("%Y-%m-%d %H:%M:%S")
            );
        }
    }
    Ok(())
}


        fn mark_done(&self, id: &str) -> Result<()> {
    let mut tasks = self.storage.load_tasks()?;
    if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
        task.completed = true;
    } else {
        println!("Task not found.");
        return Ok(());
    }
    // Save tasks after the mutable borrow ends
    self.storage.save_tasks(&tasks)?;
    if let Some(task) = tasks.iter().find(|t| t.id == id) {
        println!("Marked task as done: {}", task.description);
    }
    Ok(())
}


    fn remove_task(&self, id: &str) -> Result<()> {
        let mut tasks = self.storage.load_tasks()?;
        let initial_len = tasks.len();
        tasks.retain(|t| t.id != id);
        if tasks.len() < initial_len { // poor logic ig!?
            self.storage.save_tasks(&tasks)?;
            println!("Removed task with ID: {}", id);
        } else {
            println!("Task not found.");
        }
        Ok(())
    }
}
