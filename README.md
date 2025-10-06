# 🦀 todo_cli — A Simple Modular To-Do CLI in Rust

todo_cli is a clean, cross-platform command-line to-do list manager built in Rust.  
It focuses on simplicity, safety, and modular design — perfect for learning or demonstrating clean Rust architecture.

---

## ✨ Features
- Add tasks: `todo_cli add "Buy milk"`
- List tasks: `todo_cli list`
- Remove tasks: `todo_cli remove ID`
- Mark tasks as done: `todo_cli done ID`
- Persistent storage in `tasks.json`
- Colorized terminal output (green = added, blue = list, red = removed)
- Works on Windows, macOS, and Linux

**Future Planned Features:**
- To removing all tasks at once
- Unchecking the tasks from DONE Status 
- Add priority tags 
- JSON output for scripting integration
- Avoid Repeating same task marking as DONE again and again or twice



## ⚙️ Installation

```bash
git clone git@github.com:dev-danyal/todo_cli.git
cd todo_cli
cargo build
