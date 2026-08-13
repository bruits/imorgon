# Context

Context is a persistent filter that is automatically applied to most imorgon commands. It lets you focus on a subset of your tasks without having to re-type filter arguments every time.

## Setting Context

```sh
imorgon context +work
imorgon context project:website
imorgon context +work -personal project:website
```

After setting a context, commands like `next`, `show-open`, and `show-active` will only show tasks matching that filter.

## Viewing Context

Run `context` with no arguments to see the current context.

```sh
imorgon context
```

## Clearing Context

Use `none` to remove the active context.

```sh
imorgon context none
```

## What Context Accepts

Context supports tags, anti-tags, projects, anti-projects, priorities, and due date filters. It does **not** accept task IDs or free text.

```sh
imorgon context +frontend P1          # valid
imorgon context project:api -legacy   # valid
imorgon context 15                    # invalid -- IDs not allowed
imorgon context server bug            # invalid -- free text not allowed
```

## Bypassing Context

There are three ways to temporarily ignore the active context for a single command:

1. The `--no-context` (or `-n`) global flag:

```sh
imorgon -n next
```

2. Including `--` anywhere in the arguments:

```sh
imorgon next --
```

3. The `IMORGON_CONTEXT` environment variable overrides the on-disk context entirely. When this variable is set, the `context` command cannot modify the stored context.

```sh
IMORGON_CONTEXT="+ops" imorgon next
```

## Context and Task Creation

When you `add` a task, the current context is merged into the new task. For example, if your context is `+work project:website`, any task you add will automatically receive the `work` tag and the `website` project.
