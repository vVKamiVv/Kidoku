# How the code works

How Kidoku's code fits together, for anyone changing it. [Adding an engine](adding-an-engine.md) and [Testing your changes](testing-your-changes.md) follow on. What users need is in the
[guidebook](https://github.com/vVKamiVv/Kidoku/wiki).

## One library, two programs

Kidoku is written in Rust. Almost all of it is one library in [`app/src`](../app/src), and two small programs sit on top of it:

| Program | Source | What it is |
|---|---|---|
| `vntl.exe` | [`main.rs`](../app/src/main.rs) | The [command line](https://github.com/vVKamiVv/Kidoku/wiki/Command-line) tool |
| `Kidoku.exe` | [`bin/vntl-gui.rs`](../app/src/bin/vntl-gui.rs) and [`ui/app.slint`](../app/ui/app.slint) | The window. Renamed `Kidoku-Setup.exe`, the same program installs itself |

The window's layout is in Slint's own language, and [`app/renpy/zz_vntl_dump.rpy`](../app/renpy/zz_vntl_dump.rpy) is a small Python hook that runs inside a Ren'Py game's own engine to list its lines, so nothing has to be decompiled.

Errors are plain sentences: every function that can fail returns `R<T>`, which is `Result<T, String>`, and the string is what the user reads in the log.

## What happens when you press Translate

1. **The engine is named.** `renpy::detect` looks at the files in the folder and returns an id like `kirikiri` or `unity`. All engines are detected there, despite the module's name.
2. **The run goes to that engine.** `pipeline::translate` sends Ren'Py, Unity, Liar-soft and RPG Maker to paths of their own in [`pipeline.rs`](../app/src/pipeline.rs). Every other engine is a row in `SCRIPT_ENGINES`, and they all go through `translate_script`.
3. **The game is read.** The engine's module opens the game with `Game::open`, always reading the game's own files. Its `lines()` returns every line as a `Line`: `(key, speaker, Japanese)`. The key names the line's place in the game, and it has to stay the same from one run to the next, because the saved translations go by it.
4. **Names come first.** Speakers are translated before the story, and checked against the Characters list. They go into notes for the model, together with the synopsis and each character's gender, which the image model works out from the lines if nobody set it. Without an image model, it stays blank.
5. **The model translates what's left.** `still_to_ask` leaves out the lines that have a saved translation, and `translate_lines` asks for the rest. VNTL models get one line at a time, with the lines before it as examples (`llm::translate_vntl`). Other models get a numbered batch (`llm::translate_batch`).
6. **Every reply is checked.** `text::same_markup` turns a reply away if it's empty, if it's the Japanese handed back, if it's the model talking about the task, or if the tags don't match the original's in the same order. `llm::runaway` catches a reply that keeps repeating itself. A line that fails stays Japanese, and the next run asks again.
7. **Progress is saved.** After each batch, the translations go to `vntl_work/cache_english.json`, keyed by the line's key. That's what lets a run stop and carry on later.
8. **The translation goes into the game.** The engine's `install` builds new files from the game's originals, puts them in the game, and reads the result back to check it. Most engines that hold a whole file in memory check it before they write.
9. **Pictures, if asked for.** Menu images and text over artwork come last, in [`menus.rs`](../app/src/menus.rs).

## Where things are

**The core**

| File | What it does |
|---|---|
| `lib.rs` | Safe writing to game files, backups, Remove translation, downloads |
| `pipeline.rs` | The whole run: names, notes, genders, the model, the cache, and `SCRIPT_ENGINES` |
| `llm.rs` | Talking to the model server, the prompts, and the models on Model Download |
| `text.rs` | Telling Japanese apart, the reply checks, markup, punctuation for old engines |
| `code.rs` | Finding text that a game's own program code shows, and leaving what it compares alone |
| `renpy.rs` | Ren'Py, plus `detect` for every engine and the `Cache` the translations are saved in |
| `reference.rs` | Taking lines from an official translation of a Ren'Py game |
| `share.rs` | Packs a game's translation into a `.kidoku` file, and checks one from another PC before installing it |

**Engines.** One module each, named after the engine: `advhd`, `artemis`, `bgi`, `catsystem`, `fvp`, `kirikiri`, `liar`, `majiro`, `malie`, `nscripter`, `qlie`, `reallive`, `rpgmaker`, `siglus`, `softpal`, `tyrano`, `unity`, `wolf`, `yarn` and `yuris`. Each starts with a comment on the format it reads and on how new text fits into it. Some share parts:

- `artemis` and `tyrano` use the KAG parser in `kirikiri`
- the older RPG Makers read their files through `rgss` (Ruby's format) and `lcf`, and then share `rpgmaker`
- `yarn` reads Unity files through `unity`
- `catsystem` uses the cipher in `blowfish`
- `kirikiri` uses `xp3` to undo the encryption on its archives, and to put it back on what's written

**Pictures**

| File | What it does |
|---|---|
| `menus.rs` | Finds text in images, gets it read and translated, checks the English against the story model, and paints English over it |
| `ocr.rs` | The text reader: two small models that run on the CPU |
| `inpaint.rs` | Fills in where text sat over artwork, with LaMa on the CPU |
| `avif.rs` | Decodes AVIF pictures, with rav1d |
| `g00.rs` | Reads and writes SiglusEngine and RealLive pictures, each cut (a button's states) a picture of its own |
| `cbg.rs` | Reads and writes BGI's CBG pictures |
| `fonts.rs` | Picks the font on the PC closest to a game's own lettering |
| `fit.rs` | Measures a game's message box from a screenshot |

**The app**

| File | What it does |
|---|---|
| `bin/vntl-gui.rs` | Everything the window does |
| `ui/app.slint` | How the window looks. `build.rs` compiles it |
| `setup.rs` | Installing and removing the app |
| `update.rs` | Checking for and installing a new version |
| `usage.rs` | What the Model tab shows about memory and the GPU |
| `vndb.rs` | The Game Data tab's import from VNDB |

## Writing to a game

A mistake here can ruin someone's game, so every engine writes through the same few helpers in [`lib.rs`](../app/src/lib.rs):

- **`original(path)`** gives the game's own bytes, even after Kidoku has replaced the file. Engines that read a file whole go through it, so a second run starts from the original, not from the first run's output. It refuses if a game update changed the file after Kidoku wrote it. Engines with archives too big for that open `backup(path)` themselves when it exists, then call `refuse_replaced`, a quick check for an update. `extend_file` compares the bytes before it writes.
- **`replace_file(path, bytes)`** keeps the game's copy as `*.vntl-orig` the first time, writes the new file under a temporary name, and only then renames it into place. If it's cut short, the game is left whole.
- **`extend_file`** is for archives too big to rewrite. New data goes on the end, and the new header goes over the start last, so a run cut short still leaves a game that plays.
- **`add_with`** writes a file the game never had and marks it, so that **Remove translation** (`restore`) deletes it.
- **`updated(path)`** says whether a game update replaced a file since. Every one of these leaves a `*.vntl-sum` stamp of what it wrote, and nothing writes over, shares or removes a file that no longer matches it.
- **`read_part`** reads a piece of an archive, and refuses one that runs past the archive's end.

A few rules hold everywhere:

- **Read the result back.** Parse what `install` built and compare it with what it meant to write: before writing if the file fits in memory, or right after if it's an archive that was extended.
- **Never add or remove script commands.** A save made in the middle of a scene points at a command by its number.
- **Text the program compares stays equal.** Some strings are also keys, file names or values the game checks. Either they keep their Japanese everywhere, or they change in every place at once to the same English. `code.rs` and `yarn.rs` show both ways.
- **Character names can be tags.** Before translating a tag's value, read every use of that tag. A name that a macro also compares can blank out name plates.

## The window

The window is made with [Slint](https://slint.dev). `ui/app.slint` holds the layout, and `vntl-gui.rs` connects its callbacks. Long work, like a translation or a download, runs on a thread of its own and reaches the window through `upgrade_in_event_loop`. A translation reports with `Event::Log`, `Event::Progress` and `Event::Line`, and a download with `progress_bar`.

To keep the look, take colours from the `Theme` tokens at the top of `app.slint`. Corners stay square, and there are no gradients or eased animations.

## Where things are kept

Each game's translations, notes and settings are in `vntl_work/` inside the game's folder: see [Your files](https://github.com/vVKamiVv/Kidoku/wiki/Your-files). What the app downloads for itself, like the text reader and the font pack, goes in `%APPDATA%\VN Translator`.
