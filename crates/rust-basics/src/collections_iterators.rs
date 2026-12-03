//! `Vec<T>`, `HashMap`, and Iterator pipelines.
//!
//! Replaces Laravel's `collect($items)->filter(...)->map(...)` with
//! zero-overhead Rust iterators.

use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq)]
pub struct Task {
    pub title: String,
    pub completed: bool,
    pub priority: u8,
}

/// Filters incomplete tasks and returns their titles sorted by priority (highest first).
pub fn pending_titles_by_priority(tasks: &[Task]) -> Vec<String> {
    let mut pending: Vec<&Task> = tasks.iter().filter(|t| !t.completed).collect();
    pending.sort_by_key(|a| std::cmp::Reverse(a.priority));

    pending.into_iter().map(|t| t.title.clone()).collect()
}

/// Counts tasks grouped by priority level (similar to Laravel's `countBy`).
pub fn count_by_priority(tasks: &[Task]) -> HashMap<u8, usize> {
    let mut counts = HashMap::new();
    for task in tasks {
        *counts.entry(task.priority).or_insert(0) += 1;
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_tasks() -> Vec<Task> {
        vec![
            Task {
                title: String::from("Write docs"),
                completed: true,
                priority: 1,
            },
            Task {
                title: String::from("Setup Docker"),
                completed: false,
                priority: 2,
            },
            Task {
                title: String::from("Scaffold Laravel Rust"),
                completed: false,
                priority: 5,
            },
        ]
    }

    #[test]
    fn filters_and_sorts_pending_tasks() {
        let tasks = sample_tasks();
        assert_eq!(
            pending_titles_by_priority(&tasks),
            vec!["Scaffold Laravel Rust", "Setup Docker"]
        );
    }

    #[test]
    fn groups_and_counts_by_priority() {
        let tasks = sample_tasks();
        let counts = count_by_priority(&tasks);

        assert_eq!(counts.get(&5), Some(&1));
        assert_eq!(counts.get(&2), Some(&1));
        assert_eq!(counts.get(&1), Some(&1));
        assert_eq!(counts.get(&99), None);
    }
}
