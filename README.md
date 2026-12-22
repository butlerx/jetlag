# 🔍 Jet Lag: The Game - Hide + Seek Investigation Book ✈️

**Ready to become the ultimate jetlagger?** ✈️ This **unofficial** investigation
book web app is your secret weapon for tracking clues, theories, and
breakthrough moments while playing the thrilling Jet Lag: The Game Hide and Seek
home edition!

## ✨ Features

- 🚀 **Lightning Fast & Simple** - Built with Yew framework for a smooth game
  experience
- 🔒 **Your Secrets Stay Secret** - All notes stored locally in YOUR browser (no
  sneaky data collection here!)
- 📱 **Works Anywhere** - No internet? No problem! Perfect for those intense
  investigation sessions
- 🎯 **Game-Optimized** - Designed by fans, for fans of the ultimate hide and
  seek challenge
- 💾 **Auto-Save Magic** - Never lose a crucial clue again with automatic local
  storage. If your browser refuses to save (storage full or blocked), a banner
  tells you straight away instead of failing silently
- 🃏 **Standard & Expert Editions** - Switch between the standard and expert
  investigation books. Each edition keeps its own notes
- 📏 **Miles or Kilometres** - Distances and labels follow the unit you pick
- 🗂️ **Multiple Games** - Keep a separate notebook for every game, each with
  its own name and duration, and switch between them from the game bar
- 📤 **Export Your Case File** - Download the open game's notes as a Markdown
  file

## 🎮 Ready to Start Your Investigation?

### 🌟 Quick Start (The Easy Route!)

Jump straight into the action with the hosted version:

**👉 [Start Investigating Now!](https://butlerx.github.io/jetlag/) 👈**

_No downloads, no setup, just pure jetlag fun!_

### 🛠️ Developer Mission Briefing

Want to tinker under the hood or contribute to the investigation? Here's your
mission:

**Step 1: Gear Up** 🎒 Install [mise](https://mise.jdx.dev). It handles Rust,
the WebAssembly target, Trunk and the rest of the toolkit.

**Step 2: Infiltrate the Repository** 🕵️ Clone the secret files:

```bash
git clone https://github.com/butlerx/jetlag.git
cd jetlag
```

**Step 3: Acquire Special Equipment** 🔧 Install the pinned tools:

```bash
mise install
mise run hooks
```

`mise run hooks` installs the [prek](https://prek.j178.dev) git hooks, so
every commit gets the same formatting and lint checks CI runs. Commit messages
follow [Conventional Commits](https://www.conventionalcommits.org).

### 🚁 Launch Your Local Command Center

Fire up your development server and watch the magic happen:

```bash
mise dev
```

🎉 **Boom!** Your investigation headquarters is now running at
`http://localhost:8080/jetlag/`

_Pro tip: The server automatically reloads when you make changes_

### 🏗️ Building Your Secret Weapon

Ready to deploy? Create an optimized version:

```bash
mise build jetlag
```

Your polished investigation tool will be waiting in the `dist` directory! 📦

### 🧪 Field Checks

Run everything CI runs (hooks, clippy, tests, audit, release build) before you
push:

```bash
mise run check
```

`mise run test` runs just the unit tests. They run on your machine, with no
browser needed.

`mise tasks` lists the rest (`format`, `lint`, `lint:fix`, `audit`, ...).

### 📝 Editing the Questions

Every category and field lives in [`game_modes.toml`](game_modes.toml).
`build.rs` turns it into Rust at build time, so adding or rewording a field
needs no code. Each `[[game_modes]]` entry also gets an accessor named after
it, such as `radar_mode()` or `expert_radar_mode()`. The question wording,
cost and time for each page are in `src/pages/`.

```toml
[[game_modes]]
title     = "radar"
expert    = false  # true puts it in the expert book
checklist = false  # true makes every field a done/not-done toggle

[[game_modes.categories]]
title           = "Medium & Large Games"
distance        = "1 Mile"   # optional, shown next to the category title
distance_metric = "2 km"     # optional metric version

[[game_modes.categories.fields]]
id           = "hundred-miles"
label        = "🌐 100 Miles"
label_metric = "🌐 160 km"   # optional metric version
description  = "Shown under the label"  # optional, used by checklist fields
custom_label = false         # true adds an input where players name the field
```

Saved notes are keyed as `notes.<game id>.<title>.<id>`, with `expert.`
before the title for expert modes. Settings live under `settings.` and the
game list under `games.`. Renaming a mode's `title` or a field's `id`
after release orphans what players have already written.

The build fails if two modes would get the same accessor name, or if a
checklist field also sets `custom_label`.

### 🗺️ Finding Your Way Around

| Path | What's there |
| --- | --- |
| `src/app.rs` | Routes, which tabs each edition shows, and app-wide state |
| `src/games.rs` | The saved games, the open game, and moving old notes into "Game 1" |
| `src/pages/` | One small file per question page, each built on `QuestionPage` |
| `src/components/` | Shared pieces: `QuestionPage`, the game bar, the persistent inputs, the error banner, export and clear |
| `src/storage.rs` | The only code that touches `localStorage` |
| `styles/` | SCSS, one file per component |

## 🔬 The Tech Behind the Magic

This isn't your average web app! We've supercharged it with:

- ⚡ **Rust + WebAssembly** - For Jetlag-level performance
- 🧠 **Yew Framework** - Component-based Rust front end, in the style of React
- 🏠 **100% Client-Side** - Your investigation stays on YOUR device
- 📱 **Zero Dependencies** - Works offline like a true investigation notebook

## 🎪 Fun Facts & Important Stuff

🎭 **Fan-Made with Love** - This is an **UNOFFICIAL** tool created by fans, for
fans (not affiliated with the amazing Jet Lag crew!)

🎲 **Perfect Sidekick** - Designed to complement your official Jet Lag: The Game
Hide and Seek experience

🔐 **Fort Knox Security** - Your data never leaves your browser.

## 🛡️ Your Data, Your Rules

**The Bottom Line:** Everything you write stays in YOUR browser's localStorage.
No servers, no syncing, no data harvesting. Just you, your browser, and your
genius!

⚠️ **Warning:** Clear your browser data = lose your notes! Different
browser/device = fresh start! (Just like a real undercover operation!)

## 🤝 Community Tools

Other fan-made tools to level up your home game:

- 📍 **[Near](https://near-hide-and-seek.com)** by James Tumino - A mobile
  companion app with shared rooms, map shading, and radar and thermometer
  questions. Get it for
  [iOS](https://apps.apple.com/us/app/hide-seek-for-jet-lag-near/id6799233085)
  or
  [Android](https://play.google.com/store/apps/details?id=com.jamestumino.near)

## 🏆 Credits & High-Fives

🎬 **Massive Respect** to the Jet Lag: The Game creators for creating the game

🎯 **Built by Jetlaggers, for Jetlaggers** - Created to make your Hide and Seek
experience even more epic

✈️ **All Jet Lag Properties** belong to their awesome creators (we're just huge
fans!)

---

**Ready to crack the case?** 🕵️‍♀️
[Start your investigation now!](https://butlerx.github.io/jetlag/) and show that
mystery who's boss! 🎯
