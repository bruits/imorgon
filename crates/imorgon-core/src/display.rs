use crate::Result;
use crate::config::Config;
use crate::constants::*;
use crate::output::{color_enabled, emit_json};
use crate::query::Query;
use crate::table::{RowAccent, RowStyle, Table};
use crate::task::Task;
use crate::taskset::TaskSet;
use crate::util::get_term_size;
use chrono::{Datelike, Utc};

fn dim(text: &str) -> String {
    if color_enabled() {
        format!("\x1b[2m{}\x1b[0m", text)
    } else {
        text.to_string()
    }
}

fn accent(text: &str, ansi256: u8) -> String {
    if color_enabled() {
        format!("\x1b[38;5;{}m{}\x1b[0m", ansi256, text)
    } else {
        text.to_string()
    }
}

impl Task {
    pub fn style(&self) -> RowStyle {
        let now = Utc::now();
        let resolved = self.status == STATUS_RESOLVED;
        let overdue = self.due.is_some_and(|d| d < now) && !resolved;

        let accent = if self.priority == PRIORITY_CRITICAL {
            RowAccent::Critical
        } else if overdue || self.priority == PRIORITY_HIGH {
            RowAccent::High
        } else if self.priority == PRIORITY_LOW {
            RowAccent::Low
        } else {
            RowAccent::Normal
        };

        RowStyle {
            accent,
            active: self.status == STATUS_ACTIVE,
            paused: self.status == STATUS_PAUSED,
        }
    }

    pub fn display(&self) {
        let (w, _) = get_term_size();
        let mut table = Table::new(w, vec!["Field".to_string(), "Value".to_string()]);

        let mut row = |name: &str, value: String| {
            table.add_row(vec![name.to_string(), value], RowStyle::default());
        };

        row("ID", self.id.to_string());
        row("UUID", self.uuid.clone());
        row("Summary", self.summary.clone());
        row("Status", self.status.clone());
        row("Priority", self.priority.clone());
        row("Project", self.project.clone());
        row("Tags", self.tags.join(", "));
        if !self.setup.is_empty() {
            row("Setup", self.setup.clone());
        }
        if !self.delegated_to.is_empty() {
            row("Claimed by", self.delegated_to.clone());
        }
        row("Created", self.created.format("%Y-%m-%d %H:%M").to_string());

        if let Some(resolved) = self.resolved {
            row("Resolved", resolved.format("%Y-%m-%d %H:%M").to_string());
        }

        if let Some(due) = self.due {
            row("Due", due.format("%Y-%m-%d %H:%M").to_string());
        }

        table.render();
    }
}

impl TaskSet {
    /// Displays tasks in "next" view (by priority and creation date)
    pub fn display_by_next(&mut self, conf: &Config, ctx: &Query, truncate: bool) -> Result<()> {
        self.sort_by_created_ascending();
        self.sort_by_priority_ascending();

        if conf.is_json() {
            return self.render_json();
        }

        ctx.print_context_description();
        self.render_table(truncate)?;

        let critical_in_view = self
            .tasks()
            .iter()
            .filter(|t| t.priority == PRIORITY_CRITICAL)
            .count();

        let total_critical = self
            .all_tasks()
            .iter()
            .filter(|t| {
                t.priority == PRIORITY_CRITICAL && !HIDDEN_STATUSES.contains(&t.status.as_str())
            })
            .count();

        if critical_in_view < total_critical {
            println!(
                "{}",
                accent(
                    &format!(
                        "{} critical task(s) outside this context. Use `imorgon -- P0` to see them.",
                        total_critical - critical_in_view
                    ),
                    FG_PRIORITY_CRITICAL
                )
            );
        }

        Ok(())
    }

    pub fn render_json(&self) -> Result<()> {
        let tasks: Vec<_> = self.tasks().iter().map(|t| t.to_json()).collect();
        emit_json(&tasks)
    }

    pub fn render_table(&self, truncate: bool) -> Result<()> {
        let tasks = self.tasks();
        let total = tasks.len();

        if tasks.is_empty() {
            println!("{}", dim("No tasks. Run `imorgon help` for instructions."));
            return Ok(());
        }

        if tasks.len() == 1 {
            let task = tasks[0];
            task.display();

            if !task.notes.is_empty() {
                println!("\nNotes on task {}:", task.id);
                println!("{}", dim(&task.notes));
            }

            return Ok(());
        }

        let (w, h) = get_term_size();
        let max_tasks = (h.saturating_sub(TERMINAL_HEIGHT_MARGIN)).max(MIN_TASKS_SHOWN);

        let display_tasks = if truncate && max_tasks < tasks.len() {
            &tasks[..max_tasks]
        } else {
            &tasks[..]
        };

        let mut table = Table::new(
            w,
            vec![
                "ID".to_string(),
                "P".to_string(),
                "Tags".to_string(),
                "Due".to_string(),
                "Project".to_string(),
                "Summary".to_string(),
            ],
        );

        for task in display_tasks {
            table.add_row(
                vec![
                    task.id.to_string(),
                    task.priority.clone(),
                    task.tags.join(" "),
                    task.parse_due_date_to_str(),
                    task.project.clone(),
                    task.long_summary(),
                ],
                task.style(),
            );
        }

        table.render();

        println!();
        if truncate && max_tasks < total {
            println!("{}", dim(&format!("{}/{} tasks shown.", max_tasks, total)));
        } else {
            println!("{}", dim(&format!("{} tasks.", total)));
        }

        Ok(())
    }

    /// Displays tasks grouped by week (for show-resolved)
    pub fn display_by_week(&mut self, conf: &Config) -> Result<()> {
        self.sort_by_resolved_ascending();

        if conf.is_json() {
            return self.render_json();
        }

        let (w, _) = get_term_size();
        let mut table: Option<Table> = None;
        let mut last_week = 0;

        let tasks = self.tasks();

        for task in &tasks {
            let Some(resolved) = task.resolved else {
                continue;
            };
            let week = resolved.iso_week().week();

            if week != last_week {
                if let Some(t) = table.take()
                    && !t.rows.is_empty()
                {
                    t.render();
                }

                println!(
                    "\n{}\n",
                    dim(&format!(
                        "Week {}, starting {}",
                        week,
                        resolved.format("%a %-d %b %Y")
                    ))
                );

                table = Some(Table::new(
                    w,
                    vec![
                        "Resolved".to_string(),
                        "P".to_string(),
                        "Tags".to_string(),
                        "Due".to_string(),
                        "Project".to_string(),
                        "Summary".to_string(),
                    ],
                ));
            }

            if let Some(ref mut t) = table {
                t.add_row(
                    vec![
                        resolved.format("%a %-d").to_string(),
                        task.priority.clone(),
                        task.tags.join(" "),
                        task.parse_due_date_to_str(),
                        task.project.clone(),
                        task.long_summary(),
                    ],
                    task.style(),
                );
            }

            last_week = week;
        }

        if let Some(t) = table {
            t.render();
        }

        println!();
        println!("{}", dim(&format!("{} tasks.", tasks.len())));
        Ok(())
    }

    pub fn display_projects(&self, conf: &Config) -> Result<()> {
        if conf.is_json() {
            let projects = self.get_projects();
            return emit_json(&projects);
        }

        let projects = self.get_projects();
        let (w, _) = get_term_size();
        let mut table = Table::new(
            w,
            vec![
                "Name".to_string(),
                "Progress".to_string(),
                "Created".to_string(),
            ],
        );

        for project in projects {
            if project.tasks_resolved < project.tasks {
                table.add_row(
                    vec![
                        project.name.clone(),
                        format!("{}/{}", project.tasks_resolved, project.tasks),
                        project.created.format("%a %-d %b %Y").to_string(),
                    ],
                    project.style(),
                );
            }
        }

        table.render();
        Ok(())
    }
}
