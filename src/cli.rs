use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "todo")]
#[command(about = "A todo list CLI", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    // Add a new task
    Add { description: String },
    // List all tasks
    List,
    // Mark a task as done
    Done { id: String },
    // Remove a task
    Remove { id: String },
}


/*
#[derive(Parser)]: Parse the entire command (e.g., todo add).
#[derive(Subcommand)]: Parse subcommands (e.g., add, list).
Commands enum: Lists all possible actions your app supports.
#[command(subcommand)]: Tells clap to expect subcommands after todo.
*/