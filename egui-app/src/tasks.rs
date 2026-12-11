//! The task list behind the home screen. Plain data without egui, so tests need no window.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub text: String,
    pub done: bool,
}

#[derive(Debug, Default)]
pub struct Tasks {
    /// Public so the UI can bind checkboxes straight to `done`.
    pub items: Vec<Task>,
}

impl Tasks {
    /// Adds a task with the trimmed text. Empty text adds nothing and returns false.
    pub fn add(&mut self, text: &str) -> bool {
        let text = text.trim();
        if text.is_empty() {
            return false;
        }
        self.items.push(Task {
            text: text.to_string(),
            done: false,
        });
        true
    }

    pub fn open_count(&self) -> usize {
        self.items.iter().filter(|task| !task.done).count()
    }

    /// Removes every finished task.
    pub fn clear_done(&mut self) {
        self.items.retain(|task| !task.done);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_trims_and_rejects_empty_text() {
        let mut tasks = Tasks::default();
        assert!(tasks.add("  water the plants "));
        assert!(!tasks.add("   "));
        assert_eq!(tasks.items.len(), 1);
        assert_eq!(tasks.items[0].text, "water the plants");
    }

    #[test]
    fn clear_done_keeps_open_tasks() {
        let mut tasks = Tasks::default();
        tasks.add("one");
        tasks.add("two");
        tasks.add("three");
        tasks.items[1].done = true;
        assert_eq!(tasks.open_count(), 2);

        tasks.clear_done();
        let left: Vec<&str> = tasks.items.iter().map(|task| task.text.as_str()).collect();
        assert_eq!(left, ["one", "three"]);
    }
}
