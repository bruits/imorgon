use crate::{
    config::Config,
    constants::*,
    error::{ImorgonError, Result},
    git::git_commit,
    local_state::LocalState,
    lock::RepoLock,
    output::{emit_json, note, warn},
    preferences::{BulkCommitStrategy, SyncFrequency},
    query::Query,
    task::Task,
    taskset::TaskSet,
    util::is_interactive,
};
use chrono::Utc;
use serde_json::json;
use termimad::MadSkin;

/// Commits, then treats a failed auto-sync as a warning: the write already landed locally.
fn commit_and_sync(conf: &Config, message: &str) -> Result<()> {
    git_commit(&conf.repo, message)?;

    if conf.preferences.sync_frequency == SyncFrequency::AfterEveryModification
        && let Err(e) = cmd_sync(&conf.repo.to_string_lossy(), true)
    {
        warn(&format!("auto-sync failed: {}", e));
    }

    Ok(())
}

fn emit_tasks(conf: &Config, tasks: &[Task]) -> Result<()> {
    if conf.is_json() {
        let payload: Vec<_> = tasks.iter().map(|t| t.to_json()).collect();
        emit_json(&payload)?;
    }
    Ok(())
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "task" } else { "tasks" }
}

pub fn cmd_add(conf: &Config, ctx: &Query, query: &Query) -> Result<()> {
    if query.text.is_empty() && query.template == 0 {
        return Err(ImorgonError::Parse(
            "task description or template required".to_string(),
        ));
    }

    if !query.date_filter.is_empty() && query.date_filter != "in" && query.date_filter != "on" {
        return Err(ImorgonError::Parse(
            "cannot use date filter with add command".to_string(),
        ));
    }

    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;

    let task = if query.template > 0 {
        let template = ts
            .resolve_ref(&crate::query::TaskRef::Id(query.template))?
            .clone();
        let merged_query = query.merge(ctx)?;

        let task_summary = if !query.text.is_empty() {
            query.text.clone()
        } else {
            template.summary.clone()
        };

        let mut task = Task {
            write_pending: true,
            status: STATUS_PENDING.to_string(),
            summary: task_summary,
            tags: template.tags.clone(),
            project: template.project.clone(),
            priority: template.priority.clone(),
            due: template.due,
            notes: template.notes.clone(),
            setup: template.setup.clone(),
            ..Default::default()
        };

        task.modify(&merged_query);
        let task = ts.load_and_return(task)?;
        ts.save_pending_changes()?;
        commit_and_sync(conf, &format!("Added {}: {}", task.id, task.summary))?;

        if template.status != STATUS_TEMPLATE {
            note(
                conf.format,
                "\nYou've copied an open task!\n\
                To learn more about creating templates enter 'imorgon help template'\n",
            );
        }

        task
    } else {
        if !conf.is_json() {
            ctx.print_context_description();
        }
        let merged_query = query.merge(ctx)?;

        let task = Task {
            write_pending: true,
            status: STATUS_PENDING.to_string(),
            summary: merged_query.text.clone(),
            tags: merged_query.tags.clone(),
            project: merged_query.project.clone(),
            priority: merged_query.priority.clone(),
            due: merged_query.due,
            notes: merged_query.note.clone(),
            setup: merged_query.setup.clone(),
            ..Default::default()
        };

        let task = ts.load_and_return(task)?;
        ts.save_pending_changes()?;
        note(conf.format, &format!("Added {}: {}", task.id, task.summary));
        commit_and_sync(conf, &format!("Added {}: {}", task.id, task.summary))?;

        task
    };

    if conf.is_json() {
        emit_json(&task.to_json())?;
    }

    Ok(())
}

pub fn cmd_context(
    conf: &Config,
    state: &mut LocalState,
    ctx: &Query,
    query: &Query,
    args: &[String],
) -> Result<()> {
    if args.len() < 2 {
        if conf.is_json() {
            emit_json(&json!({ "context": ctx.to_string() }))?;
        } else {
            println!("{}", ctx);
        }
        return Ok(());
    }

    if args[1] == "none" {
        state.set_context(Query::default())?;
    } else {
        state.set_context(query.clone())?;
    }

    state.save()?;

    if conf.is_json() {
        emit_json(&json!({ "context": state.get_context().to_string() }))?;
    }

    Ok(())
}

pub fn cmd_done(conf: &Config, _ctx: &Query, query: &Query) -> Result<()> {
    if query.refs.is_empty() {
        return Err(ImorgonError::Parse(
            "at least one task reference required".to_string(),
        ));
    }

    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;
    let uuids = ts.resolve_all(&query.refs)?;
    let mut resolved = Vec::new();

    for uuid in &uuids {
        let task = ts
            .get_by_uuid(uuid)
            .ok_or_else(|| ImorgonError::TaskNotFound(uuid.clone()))?;

        if task.status == STATUS_RESOLVED {
            return Err(ImorgonError::Conflict(format!(
                "task {} is already resolved",
                task.id
            )));
        }

        let mut task = task.clone();
        task.status = STATUS_RESOLVED.to_string();
        task.resolved = Some(Utc::now());
        task.write_pending = true;

        if !query.note.is_empty() {
            if !task.notes.is_empty() {
                task.notes.push('\n');
            }
            task.notes.push_str(&query.note);
        }

        ts.update_task(task)?;
        resolved.push(uuid.clone());
    }

    ts.save_pending_changes()?;
    commit_and_sync(
        conf,
        &format!("Resolved {} {}", resolved.len(), plural(resolved.len())),
    )?;

    let tasks: Vec<Task> = resolved
        .iter()
        .filter_map(|u| ts.get_by_uuid(u).cloned())
        .collect();

    note(
        conf.format,
        &format!("Resolved {} {}", tasks.len(), plural(tasks.len())),
    );
    emit_tasks(conf, &tasks)
}

/// Edit a task in $EDITOR
pub fn cmd_edit(conf: &Config, _ctx: &Query, query: &Query) -> Result<()> {
    use crate::util::edit_string;

    if query.refs.len() != 1 {
        return Err(ImorgonError::Parse(
            "exactly one task reference required".to_string(),
        ));
    }

    let opened = TaskSet::load(&conf.repo, &conf.ids_file, false)?
        .resolve_ref(&query.refs[0])?
        .clone();

    let markdown_str = crate::frontmatter::task_to_markdown(&opened)?;
    let edited = edit_string(&markdown_str)?;

    let _lock = RepoLock::acquire(&conf.repo)?;
    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, true)?;
    let task = ts
        .get_by_uuid(&opened.uuid)
        .ok_or_else(|| ImorgonError::TaskNotFound(opened.uuid.clone()))?
        .clone();

    let mut edited_task =
        crate::frontmatter::task_from_markdown(&edited, &task.uuid, &task.status, task.id)?;

    if edited_task.uuid != task.uuid {
        return Err(ImorgonError::Parse(
            "task ID must not be edited".to_string(),
        ));
    }

    edited_task.keep_unedited(&opened, &task);
    edited_task.write_pending = true;
    let uuid = edited_task.uuid.clone();
    ts.update_task(edited_task)?;
    ts.save_pending_changes()?;
    commit_and_sync(conf, "Edited task")?;

    if let Some(updated) = ts.get_by_uuid(&uuid).cloned() {
        emit_tasks(conf, &[updated])?;
    }

    Ok(())
}

pub fn cmd_help(args: &[String]) {
    let cmd = if args.len() >= 3 {
        args[2].as_str()
    } else {
        ""
    };

    crate::help::show_help(cmd);
}

/// Log an already-completed task
pub fn cmd_log(conf: &Config, ctx: &Query, query: &Query) -> Result<()> {
    if query.text.is_empty() {
        return Err(ImorgonError::Parse("task description required".to_string()));
    }

    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;

    if !conf.is_json() {
        ctx.print_context_description();
    }
    let merged_query = query.merge(ctx)?;

    let task = Task {
        write_pending: true,
        status: STATUS_RESOLVED.to_string(),
        summary: merged_query.text.clone(),
        tags: merged_query.tags.clone(),
        project: merged_query.project.clone(),
        priority: merged_query.priority.clone(),
        due: merged_query.due,
        resolved: Some(Utc::now()),
        ..Default::default()
    };

    let task = ts.load_and_return(task)?;
    ts.save_pending_changes()?;
    note(conf.format, &format!("Logged: {}", task.summary));
    commit_and_sync(conf, &format!("Logged {}", task.summary))?;

    if conf.is_json() {
        emit_json(&task.to_json())?;
    }

    Ok(())
}

pub fn cmd_modify(conf: &Config, ctx: &Query, query: &Query) -> Result<()> {
    if !query.has_operators() {
        return Err(ImorgonError::Parse("no operations specified".to_string()));
    }

    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;

    let mut uuids = if query.refs.is_empty() {
        ts.filter(ctx);

        if is_interactive() {
            let task_count = ts.tasks().len();
            crate::util::confirm_or_abort(&format!(
                "no task references specified. Apply to all {} tasks in current context?",
                task_count
            ))?;
        }

        ts.tasks().iter().map(|t| t.uuid.clone()).collect()
    } else {
        ts.resolve_all(&query.refs)?
    };

    let _lock = RepoLock::acquire(&conf.repo)?;
    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;
    uuids.retain(|uuid| ts.get_by_uuid(uuid).is_some());

    for uuid in &uuids {
        let mut task = ts
            .get_by_uuid(uuid)
            .ok_or_else(|| ImorgonError::TaskNotFound(uuid.clone()))?
            .clone();
        task.modify(query);
        task.write_pending = true;
        let summary = task.summary.clone();
        ts.update_task(task)?;
        ts.save_pending_changes()?;

        if conf.preferences.bulk_commit_strategy == BulkCommitStrategy::PerTask {
            commit_and_sync(conf, &format!("Modified {}", summary))?;
        }
    }

    if conf.preferences.bulk_commit_strategy == BulkCommitStrategy::Single && !uuids.is_empty() {
        commit_and_sync(
            conf,
            &format!("Modified {} {}", uuids.len(), plural(uuids.len())),
        )?;
    }

    let tasks: Vec<Task> = uuids
        .iter()
        .filter_map(|u| ts.get_by_uuid(u).cloned())
        .collect();

    note(
        conf.format,
        &format!("Modified {} {}", tasks.len(), plural(tasks.len())),
    );
    emit_tasks(conf, &tasks)
}

/// Show next/pending tasks (default view)
pub fn cmd_next(conf: &Config, ctx: &Query, query: &Query) -> Result<()> {
    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;

    let filter_query = if !query.refs.is_empty() {
        if query.has_operators() {
            return Err(ImorgonError::Parse(
                "operators not valid when addressing a task directly".to_string(),
            ));
        }
        query.clone()
    } else {
        query.merge(ctx)?
    };

    ts.filter(&filter_query);
    ts.display_by_next(conf, ctx, true)
}

/// Edit task notes in $EDITOR, or append text when given
pub fn cmd_note(conf: &Config, _ctx: &Query, query: &Query) -> Result<()> {
    use crate::util::edit_string;

    if query.refs.len() != 1 {
        return Err(ImorgonError::Parse(
            "exactly one task reference required".to_string(),
        ));
    }

    let rewritten = if query.text.is_empty() {
        if !is_interactive() {
            return Err(ImorgonError::Parse(
                "note text required when not running interactively".to_string(),
            ));
        }
        let ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;
        Some(edit_string(&ts.resolve_ref(&query.refs[0])?.notes)?)
    } else {
        None
    };

    let _lock = RepoLock::acquire(&conf.repo)?;
    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;
    let mut task = ts.resolve_ref(&query.refs[0])?.clone();

    match rewritten {
        Some(notes) => task.notes = notes,
        None => {
            if !task.notes.is_empty() {
                task.notes.push('\n');
            }
            task.notes.push_str(&query.text);
        }
    }

    task.write_pending = true;
    let uuid = task.uuid.clone();
    ts.update_task(task)?;
    ts.save_pending_changes()?;
    commit_and_sync(conf, "Updated task notes")?;

    if let Some(updated) = ts.get_by_uuid(&uuid).cloned() {
        emit_tasks(conf, &[updated])?;
    }

    Ok(())
}

/// Open URLs found in a task
pub fn cmd_open(conf: &Config, _ctx: &Query, query: &Query) -> Result<()> {
    if query.refs.is_empty() {
        return Err(ImorgonError::Parse(
            "at least one task reference required".to_string(),
        ));
    }

    if query.has_operators() {
        return Err(ImorgonError::Parse(
            "operators not valid in this context".to_string(),
        ));
    }

    let ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;
    let mut opened = Vec::new();

    for task_ref in &query.refs {
        let task = ts.resolve_ref(task_ref)?;

        let text = format!("{} {}", task.summary, task.notes);
        let urls = crate::util::extract_urls(&text);

        if urls.is_empty() {
            return Err(ImorgonError::Conflict(format!(
                "no URLs found in task {}",
                task.id
            )));
        }

        for url in urls {
            crate::util::open_browser(&url)?;
            opened.push(url);
        }
    }

    if conf.is_json() {
        emit_json(&json!({ "opened": opened }))?;
    }

    Ok(())
}

pub fn cmd_remove(conf: &Config, _ctx: &Query, query: &Query) -> Result<()> {
    if query.refs.is_empty() {
        return Err(ImorgonError::Parse(
            "at least one task reference required".to_string(),
        ));
    }

    let ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;
    let uuids = ts.resolve_all(&query.refs)?;

    let removed: Vec<Task> = uuids
        .iter()
        .filter_map(|u| ts.get_by_uuid(u).cloned())
        .collect();

    if is_interactive() {
        for task in &removed {
            println!("{}", task);
        }
        crate::util::confirm_or_abort(&format!(
            "\nThe above {} {} will be deleted without checking subtasks. Continue?",
            removed.len(),
            plural(removed.len())
        ))?;
    }

    let _lock = RepoLock::acquire(&conf.repo)?;
    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;

    for uuid in &uuids {
        ts.delete_task(uuid)?;
    }

    commit_and_sync(
        conf,
        &format!("Removed {} {}", uuids.len(), plural(uuids.len())),
    )?;

    note(
        conf.format,
        &format!("Removed {} {}", removed.len(), plural(removed.len())),
    );
    emit_tasks(conf, &removed)
}

pub fn cmd_show_active(conf: &Config, ctx: &Query, query: &Query) -> Result<()> {
    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, true)?;
    let merged_query = query.merge(ctx)?;

    ts.filter(&merged_query);
    ts.filter_by_status(STATUS_ACTIVE);
    ts.display_by_next(conf, ctx, true)
}

/// List projects with completion status
pub fn cmd_show_projects(conf: &Config, ctx: &Query, query: &Query) -> Result<()> {
    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, true)?;
    let merged_query = query.merge(ctx)?;

    ts.unhide();
    ts.filter(&merged_query);
    ts.display_projects(conf)
}

/// Show all non-resolved tasks
pub fn cmd_show_open(conf: &Config, ctx: &Query, query: &Query) -> Result<()> {
    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;
    let merged_query = query.merge(ctx)?;

    ts.filter(&merged_query);
    ts.display_by_next(conf, ctx, false)
}

/// Show a single task with rendered markdown notes
pub fn cmd_show(conf: &Config, _ctx: &Query, query: &Query) -> Result<()> {
    let ts = TaskSet::load(&conf.repo, &conf.ids_file, true)?;

    if query.refs.is_empty() {
        return Err(ImorgonError::Parse(
            "show requires a task reference".to_string(),
        ));
    }

    let task = ts.resolve_ref(&query.refs[0])?;

    if conf.is_json() {
        return emit_json(&task.to_json());
    }

    task.display();

    if !task.notes.is_empty() {
        println!("\nNotes:");
        println!("{}", "─".repeat(80));
        MadSkin::default().print_text(&task.notes);
        println!("{}", "─".repeat(80));
    }

    Ok(())
}

pub fn cmd_show_paused(conf: &Config, ctx: &Query, query: &Query) -> Result<()> {
    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, true)?;
    let merged_query = query.merge(ctx)?;

    ts.filter(&merged_query);
    ts.filter_by_status(STATUS_PAUSED);
    ts.display_by_next(conf, ctx, true)
}

pub fn cmd_show_resolved(conf: &Config, ctx: &Query, query: &Query) -> Result<()> {
    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, true)?;
    let merged_query = query.merge(ctx)?;

    ts.unhide();
    ts.filter(&merged_query);
    ts.filter_by_status(STATUS_RESOLVED);
    ts.display_by_week(conf)
}

pub fn cmd_show_tags(conf: &Config, ctx: &Query, query: &Query) -> Result<()> {
    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, true)?;
    let merged_query = query.merge(ctx)?;

    ts.filter(&merged_query);

    let tags = ts.get_tags();

    if conf.is_json() {
        emit_json(&tags)?;
    } else {
        for tag in tags {
            println!("{}", tag);
        }
    }

    Ok(())
}

pub fn cmd_show_templates(conf: &Config, ctx: &Query, query: &Query) -> Result<()> {
    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;

    ts.unhide();
    ts.filter_by_status(STATUS_TEMPLATE);

    let merged_query = query.merge(ctx)?;
    ts.filter(&merged_query);
    ts.display_by_next(conf, ctx, true)
}

/// Show unorganised tasks (no project, no tags)
pub fn cmd_show_unorganised(conf: &Config, ctx: &Query, query: &Query) -> Result<()> {
    if !query.refs.is_empty() || query.has_operators() {
        return Err(ImorgonError::Parse(
            "query/context not used for show-unorganised".to_string(),
        ));
    }

    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;

    ts.filter_unorganised();
    ts.display_by_next(conf, ctx, true)
}

pub fn cmd_start(conf: &Config, _ctx: &Query, query: &Query) -> Result<()> {
    let started = transition(
        conf,
        query,
        STATUS_ACTIVE,
        &[STATUS_PENDING, STATUS_PAUSED],
        "Started",
    )?;

    for task in &started {
        if let Err(e) = crate::setup::launch(conf, task) {
            warn(&format!("started, but not set up: {}", e));
        }
    }

    Ok(())
}

pub fn cmd_stop(conf: &Config, _ctx: &Query, query: &Query) -> Result<()> {
    transition(conf, query, STATUS_PAUSED, &[STATUS_ACTIVE], "Stopped")?;
    Ok(())
}

pub fn cmd_claim(conf: &Config, _ctx: &Query, query: &Query) -> Result<()> {
    change_claims(conf, query, "Claimed", |ts, uuid| {
        ts.claim(uuid, &query.text)
    })
}

pub fn cmd_release(conf: &Config, _ctx: &Query, query: &Query) -> Result<()> {
    change_claims(conf, query, "Released", |ts, uuid| {
        ts.release(uuid, &query.text)
    })
}

fn change_claims(
    conf: &Config,
    query: &Query,
    verb: &str,
    change: impl Fn(&mut TaskSet, &str) -> Result<()>,
) -> Result<()> {
    if query.refs.is_empty() {
        return Err(ImorgonError::Parse(
            "at least one task reference required".to_string(),
        ));
    }

    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;
    let uuids = ts.resolve_all(&query.refs)?;

    for uuid in &uuids {
        change(&mut ts, uuid)?;
    }

    ts.save_pending_changes()?;
    let outcome = format!("{} {} {}", verb, uuids.len(), plural(uuids.len()));
    commit_and_sync(conf, &outcome)?;

    let tasks: Vec<Task> = uuids
        .iter()
        .filter_map(|u| ts.get_by_uuid(u).cloned())
        .collect();

    note(conf.format, &outcome);
    emit_tasks(conf, &tasks)
}

fn transition(
    conf: &Config,
    query: &Query,
    to: &str,
    from: &[&str],
    verb: &str,
) -> Result<Vec<Task>> {
    if query.refs.is_empty() {
        return Err(ImorgonError::Parse(
            "at least one task reference required".to_string(),
        ));
    }

    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;
    let uuids = ts.resolve_all(&query.refs)?;

    for uuid in &uuids {
        let task = ts
            .get_by_uuid(uuid)
            .ok_or_else(|| ImorgonError::TaskNotFound(uuid.clone()))?;

        if !from.contains(&task.status.as_str()) {
            return Err(ImorgonError::InvalidStatusTransition(
                task.status.clone(),
                to.to_string(),
            ));
        }

        let mut task = task.clone();
        task.status = to.to_string();
        task.write_pending = true;
        ts.update_task(task)?;
    }

    ts.save_pending_changes()?;
    commit_and_sync(
        conf,
        &format!("{} {} {}", verb, uuids.len(), plural(uuids.len())),
    )?;

    let tasks: Vec<Task> = uuids
        .iter()
        .filter_map(|u| ts.get_by_uuid(u).cloned())
        .collect();

    note(
        conf.format,
        &format!("{} {} {}", verb, tasks.len(), plural(tasks.len())),
    );
    emit_tasks(conf, &tasks)?;
    Ok(tasks)
}

pub fn cmd_sync(repo_path: &str, quiet: bool) -> Result<String> {
    use crate::git::{git_pull, git_push};

    let pull_summary = git_pull(repo_path, quiet)?;
    let push_summary = git_push(repo_path, quiet)?;

    Ok(format!("{}, {}", pull_summary, push_summary))
}

/// Create a template task, or convert existing tasks into templates
pub fn cmd_template(conf: &Config, ctx: &Query, query: &Query) -> Result<()> {
    let mut ts = TaskSet::load(&conf.repo, &conf.ids_file, false)?;

    if !query.refs.is_empty() {
        let uuids = ts.resolve_all(&query.refs)?;

        for uuid in &uuids {
            let mut task = ts
                .get_by_uuid(uuid)
                .ok_or_else(|| ImorgonError::TaskNotFound(uuid.clone()))?
                .clone();
            task.status = STATUS_TEMPLATE.to_string();
            task.write_pending = true;
            let summary = task.summary.clone();
            ts.update_task(task)?;

            if conf.preferences.bulk_commit_strategy == BulkCommitStrategy::PerTask {
                commit_and_sync(conf, &format!("Changed {} to Template", summary))?;
            }
        }
        ts.save_pending_changes()?;

        if conf.preferences.bulk_commit_strategy == BulkCommitStrategy::Single && !uuids.is_empty()
        {
            commit_and_sync(
                conf,
                &format!(
                    "Changed {} {} to Template",
                    uuids.len(),
                    plural(uuids.len())
                ),
            )?;
        }

        let tasks: Vec<Task> = uuids
            .iter()
            .filter_map(|u| ts.get_by_uuid(u).cloned())
            .collect();
        return emit_tasks(conf, &tasks);
    }

    if query.text.is_empty() {
        return Err(ImorgonError::Parse(
            "task reference or description required for template".to_string(),
        ));
    }

    let merged_query = query.merge(ctx)?;

    let task = Task {
        write_pending: true,
        status: STATUS_TEMPLATE.to_string(),
        summary: merged_query.text.clone(),
        tags: merged_query.tags.clone(),
        project: merged_query.project.clone(),
        priority: merged_query.priority.clone(),
        due: merged_query.due,
        notes: merged_query.note.clone(),
        setup: merged_query.setup.clone(),
        ..Default::default()
    };

    let task = ts.load_and_return(task)?;
    ts.save_pending_changes()?;
    note(conf.format, &format!("Created template: {}", task.summary));
    commit_and_sync(conf, &format!("Created template: {}", task.summary))?;

    if conf.is_json() {
        emit_json(&task.to_json())?;
    }

    Ok(())
}

pub fn cmd_undo(conf: &Config, args: &[String]) -> Result<()> {
    use crate::git::git_reset;

    let count = if args.len() > 1 {
        args[1]
            .parse::<usize>()
            .map_err(|_| ImorgonError::Parse(format!("'{}' is not a number of commits", args[1])))?
    } else {
        1
    };

    for _ in 0..count {
        git_reset(&conf.repo)?;
    }

    if conf.preferences.sync_frequency == SyncFrequency::AfterEveryModification
        && let Err(e) = cmd_sync(&conf.repo.to_string_lossy(), true)
    {
        warn(&format!("auto-sync failed: {}", e));
    }

    if conf.is_json() {
        emit_json(&json!({ "undone": count }))?;
    } else {
        println!("Undone {} commit(s)", count);
    }

    Ok(())
}

pub fn cmd_version() {
    println!("imorgon {}", env!("CARGO_PKG_VERSION"));
}
