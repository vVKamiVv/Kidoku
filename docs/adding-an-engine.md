# Adding an engine

Most engines need one new module and a row in a table. Read [How the code works](how-the-code-works.md) first.

## 1. Find where the text is

Use a game you own, and work on a copy of its folder. Work out:

- which files hold the text, and whether they're packed, compressed or encrypted
- how the engine tells a line of text from a command
- what happens to everything after a line when that line gets longer: offsets, jumps and indexes may all need to move
- where a speaker's name sits, if the script keeps one apart from the line
- whether the engine breaks lines by itself, or the script breaks them by hand

The comment at the top of each engine module answers these for its engine. [`nscripter.rs`](../app/src/nscripter.rs) is the shortest one to learn from.

## 2. Write the module

Make `app/src/<engine>.rs`. Start it with a `//!` comment saying what the format is and how new text fits into it, then add `pub mod <engine>;` to `lib.rs`. A module has three parts:

```rust
use crate::pipeline::Line;
use crate::{original, replace_file, R};
use std::path::Path;

pub struct Game { /* what open() found */ }

impl Game {
    /// Reads the game's own files, through `original`, never what an earlier run wrote.
    pub fn open(game: &Path) -> R<Game> { /* ... */ }

    /// Every line to translate, in story order, as (key, speaker, Japanese).
    pub fn lines(&self) -> Vec<Line> { /* ... */ }
}

/// Writes the translations in, reads the result back, and returns how many were written.
/// `line` gives a line's English by its key, and `name` gives a speaker's English.
pub fn install(game: &Path, line: &dyn Fn(&str) -> Option<String>, name: &dyn Fn(&str) -> Option<String>) -> R<usize> {
    let g = Game::open(game)?;
    // build the new bytes from the originals, read them back, then replace_file(...)
}
```

Some rules for each part:

- **Keys.** They must come out the same on every run, or saved translations get lost. Take them from something stable, like a line number or a string's index. Never use a count of how many lines have been translated so far.
- **Speakers.** Give a line its speaker whenever the script names one. The model translates much better knowing who's talking, and it works out genders from it. Once it's done, count how many lines got a speaker. On some engines, a first version found none at all.
- **No speaker field.** If a line has no speaker, `install` may leave out the `name` argument. The row in step 4 then has no `named`.
- **Lines missing a translation.** A line with no translation keeps its Japanese. `install` mustn't fail because of one.
- **Characters the engine can't take.** Old engines read Shift-JIS, and their fonts draw curly quotes full width. `text::ascii_punctuation` and `text::sjis` help with both.
- **Damaged files.** Check every count, size and offset from the file before using it, and return an error if it can't be right. Don't reserve memory by one (`Vec::with_capacity(count)`): too large a request closes the app, and nothing can catch that.

## 3. Let the app find it

In [`renpy.rs`](../app/src/renpy.rs):

- Add a branch to `detect` that names the engine by a file only it has. The branches run in order, so put yours after any engine that could have the same files.
- Add the id to `SUPPORTED`.
- Add a line to the test `engines_are_told_by_their_files`.

## 4. Add a row to the table

In [`pipeline.rs`](../app/src/pipeline.rs), add your module to the `use crate::{liar, nscripter, …};` line near the top. Then add a row to `SCRIPT_ENGINES`, and raise the count in its type by one:

```rust
engine_row!("myengine", myengine, "My Engine", &NO_MARKUP, "strings into script.dat (read back OK; the original is kept as script.dat.vntl-orig).", named),
```

The fourth argument says which codes inside a line the model must keep as they are, like `{w}` or `[r]`:

- If lines carry codes, put a `pub static MARKUP: LazyLock<Regex>` in your module and pass `&myengine::MARKUP`. A reply that loses or reorders a code is turned away.
- If the codes are taken out before the model sees the line, pass `&NO_MARKUP`.

`named` means your `install` takes speakers' names. Leave it off if it doesn't. The text after the markup finishes the sentence the log shows once the game is written.

## 5. Line width, if the engine needs it

If the script breaks lines by hand, English has to be broken to the box's width too:

- Add the id to `fit::MEASURED`, so the **Fit text to the box** button appears.
- Take the width from `crate::fit::letters` and `crate::fit::rows`, the way `nscripter.rs` does.
- When the script doesn't say how big the box is, use a guess, mark it as a guess in a comment, and expect players to correct it.

## 6. Test it

Write the tests in your module (see [Testing your changes](testing-your-changes.md)). At least, build a small game in a temporary folder and:

1. open it and check `lines()`: the right text, speakers and keys
2. `install` some translations and read the files back
3. run `install` a second time and get the same bytes, since it starts from the originals
4. `crate::restore` the folder and get the game's bytes back exactly

Use invented text in tests, never text from a real game.

## 7. Tell people

Add the engine to the table in [What each engine can do](https://github.com/vVKamiVv/Kidoku/wiki/What-each-engine-can-do), and to the engine table in the [README](../README.md).
