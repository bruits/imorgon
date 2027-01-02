# Setups

A setup is a list of shell commands that open what you need to work on something. Starting a task runs its setup, from the command line and from the TUI.

Define them in `~/.config/imorgon/config.styx`:

```styx
setups {
  website ("code ~/website" "imorgon open $IMORGON_TASK_UUID")
  writing ("xdg-open https://example.com/drafts")
}
```

A task uses the setup named after its project, so a task in `project:website` needs nothing more. Name another one with `setup:`, or `setup:none` to run nothing:

```sh
imorgon add Write the announcement project:website setup:writing
imorgon modify 15 setup:none
```

Commands run in the background, all at once, with these variables set:

| Variable | Description |
|---|---|
| `IMORGON_TASK_UUID` | The task's UUID, accepted by every command that takes a task |
| `IMORGON_TASK_SUMMARY` | The task's summary |
| `IMORGON_TASK_PROJECT` | The task's project |

Setups run again when you resume a paused task, so prefer commands that reuse a window that is already open.

Tasks only store the name of a setup, never a command. Commands stay in the config of each machine, so a synced task, or one written by an agent, can only ask for something you have set up yourself. An agent starting a task over MCP does not run its setup.
