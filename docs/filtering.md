# Filtering and Queries

Most imorgon commands accept filter arguments that let you narrow down which tasks are displayed or acted upon. Filters can be combined freely in any order.

## Tags

Prefix a word with `+` to filter by tag, or `-` to exclude a tag.

```sh
imorgon next +work
imorgon next +urgent +frontend
imorgon next -blocked
imorgon next +work -personal
```

When used with `add` or `modify`, `+tag` adds the tag and `-tag` removes it.

## Projects

Use `project:name` to filter by project. Prefix with `-` to exclude.

```sh
imorgon next project:website
imorgon next -project:legacy
imorgon add Fix styles project:website
```

`+project:name` is also accepted and behaves identically to `project:name`.

## Priority

Specify a priority level directly.

```sh
imorgon next P0
imorgon next P1
imorgon add Critical outage P0 +ops
```

| Priority | Meaning |
|---|---|
| `P0` | Critical |
| `P1` | High |
| `P2` | Normal (default) |
| `P3` | Low |

## Due Dates

Filter or set due dates with the `due:` prefix. Several operators are available for filtering.

```sh
imorgon next due:today
imorgon next due:overdue
imorgon next due.before:friday
imorgon next due.after:2025-01-01
imorgon next due.on:next-monday
imorgon add Submit report due:2025-12-25
imorgon modify 15 due:tomorrow
```

### Supported Date Formats

| Format | Example |
|---|---|
| `today` | Current date |
| `tomorrow` | Next day |
| `yesterday` | Previous day |
| `monday` - `sunday` | Next occurrence of that weekday |
| `next-monday` - `next-sunday` | Explicitly next week |
| `this-monday` - `this-sunday` | This week (or next if already past) |
| `YYYY-MM-DD` | `2025-12-25` |
| `MM-DD` | `12-25` (current year) |
| `DD` | `25` (current month and year) |

## Task IDs

Numeric arguments are treated as task IDs. Multiple IDs can be specified and must come before other filter tokens.

```sh
imorgon done 15
imorgon done 3 7 12
imorgon show 15
```

## Text Search

Any unrecognized words are treated as a text search, matching against task summaries and notes as substrings.

```sh
imorgon next server error
imorgon next login bug
```

## Notes Separator

When using `add` or `log`, everything after `/` is treated as the task's notes rather than part of the summary.

```sh
imorgon add Buy milk / at the grocery store near the office
```

## Combining Filters

All filter types can be combined in a single command.

```sh
imorgon next +work -blocked project:website P1 due.before:friday
imorgon add Deploy v2.0 +ops P0 project:infra due:next-monday / coordinate with the SRE team
```
