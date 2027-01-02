use crate::constants::*;

pub fn show_help(cmd: &str) {
    let help_text = match cmd {
        CMD_NEXT | CMD_SHOW_NEXT => {
            r#"Usage: imorgon next [filter] [--]
Usage: imorgon [filter] [--]
Example: imorgon +work +bug --

Display list of non-resolved tasks in the current context, most recent last,
optional filter. It is the default command, so "next" is unnecessary.

Bypass the current context with --.

"#
        }

        CMD_ADD => {
            r#"Usage: imorgon add [template:<id>] [task summary] [--]
Example: imorgon add Fix main web page 500 error +bug P1 project:website

Add a task, returning the git commit output which contains the task ID, used
later to reference the task.

Tags, project and priority can be added anywhere within the task summary.

Add -- to ignore the current context. / can be used when adding tasks to note
any words after.

A copy of an existing task can be made by including "template:<id>". See
"imorgon help template" for more information on templates.

"#
        }

        CMD_TEMPLATE => {
            r#"Usage imorgon template <id> [task summary] [--]
Example: imorgon template Fix main web page 500 error +bug P1 project:website
Example: imorgon template 34 project:

If valid task ID is supplied, a copy of the task is created as a template. If
no ID is given, a new task template is created.

Tags, project and priority can be added anywhere within the task summary.

Add -- to ignore the current context. / can be used when adding tasks to note
any words after

Template tasks are not displayed with "show-open" or "show-next" commands.
Their intent is to act as a readily available task template for commonly used
or repeated tasks.

To create a new task from a template use the command:
"imorgon add template:<id> [task summary] [--]"
The template task <id> remains unchanged, but a new task is created as a copy
with any modifications made in the task summary.

Github-style task lists (checklists) are recommended for templates, useful for
performing procedures. Example:

- [ ] buy bananas
- [ ] eat bananas
- [ ] make coffee

"#
        }

        CMD_RM | CMD_REMOVE => {
            r#"Usage: imorgon remove <id...>
Example: imorgon 15 remove

Remove a task.

The task is deleted from the filesystem, and the change is committed.

"#
        }

        CMD_LOG => {
            r#"Usage: imorgon log [task summary] [--]
Example: imorgon log Fix main web page 500 error +bug P1 project:website

Add an immediately resolved task. Syntax identical to add command.

Tags, project and priority can be added anywhere within the task summary.

Add -- to ignore the current context.

"#
        }

        CMD_START => {
            r#"Usage: imorgon <id...> start
Usage: imorgon start [task summary] [--]
Example: imorgon 15 start
Example: imorgon start Fix main web page 500 error +bug P1 project:website

Mark a task as active, meaning you're currently at work on the task.

Alternatively, "start" can add a task and start it immediately with the same
syntax is the "add" command.  Tags, project and priority can be added anywhere
within the task summary.

Add -- to ignore the current context.
"#
        }

        CMD_NOTE | CMD_NOTES => {
            r#"Usage: imorgon note <id>
Usage: imorgon note <id> <text>
Example task 13 note problem is faulty hardware

Edit or append text to the markdown notes attached to a particular task.
"#
        }

        CMD_STOP => {
            r#"Usage: imorgon <id...> stop [text]
Example: imorgon 15 stop
Example: imorgon 15 stop replaced some hardware

Set a task as inactive, meaning you've stopped work on the task. Optional text
may be added, which will be appended to the note.
"#
        }

        CMD_CLAIM => {
            r#"Usage: imorgon claim <id...> <name>
Example: imorgon claim 15 Claude in website

Claim a task under a name, so that others working through the same list leave it
alone. Fails if the task is already claimed. Resolving a task ends its claim.
"#
        }

        CMD_RELEASE => {
            r#"Usage: imorgon release <id...> [text]
Example: imorgon release 15 blocked on the new API

Give up the claim on a task so that someone else can take it. Optional text may
be added, which will be appended to the note.
"#
        }

        CMD_RESOLVE | CMD_DONE => {
            r#"Usage: imorgon <id...> done [closing note]
Example: imorgon 15 done
Example: imorgon 15 done replaced some hardware

Resolve a task. Optional text may be added, which will be appended to the note.
"#
        }

        CMD_CONTEXT => {
            r#"Usage: imorgon context <filter>
Example: imorgon context +work -bug
Example: imorgon context none

Set a global filter consisting of a project, tags or antitags. Subsequent new
tasks and most commands will then have this filter applied automatically.

For example, if you were to run "task add fix the webserver," the given task
would then have the tag "work" applied automatically.

To reset to no context, run: imorgon context none

Context can also be set with the environment variable IMORGON_CONTEXT. If set,
this context string will override the context stored on disk.
"#
        }

        CMD_MODIFY => {
            r#"Usage: imorgon <id...> modify <filter>
Usage: imorgon modify <filter>
Example: imorgon 34 modify -work +home project:workbench -project:website

Modify the attributes of the given tasks, specified by ID. If no ID is given,
the operation will be performed to all tasks in the current context subject to
confirmation.

Modifiable attributes: tags, project and priority.
"#
        }

        CMD_EDIT => {
            r#"Usage: imorgon <id...> edit

Edit a task in your text editor.
"#
        }

        CMD_UNDO => {
            r#"Usage: imorgon undo
Usage: imorgon undo <n>

Undo the last <n> commits on the repository. Default is 1. Use

	imorgon git log

To see commit history. For more complicated history manipulation it may be best
to revert/rebase/merge on the imorgon repository itself. The imorgon repository
is at ~/.imorgon by default.
"#
        }

        CMD_SYNC => {
            r#"Usage: imorgon sync

Synchronise with the remote git server. Runs git pull then git push. If there
are conflicts that cannot be automatically resolved, it is necessary to
manually resolve them in  ~/.imorgon or with the "task git" command.
"#
        }

        CMD_GIT => {
            r#"Usage: imorgon git <args...>
Example: imorgon git status

Run the given git command inside ~/.imorgon
"#
        }

        CMD_SHOW_RESOLVED => {
            r#"Usage: imorgon resolved

Show a report of last 1000 resolved tasks.
"#
        }

        CMD_SHOW_TEMPLATES => {
            r#"Usage: dtask show-templates [filter] [--]

Show a report of stored template tasks with an optional filter.

Bypass the current context with --"#
        }

        CMD_OPEN => {
            r#"Usage: imorgon <id...> open

Open all URLs found within the task summary and notes. If you commonly have
dozens of tabs open to later action, convert them into tasks to open later with
this command.
"#
        }

        CMD_SHOW => {
            r#"Usage: imorgon show <id>
Example: imorgon show 15

Display a single task with full details. If the task has notes (markdown content),
they will be rendered with formatting to the terminal.
"#
        }

        CMD_SHOW_PROJECTS => {
            r#"Usage: imorgon show-projects

Show a breakdown of projects with progress information
"#
        }

        _ => {
            r#"Usage: imorgon [id...] <cmd> [task summary/filter]

Where [task summary] is text with tags/project/priority specified. Tags are
specified with + (or - for filtering) eg: +work. The project is specified with
a project:g prefix eg: project:imorgon -- no quotes. Priorities run from P3
(low), P2 (default) to P1 (high) and P0 (critical). Text can also be specified
for a substring search of description and notes.

Cmd and IDs can be swapped, multiple IDs can be specified for batch
operations.

run "imorgon help <cmd>" for command specific help.

Add -- to ignore the current context. / can be used when adding tasks to note
any words after.

Available commands:

next              : Show most important tasks (priority, creation date -- truncated and default)
add               : Add a task
template          : Add a task template
log               : Log a task (already resolved)
start             : Change task status to active
note              : Append to or edit note for a task
stop              : Change task status to pending
done              : Resolve a task
context           : Set global context for task list and new tasks (use "none" to set no context)
modify            : Change task attributes specified on command line
edit              : Edit task with text editor
undo              : Undo last n commits
sync              : Pull then push to git repository, automatic merge commit.
open              : Open all URLs found in summary/annotations
show              : Display a single task with rendered markdown notes
git               : Pass a command to git in the repository. Used for push/pull.
remove            : Remove a task (use to remove tasks added by mistake)
show-projects     : List projects with completion status
show-tags         : List tags in use
show-active       : Show tasks that have been started
show-paused       : Show tasks that have been started then stopped
show-open         : Show all non-resolved tasks (without truncation)
show-resolved     : Show resolved tasks
show-templates    : Show task templates
show-unorganised  : Show untagged tasks with no projects (global context)
help              : Get help on any command or show this message
version           : Show imorgon version information

"#
        }
    };

    eprintln!("{}", help_text);
}
