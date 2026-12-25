# Testing your changes

## The tests

From the `app` folder:

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

There are more than 400 tests, and they run in a few seconds. None of them needs a game, a model or the internet:

- Engines build a small made-up game in a temporary folder, write to it and read it back.
- Model replies are answered by a stand-in that implements `llm::Chat`.

GitHub runs both on every pull request, and a warning from clippy counts as a failure.

A test is named as a sentence saying what should happen, like `a_long_line_said_again_by_the_same_speaker_is_translated_once`. Put new ones next to the code they test, in that module's `mod tests`.

**Only invented text goes in tests.** No lines, names or pictures from a real game go into the repository: not in tests, fixtures, comments, commit messages or issues.

## Trying it on a game

Always use a copy of the game's folder. Once a change is good, the copy is easy to throw away.

The [command line](https://github.com/vVKamiVv/Kidoku/wiki/Command-line) takes each step on its own, which helps when looking for a bug:

```bash
vntl detect "D:\Games\Copy of a game"
vntl write "D:\Games\Copy of a game"
```

- `detect` shows which engine the app sees.
- `write` puts the saved translations into the game without asking the model, so you can test an `install` change in seconds.

Use **Remove translation** in the window to put the game back as it was.

When an install goes wrong, check it in two ways:

- **Parse the output on its own.** Have something other than your new code read the written files. A bug in a reader and the same bug in its writer can agree with each other.
- **Play it.** Many problems only show up on screen: text running off the box, a name plate gone blank, a menu still in Japanese.

## Building

The [README](../README.md#8-for-developers) has the steps for a build that runs from the source folder.

`app\release.bat` makes what a release ships, in `app\target\dist\files`. The two programs carry their own runtime, and paths from the PC that built them are taken out. The installer has to be named exactly `Kidoku-Setup.exe`, because that's the name the app looks for when it updates itself.
