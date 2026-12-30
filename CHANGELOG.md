# Changelog

What changed in each release, grouped by type as in [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Version
numbers don't follow [Semantic Versioning](https://semver.org): a small update can add features too.

## Unreleased

### Changed

- **Command line:** `vntl translate` uses VNTL Llama 8B unless you name another model. It used to use Gemma 3 12B: add
  `--model gemma3:12b` to keep that one.
- **Model tab:** with nothing chosen yet, Kidoku picks VNTL Llama 8B and Gemma 3 12B if you have them. It used to pick
  the first model in the list.
- **One job at a time:** you can't start another while one runs, the VNDB import included. **Stop** only lights up for
  a translation.
- **Menu images** are repainted faster on big pictures.
- **Yarn Spinner:** the text in a game's code is searched much faster.
- **Log:** when Ollama isn't running, the label above the log says CHECK. It used to say ERROR, as if something had
  failed.

### Fixed

- **Game updates:** on Artemis, BGI, KiriKiri, Malie and YU-RIS, translating again after a game update could write old
  data over the new version. Kidoku now stops as the run starts and tells you, as it does for other engines.
- **Game updates:** if you translated while the game was running and it updated later, **Remove translation** could put
  the old version back over the new one.
- **Remove translation** no longer freezes the window on a big game.
- **Remove translation:** a file the running game held open was forgotten and stayed behind. Kidoku now says so, and
  the next try removes it.
- **Artemis:** an archive that a game update added under the name Kidoku uses was taken for Kidoku's own.
- **Ren'Py:** a single `[` or `{` the model added stopped the game with an error. If writing fails halfway, the
  translation is taken out again.
- **KiriKiri:** scripts Kidoku can't decrypt are skipped, and the log says so. Some were translated as garbage.
- **KiriKiri:** on games with one kind of encryption, about 1 script in 256 couldn't be written back.
- **Softpal:** games that keep their text unencrypted got it back encrypted, and couldn't read it.
- **Liar-soft:** Japanese file names inside an archive were damaged when it was written back. The next run reads the
  menu images in those archives again.
- **Yarn Spinner:** games with a great many lines in their code no longer fail.
- **Damaged game files** now give a clear message. Some made Kidoku stop with an error, run without end, or close
  because it asked for too much memory.
- **Sharing:** if saving over an earlier `.kidoku` file fails, the earlier one stays.
- **Sharing:** on Ren'Py, installing over another translation could show lines twice, and an install that was cut short
  couldn't be repeated or removed.
- **Game Data tab:** changes go to the game on screen, even while you type another folder. Characters you remove or
  rename during a run no longer come back.
- **Removing Kidoku:** the question about deleting its files left out that your settings and the menu corrections it
  remembers go too. It now says so.
- **Fit text to the box:** the text reader's message asked for a PNG, though it takes JPEG as well.
- **Accented letters**, as in Noël, came out as `?` on engines whose text format (Shift-JIS) lacks them. They now lose
  the accent.
- **Names:** square brackets the VN model puts around a name no longer reach RPG Maker and Unity games.
- **Menu images:** a run stopped halfway left some labels unchecked or too long for good. The next run now finishes
  them.
- **Menu images:** repainted labels come out the same on every run. Some colours were picked at random.
- **Text over artwork:** a second run painted over its own pictures. It now starts from the game's own, and **Stop**
  works between pictures. If you translated a Ren'Py game before, keep **Translate menu images** on for the next run.
- **Saved log:** some spellings of a path still showed your user folder. It's now hidden in all of them.

### Security

- **Sharing:** a shared file can no longer make Kidoku write or delete anything outside its own translation.

## v0.2.2 — 2026-12-25

### Added

- **Website:** [vvkamivv.github.io/Kidoku](https://vvkamivv.github.io/Kidoku/) shows what Kidoku does. It opens in
  Japanese, and its Translate button turns it into English.

### Fixed

- **Setup:** installing failed when the folder or your Windows user name had a curly apostrophe, or letters from outside
  your PC's language, such as Japanese on an English PC.
- **Game tab:** when Ollama isn't running or has no model yet, Kidoku says what to do next. It used to say "Ready to
  translate."

## v0.2.1 — 2026-12-01

### Added

- **Share translation…** on the Game tab puts a game's translation in one small `.kidoku` file: its text, menus and
  repainted pictures.
- **Install shared…** puts that file into the same game on another PC, with no model needed. Every file is checked
  before anything is written, and **Remove translation** takes it out again.
- **Command line:** `vntl share <game> <file>` and `vntl install <game> <file>`.

## v0.2.0 — 2026-11-07

### Added

- **Encrypted archives:** games packed with a known encryption open now, and the English goes back under the same one.
  The [guidebook](https://github.com/vVKamiVv/Kidoku/wiki/What-each-engine-can-do) lists them.
- **Older formats:** older archive layouts, encrypted script files and compressed menu pictures are read and written.
- **Newer scripts:** when they carry a second key, Kidoku works it out by itself.

### Fixed

- **Missed text:** scripts without a header, choices, script files beside the main archive, and scrambled text files are
  read now.

## v0.1.9.2 — 2026-11-05

### Fixed

- **Menu images:** better English for some labels. **Read menus again…**, then **Translate**, redoes a game's menus.

## v0.1.9.1 — 2026-11-05

### Added

- **SiglusEngine:** the pictures of its menus are repainted in English, each state of a button on its own.
- **RealLive:** the right-click menu and the save, load and quit dialogs are translated too.
- **Save log…** on the About page writes the log to a file for a bug report, with your version, PC and models on top.

### Fixed

- **Menu images:** labels with a slash of their own keep both sides in English.

## v0.1.9 — 2026-11-05

### Added

- **Read menus again…** on the Game tab forgets what was read in a game's menu images, so the next **Translate** reads
  them from scratch.

## v0.1.8 — 2026-11-05

### Added

- **Menu English checked by three models:** with a menu reading model picked, the story model reads each label too, and
  the reading model judges between them. Corrections are kept for every game.
- **Ren'Py:** AVIF pictures are read.

### Changed

- **Text over artwork:** a LaMa trained on anime fills in closer to the picture. Press **Get** on **Inpainting** for it.
- **Menu images:** a game's labels get the same English on every run. Long ones are translated whole.

### Fixed

- **Menu images:** labels that already show English stay as drawn. Letters that look alike go by which makes real
  Japanese. Striped buttons are read, and keep their stripes.

## v0.1.7 — 2026-11-04

### Fixed

- **Menu images:** rows of tabs, buttons and checkboxes are read one piece at a time. Faint and tiny labels are read,
  outlined letters keep their colours, and two buttons on one screen no longer get the same English.

## v0.1.6 — 2026-11-04

### Added

- **BGI/Ethornell:** menus and dialogs, and the labels on menu screens.
- **Menu reading model:** one model can read menu pictures while the image model writes their English.
- **All in one:** one **Get** on Model Download fetches the set tested together.
- **Inpainting:** LaMa fills in behind text over artwork.

### Fixed

- **Menu images:** fewer misread labels, and labels too wide for their place are shortened.
- **Artemis:** a choice too wide for its row no longer pushes the others out of their boxes.

## v0.1.5 — 2026-11-03

### Added

- **What's new** shows what changed in every version since yours.
- **About:** the version you're running, credits and links.

### Changed

- **Window:** the right side has three pages, **LOG**, **MODEL DOWNLOAD** and **ABOUT**. Model Download is the old
  Recommended tab.

## v0.1.4 — 2026-11-03

### Fixed

- **Liar-soft:** a message longer than the text box stopped the game with a "text format error". It's now shortened, or
  keeps its Japanese.

## v0.1.3 — 2026-11-02

### Added

- **Unity:** games built with Yarn Spinner, with their menus, on-screen text and text over artwork.

### Fixed

- **Unity:** curly quotes left a gap in words like `I'm`.

## v0.1.2 — 2026-11-02

### Removed

- **Language box:** Kidoku writes English, and the box only picked a slot in the game. `vntl --lang` still picks one.

## v0.1.1 — 2026-11-02

### Added

- **Updates:** Kidoku says when a new version is out, and **Update** installs it. Your settings, models and translations
  stay.

## v0.1.0 — 2026-11-02

The first release.
