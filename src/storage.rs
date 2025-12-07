use chrono::{Datelike, Local};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::Path};

pub type TodoList = HashMap<String, Vec<Task>>;

fn current_week_number() -> u32 {
    Local::now().iso_week().week()
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Task {
    pub text: String,
    pub done: bool,
}

impl Task {
    pub fn new(text: String) -> Self {
        Self { text, done: false }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Storage {
    pub data: TodoList,
    pub last_reset_week: u32,
}

impl Storage {
    pub fn load(path: &str) -> Self {
        if Path::new(path).exists() {
            let content = fs::read_to_string(path).expect("Failed to read file");
            serde_json::from_str(&content).unwrap_or_else(|_| Self::default())
        } else {
            Self::default()
        }
    }

    pub fn save(&self, path: &str) {
        let content = serde_json::to_string_pretty(&self).unwrap();
        fs::write(path, content).expect("Failed to save file");
    }

    pub fn check_weekly_reset(&mut self) -> bool {
        let current_week = current_week_number();
        if self.last_reset_week != current_week {
            for tasks in self.data.values_mut() {
                for task in tasks {
                    task.done = false;
                }
            }
            self.last_reset_week = current_week;
            true
        } else {
            false
        }
    }
}

impl Default for Storage {
    fn default() -> Self {
        let mut data = TodoList::new();
        let days = [
            "monday",
            "tuesday",
            "wednesday",
            "thursday",
            "friday",
            "saturday",
            "sunday",
        ];

        for day in days {
            data.insert(day.to_string(), vec![]);
        }

        Storage {
            data,
            last_reset_week: current_week_number(),
        }
    }
}
