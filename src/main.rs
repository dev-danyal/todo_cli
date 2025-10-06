use todo_cli::TodoApp;
use anyhow::Result;

fn main() -> Result<()> {
    let app = TodoApp::new()?;
    //  println!("Tasks are saved at: {:?}", app.storage.file_path);
    app.run()
}   
