# Instrukt

A terminal-based routine runner that walks you through timed, multi-step routines with alarms and confirmations. Define your routines in a simple JSON file, trigger them by name, and Instrukt guides you through each action — reminding you what should already be done, prompting what to do now, and counting down to what comes next.

---

## How It Works

You define routines in a `routines.json` file. Each routine has a **trigger** (and optional **aliases**) and a list of **actions** with timing:

- **`"now"`** — Do it immediately. Instrukt plays an alarm and waits for you to type `done` or `skip`.
- **`"10 before"`** — A reminder for something you should have done *before* triggering the routine (e.g. "take medication 30 min before workout"). You confirm these first.
- **`"15 after"`** — A delayed action. Instrukt runs a live countdown, then plays an alarm when it's time.

Every action requires your confirmation (`done` / `skip`) before moving on. If you go idle, it re-alarms every 15 seconds so nothing gets forgotten.

## Example `routines.json`

```json
{
  "routines": [
    {
      "trigger": "morning",
      "aliases": ["wake", "am"],
      "actions": [
        { "description": "Drink a glass of water", "timing": "now" },
        { "description": "Stretch for 5 minutes", "timing": "now" },
        { "description": "Check in on focus goals", "timing": "10 after" }
      ]
    },
    {
      "trigger": "workout",
      "aliases": ["gym", "train"],
      "actions": [
        { "description": "Take pre-workout", "timing": "30 before" },
        { "description": "Warm up", "timing": "now" },
        { "description": "Start main session", "timing": "5 after" },
        { "description": "Cool down & stretch", "timing": "45 after" }
      ]
    }
  ]
}
```

## Usage

```
$ instrukt
```

Instrukt looks for `routines.json` next to the binary or in the current directory. On startup you get a prompt:

```
  Instrukt
  What are you doing?
  'list' = triggers | 'q' = quit

  →
```

Type a trigger name (or part of it) to start a routine. Type `list` to see all available triggers. Type `q` to quit.

### During a Routine

```
  ⚡ workout

  ⏪ SHOULD HAVE DONE

     • [30 min before] Take pre-workout

  🔔 Take pre-workout — type done when finished or skip to move on
  ✋ done
  ✓ Take pre-workout — done!

  ▶  DO NOW

  🔔 Warm up — type done when finished or skip to move on
  ✋
```

Actions are sorted and grouped automatically. After timers are queued, you'll see live countdowns in the terminal until each one fires.

### Commands

| Input | Effect |
|---|---|
| `done` / `d` / `ok` / `yes` / `y` | Mark current action as done |
| `skip` / `s` / `next` / `n` | Skip current action |
| `list` / `ls` / `help` | Show all triggers |
| `q` / `quit` / `exit` | Exit Instrukt |

## Trigger Matching

You don't have to type the full trigger name. Instrukt matches flexibly:

1. **Exact match** on trigger or any alias (case-insensitive).
2. **Word match** — typing `workout` matches a trigger called `finish workout`. Multi-word input like `to workout` matches `go to workout`.
3. If multiple routines match, Instrukt lists them and asks you to be more specific.

## Audio

Place a `beep.wav` file next to the binary (or in the working directory). Instrukt plays it as an alarm when an action needs attention, and re-plays it every 15 seconds if you haven't responded.

## Building

Requires Rust (stable). Clone the repo and build:

```
cargo build --release
```

The binary will be at `target/release/instrukt`. Copy it along with your `routines.json` and `beep.wav` wherever you like.

## Project Structure

```
src/
├── main.rs          Entry point and input loop
├── types.rs         Data structures (Routine, Action, TimingKind)
├── routine.rs       Trigger matching and routine execution
├── processing.rs    Task confirmation loop and word matching
├── alarm.rs         Audio playback
├── line_reader.rs   Non-blocking stdin reader
└── utils.rs         Config loading, countdown, helpers
```

## License

MIT