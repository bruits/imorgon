mod cli;
mod completions;
mod tui;

use cli::Cli;
use imorgon_core::commands::*;
use imorgon_core::config::Config;
use imorgon_core::constants::*;
use imorgon_core::error::ImorgonError;
use imorgon_core::git::{ensure_committer_identity, ensure_repo_exists};
use imorgon_core::local_state::LocalState;
use imorgon_core::lock::RepoLock;
use imorgon_core::output::{OutputFormat, emit_error, note};
use imorgon_core::preferences::DefaultCommand;
use imorgon_core::query::{Query, parse_query};
use imorgon_core::taskset::TaskSet;
use imorgon_core::util::is_interactive;
use std::process;

fn main() {
    let invocation = Cli::parse_invocation();

    let mut conf = Config::new();
    conf.format = invocation.format.unwrap_or_else(OutputFormat::detect);

    if let Err(e) = run(&mut conf, invocation) {
        if e.is_broken_pipe() {
            process::exit(0);
        }
        emit_error(&e, conf.format);
        process::exit(e.exit_code());
    }
}

fn run(conf: &mut Config, invocation: cli::Invocation) -> imorgon_core::Result<()> {
    let mut args = Vec::new();
    if !invocation.cmd.is_empty() {
        args.push(invocation.cmd.clone());
    }
    args.extend(invocation.args.clone());

    let query = if invocation.cmd == CMD_GIT {
        Query {
            cmd: invocation.cmd.clone(),
            ..Query::new()
        }
    } else {
        parse_query(&args)?
    };

    if query.cmd == "_completions" {
        return run_completions(conf, &args);
    }

    let repo_was_created = ensure_repo_exists(&conf.repo)?;

    if should_launch_tui(conf, &invocation) {
        ensure_committer_identity(&conf.repo)?;
        return tui::run_tui(conf.clone()).map_err(|e| ImorgonError::Other(e.to_string()));
    }

    if writes_to_git(&query.cmd) {
        ensure_committer_identity(&conf.repo)?;
    }

    let _lock = if writes_to_git(&query.cmd) && !locks_after_prompting(&query.cmd) {
        Some(RepoLock::acquire(&conf.repo)?)
    } else {
        None
    };

    let mut state = LocalState::load(&conf.state_file);
    let ctx = resolve_context(&state, &query, &args)?;

    dispatch(conf, &mut state, &ctx, &query, &args)?;

    let is_git_remote_command = query.cmd == CMD_GIT && args.len() >= 2 && args[1] == "remote";
    if repo_was_created && !is_git_remote_command {
        note(
            conf.format,
            "\nAdd a remote repository with:\n\n\timorgon git remote add origin <repo>\n",
        );
    }

    Ok(())
}

/// Commands that end in a commit, and so need an identity before they touch the task files.
fn writes_to_git(cmd: &str) -> bool {
    matches!(
        cmd,
        CMD_ADD
            | CMD_RM
            | CMD_REMOVE
            | CMD_TEMPLATE
            | CMD_LOG
            | CMD_START
            | CMD_STOP
            | CMD_CLAIM
            | CMD_RELEASE
            | CMD_DONE
            | CMD_RESOLVE
            | CMD_MODIFY
            | CMD_EDIT
            | CMD_NOTE
            | CMD_NOTES
            | CMD_UNDO
            | CMD_SYNC
    )
}

/// Commands that can wait on the user, and so take the lock themselves once they have an answer.
fn locks_after_prompting(cmd: &str) -> bool {
    matches!(
        cmd,
        CMD_EDIT | CMD_NOTE | CMD_NOTES | CMD_MODIFY | CMD_RM | CMD_REMOVE
    )
}

fn should_launch_tui(conf: &Config, invocation: &cli::Invocation) -> bool {
    invocation.cmd == "tui"
        || (invocation.bare
            && conf.preferences.default_command == DefaultCommand::Tui
            && is_interactive())
}

fn resolve_context(
    state: &LocalState,
    query: &Query,
    args: &[String],
) -> imorgon_core::Result<Query> {
    if query.ignore_context {
        return Ok(Query::new());
    }

    let Some(ctx_from_env) = imorgon_core::config::env_var("CONTEXT") else {
        return Ok(state.context.clone());
    };

    if query.cmd == CMD_CONTEXT && args.len() >= 2 {
        return Err(ImorgonError::Conflict(
            "setting context not allowed while IMORGON_CONTEXT is set".to_string(),
        ));
    }

    let ctx_args: Vec<String> = ctx_from_env
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();

    parse_query(&ctx_args)
}

fn dispatch(
    conf: &Config,
    state: &mut LocalState,
    ctx: &Query,
    query: &Query,
    args: &[String],
) -> imorgon_core::Result<()> {
    match query.cmd.as_str() {
        "" | CMD_NEXT | CMD_SHOW_NEXT => cmd_next(conf, ctx, query),
        CMD_SHOW_OPEN => cmd_show_open(conf, ctx, query),
        CMD_ADD => cmd_add(conf, ctx, query),
        CMD_RM | CMD_REMOVE => cmd_remove(conf, ctx, query),
        CMD_TEMPLATE => cmd_template(conf, ctx, query),
        CMD_LOG => cmd_log(conf, ctx, query),
        CMD_START => cmd_start(conf, ctx, query),
        CMD_STOP => cmd_stop(conf, ctx, query),
        CMD_CLAIM => cmd_claim(conf, ctx, query),
        CMD_RELEASE => cmd_release(conf, ctx, query),
        CMD_DONE | CMD_RESOLVE => cmd_done(conf, ctx, query),
        CMD_CONTEXT => cmd_context(conf, state, ctx, query, args),
        CMD_MODIFY => cmd_modify(conf, ctx, query),
        CMD_EDIT => cmd_edit(conf, ctx, query),
        CMD_NOTE | CMD_NOTES => cmd_note(conf, ctx, query),
        CMD_UNDO => cmd_undo(conf, args),
        CMD_SYNC => {
            let summary = cmd_sync(&conf.repo.to_string_lossy(), conf.is_json())?;
            note(conf.format, &summary);
            Ok(())
        }
        CMD_GIT => run_git_passthrough(conf, args),
        CMD_SHOW_ACTIVE => cmd_show_active(conf, ctx, query),
        CMD_SHOW_PAUSED => cmd_show_paused(conf, ctx, query),
        CMD_OPEN => cmd_open(conf, ctx, query),
        CMD_SHOW => cmd_show(conf, ctx, query),
        CMD_SHOW_PROJECTS => cmd_show_projects(conf, ctx, query),
        CMD_SHOW_TAGS => cmd_show_tags(conf, ctx, query),
        CMD_SHOW_TEMPLATES => cmd_show_templates(conf, ctx, query),
        CMD_SHOW_RESOLVED => cmd_show_resolved(conf, ctx, query),
        CMD_SHOW_UNORGANISED => cmd_show_unorganised(conf, ctx, query),
        other => Err(ImorgonError::Parse(format!("unknown command: {}", other))),
    }
}

fn run_git_passthrough(conf: &Config, args: &[String]) -> imorgon_core::Result<()> {
    if args.len() < 2 {
        return Err(ImorgonError::Parse(
            "git command requires arguments".to_string(),
        ));
    }

    let repo = conf.repo.to_string_lossy().to_string();
    let mut git_args = vec!["-C", repo.as_str()];
    git_args.extend(args[1..].iter().map(|s| s.as_str()));
    imorgon_core::util::run_cmd("git", &git_args)
}

fn run_completions(conf: &Config, args: &[String]) -> imorgon_core::Result<()> {
    if ensure_repo_exists(&conf.repo).is_err() {
        return Ok(());
    }

    let Some(completion_type) = args.get(1) else {
        return Ok(());
    };

    let Ok(ts) = TaskSet::load(&conf.repo, &conf.ids_file, false) else {
        return Ok(());
    };

    match completion_type.as_str() {
        "projects" => {
            for project in ts.get_projects() {
                if !project.name.is_empty() {
                    println!("{}", project.name);
                }
            }
        }
        "tags" => {
            for tag in ts.get_tags() {
                println!("{}", tag);
            }
        }
        "setups" => {
            for setup in conf.preferences.setup_names() {
                println!("{}", setup);
            }
        }
        "ids" => {
            let mut ids: Vec<i32> = ts.tasks().iter().map(|t| t.id).collect();
            ids.sort();
            for id in ids {
                println!("{}", id);
            }
        }
        _ => {}
    }

    Ok(())
}
