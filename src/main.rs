// #![allow(unused)]

mod storage;

use chrono::Local;
use clap::{Parser, Subcommand};
use storage::{Storage, Task};

const DB_PATH: &str = "todos.json";

#[derive(Parser)]
#[command(author, version, about)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Show {
        day: String,
    },
    Add {
        day: String,
        task: String,
    },
    Edit {
        day: String,
        index: usize,
        text: String,
    },
    Remove {
        day: String,
        index: usize,
    },
    Done {
        day: String,
        index: usize,
    },
    Today,
    AddAll {
        task: String,
    },
    Reset,
}
fn main() {
    let cli = Cli::parse();
    let mut storage = Storage::load(DB_PATH);
    let changed = storage.check_weekly_reset();
    if changed {
        storage.save(DB_PATH);
    }

    match cli.command {
        Commands::Show { day } => {
            if let Some(list) = storage.data.get(&day) {
                println!("Tasks for {}", day);
                for (i, task) in list.iter().enumerate() {
                    let status = if task.done { "[x]" } else { "[ ]" };
                    println!("{} - {} {}", i, task.text, status);
                }
            } else {
                println!("Day '{}' not found!", day);
            }
        }
        Commands::Today => {
            let date_now = Local::now();
            let date = date_now.format("%A %d-%m-%Y").to_string();
            let day = date_now.format("%A").to_string().to_lowercase();
            if let Some(list) = storage.data.get(&day) {
                println!("Tasks for Today  '{}'", date);
                for (i, task) in list.iter().enumerate() {
                    let status = if task.done { "[x]" } else { "[ ]" };
                    println!("{} - {} {}", i, task.text, status);
                }
            } else {
                println!("unexpected error");
            }
        }
        Commands::Add { day, task } => {
            storage
                .data
                .entry(day.clone())
                .or_default()
                .push(Task::new(task));
            storage.save(DB_PATH);
            println!("Task added to {}!", day)
        }
        Commands::AddAll { task } => {
            for tasks in storage.data.values_mut() {
                tasks.push(Task::new(task.clone()));
            }
            storage.save(DB_PATH);
            println!("Task added to all days!");
        }
        Commands::Edit { day, index, text } => {
            if let Some(list) = storage.data.get_mut(&day) {
                if index < list.len() {
                    list[index].text = text;
                    storage.save(DB_PATH);
                    println!("Task number {} is edited successfuly!.", index)
                } else {
                    println!("invalid index.")
                }
            } else {
                println!("Day not found.")
            }
        }
        Commands::Done { day, index } => {
            if let Some(list) = storage.data.get_mut(&day) {
                if index < list.len() {
                    list[index].done = true;
                    storage.save(DB_PATH);
                    println!("Marked as done.")
                } else {
                    println!("invalid index.")
                }
            } else {
                println!("Day not found.")
            }
        }
        Commands::Remove { day, index } => {
            if let Some(list) = storage.data.get_mut(&day) {
                if index < list.len() {
                    list.remove(index);
                    storage.save(DB_PATH);
                    println!("Task removed.")
                } else {
                    println!("invalid index.")
                }
            }
        }
        Commands::Reset => {
            storage = Storage::default();
            storage.save(DB_PATH);
            println!("Reset done.")
        }
    }
}
