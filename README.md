<p align="center">
  <img src="docs/banner.png" alt="Kidoku - A VN translator: translate visual novels with a local model" width="100%">
</p>

<p align="center">
  <a href="https://github.com/vVKamiVv/Kidoku/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/vVKamiVv/Kidoku?style=flat-square&label=latest&labelColor=251C38&color=FF98C6"></a>
  <img alt="For Windows" src="https://img.shields.io/badge/for-Windows-AEC9FF?style=flat-square&labelColor=251C38">
  <img alt="Runs on your own PC" src="https://img.shields.io/badge/runs_on-your_PC-9BE3B2?style=flat-square&labelColor=251C38">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written_in-Rust-FFE29B?style=flat-square&labelColor=251C38">
  <a href="LICENSE"><img alt="License: GPL 3.0" src="https://img.shields.io/badge/license-GPL_3.0-C3B5D6?style=flat-square&labelColor=251C38"></a>
</p>

<h1 align="center">Kidoku</h1>

<p align="center"><b>A VN translator</b></p>

<p align="center"><b>Point it at a Japanese visual novel, press Translate, play it in English.</b></p>

<p align="center">
  <a href="https://vvkamivv.github.io/Kidoku/">Website</a> · <a href="https://github.com/vVKamiVv/Kidoku/releases/latest">Download</a> · <a href="https://github.com/vVKamiVv/Kidoku/wiki">Guidebook</a> · <a href="CHANGELOG.md">Changelog</a>
</p>

> [!NOTE]
> This is a project I started for my own personal use, so it may or may not work perfectly. I made it with the help of Claude.

> **`! STICKY`** &nbsp; **Anonymous Cat** &nbsp; (=^ω^=)
>
> **How this thread works**
>
> `>>1` Pick the game folder and check its engine is OK.<br>
> `>>2` Pick a model, the AI that does the translating.<br>
> `>>3` List the characters, if you want their names right.
>
> Then press **Translate**. Each finished line lands in the log as a post, and the moon fills with progress.

<p align="center">
  <img src="docs/window.webp" alt="The Kidoku window during a run, with sample lines in Japanese and English in the log" width="100%">
</p>

## `>>1` What it does

- **Finds the engine by itself.** Pick a folder and the app tells you what the game runs on.
- **Stays on your PC.** The models run in [Ollama](https://ollama.com), a free app, and text only goes to your own copy of it.
- **Starts from what's known.** Import a synopsis, characters and descriptions from [VNDB](https://vndb.org), a visual novel database, all editable on the Game Data tab. Only the game's title is sent.
- **Picks up where it stopped.** Press **Stop** whenever you like, then **Translate** to carry on.
- **Shares a translation.** **Share translation…** puts a game's translation in one small file, and another PC with the same game installs it with **Install shared…**, no model needed.
- **Keeps your game safe.** Every file it changes is backed up first, and **Remove translation** puts the originals back.
- **Gets names right.** Give it a list of characters and genders, and the model gets their names and pronouns.
- **Works out genders.** With an image model picked, it fills in genders you left blank, if the story makes them clear.
- **Fits text to the box.** Show it a screenshot of a long line and it measures the game's message box, then rewraps everything to match.
- **Repaints menu images.** It reads the text in buttons and menus, and paints the English in. Labels that already show English stay as they are.
- **Checks the menus' English.** With a menu reading model picked, the story's model translates each label too. If the reading model finds that English better, the label is redone, and the fix is kept for every game.
- **Uses what already exists.** On Ren'Py, show it a version of the game with an official translation, and it copies those lines instead of translating them again.
- **Shows its work.** Watch the Japanese and English arrive, or switch **SHOW LINES** off.
- **Shows what it's using.** The Model tab shows graphics memory (VRAM), RAM and CPU use, live.
- **Downloads models.** The **Model Download** tab has text models for the story and image models for menus, for 4 GB to 24 GB of graphics memory. **All in one** gets the set tested together.

<p align="center">
  <img src="docs/showcase-ja.webp" alt="A scene as the game ships it, in Japanese" width="49%">
  <img src="docs/showcase-en.webp" alt="The same scene after Kidoku, in English" width="49%">
</p>
<p align="center"><sub>Born Freaks! By Liar-Soft</sub></p>

## `>>2` Supported engines

| Engine | What gets translated | Menu images | Worth knowing |
|---|---|---|---|
| **Ren'Py** | Dialogue, choices and interface text | Buttons and labels on plain backgrounds, and text over artwork if you turn it on | The game starts briefly so its script can be read |
| **Unity** | String tables, or Yarn Spinner lines, on-screen text, the game's own lists and text in its code | Yarn Spinner games: text over artwork if you turn it on | Games that use Unity's Localization package or Yarn Spinner only |
| **Liar-soft** | Script and menus | Yes | Speakers come from the name plates, read by the text reader or an image model, and the plates are repainted in English. The engine patch needs a build with the same byte pattern |
| **RPG Maker MV/MZ** | Messages, choices, database, menu terms and plugin text | Short images, encrypted ones too | Other plugin settings stay Japanese until they're listed |
| **Malie** | Messages and names | Not yet | The key is found in the game's program. Older LIBU archives work too |
| **SiglusEngine** | Messages, names, choices, the right-click menu and dialogs | System pictures (`g00`) | The key is worked out from the game's own scenes |
| **QLIE** | Story text, names and choices | Not yet | FilePackVer3.1 packs only |
| **Wolf RPG Editor** | Messages, choices, picture text and databases | Not yet | Old archives only |
| **RealLive** | Messages, names, choices, the right-click menu and dialogs | Its window buttons are already English | Compilers 10002, 110002 and 1110002 |
| **CatSystem2** | Messages, names and choices | Not yet | The passphrase is read from the game's program |
| **Majiro** | Messages, names and choices | Not yet | ArcV3 archives only |
| **YU-RIS** | Messages, names and choices | Not yet | The engine wraps lines itself, and may cut words |
| **BGI/Ethornell** | Messages, names, menus and dialogs | Labels and buttons on menu screens | ARC20 and older PackFile archives, encrypted files too |
| **AdvHD** | Messages, names, choices, phone messages and the settings screen's sample lines | Not yet | Shift-JIS scripts only |
| **KiriKiri** | Messages, shown tag values, and menus and dialogs in `.tjs` files | Not yet | `.ks` scripts. Encrypted archives work when the [guidebook](https://github.com/vVKamiVv/Kidoku/wiki/What-each-engine-can-do#kirikiri-encryption) lists their encryption |
| **Artemis** | Messages, names, choices and pop-ups | Labels on plain backgrounds, and drawn names | Version 6 and 8 archives with `.iet` scripts only |
| **Softpal** | Messages, names and choices | Not yet | `Sv20` scripts only |
| **FVP** | Messages, names and other text the script passes around | Not yet | Strings it only compares stay Japanese |
| **RPG Maker XP/VX/Ace** | Messages, choices, database, menu terms and text the scripts plainly show | Not yet | Script text is only changed where it's plainly shown on screen |
| **RPG Maker 2000/2003** | Messages, choices, database and menu terms | Not yet | Long messages go on to a new page |
| **TyranoScript** | Scenes, names, buttons and the engine's own prompts, in a folder, `app.asar` or the exe | Not yet | Other text in the game's `.js` and HTML stays Japanese |
| **NScripter** | Messages, choices and menus | Not yet | Old saves won't line up with the new script |

The [guidebook](https://github.com/vVKamiVv/Kidoku/wiki/What-each-engine-can-do) has more on each.

## `>>3` Getting started

**You'll need**

- Windows, the only system it's built and tested on
- [Ollama](https://ollama.com), which runs the models
- A graphics card (GPU) with about 6 GB of its memory free, and about 6 GB of disk, for the default text model

**Install it**

Get **Kidoku-Setup.exe** from the [latest release](https://github.com/vVKamiVv/Kidoku/releases/latest) and run it. It installs for your Windows user and needs no administrator rights.

**If Windows shows a warning:** the app isn't signed, so choose **More info**, then **Run anyway**. To check first that the file is the right one, open PowerShell from the Start menu and run:

```powershell
Get-FileHash "$HOME\Downloads\Kidoku-Setup.exe"
```

The code under **Hash** should match the one for `Kidoku-Setup.exe` on the release page, capitals aside.

To build it yourself instead, get [Rust](https://rustup.rs), the current stable version:

```bash
git clone https://github.com/vVKamiVv/Kidoku.git
cd Kidoku/app
cargo build --release
```

Then open **Kidoku.bat** in the main folder. In `app`, `cargo test` runs the tests, and `release.bat` builds the release files.

**Update it**

When a new version is out, Kidoku offers it at the top of its window. **What's new** shows what changed, and **Update** installs it.

**Run it**

1. Start Ollama, then open **Kidoku**.
2. On the **Model Download** tab, press **Get** next to **All in one**: a 20.3 GB download, for a 12 GB GPU. Or get just the biggest text model your GPU holds. **VNTL Llama 8B** suits 8 GB.
3. On the **Game** tab, pick the folder with the game's `.exe`. A green **OK** means its engine is supported.
4. Press **Translate**, and start the game when it says Done.

If you got just a text model, also get the **Text reader** and an image model for menu images, blank genders and fitting text.

On a GPU with 8 GB of memory, the text and image models run one after the other.

The [guidebook](https://github.com/vVKamiVv/Kidoku/wiki) covers every option, and what to do when something goes wrong.

<p align="center">
  <img src="docs/tabs.webp" alt="The Model and Game Data tabs" width="100%">
</p>

## `>>4` Memory and speed

Memory is how many earlier lines the text model sees. More lines give better English, a little slower. The slider on the **Model** tab goes from 6 to 24, and works during a run.

| Memory | Lines per minute |
|---|---|
| 6 lines | About 98 |
| **12 lines (default)** | **About 91** |
| 24 lines | About 82 |

<sub>Measured with VNTL Llama 8B on an RTX 3060 Ti 8 GB with other programs using the card. A free card went about twice as fast. Your speed will depend on your GPU and the game's text.</sub>

## `>>5` Keeping the models on track

Local models slip in ways you can predict, so Kidoku asks its questions in ways that catch them:

| A model… | So Kidoku… |
|---|---|
| leans to the first of two answers it's shown | asks every either-or question both ways round, and acts only when both agree |
| mixes up letters that look alike, as パ and バ, テ and デ, ノ and / | lets the words decide which is real Japanese, since the picture can't |
| reads a shape or English as Japanese | asks plainly whether the picture holds Japanese, and drops a reading too long for its space |
| can be sure of a wrong meaning | has the story model translate the label too, and a third model judge between them |
| answers differently with other labels beside it | checks each label on its own |

Corrections it makes are remembered for every game. The [guidebook](https://github.com/vVKamiVv/Kidoku/wiki/How-Kidoku-handles-the-models) has more.

## `>>6` Command line

Kidoku also works from a terminal, with `vntl.exe` from the [latest release](https://github.com/vVKamiVv/Kidoku/releases/latest). `<game>` is the game's folder.

```bash
vntl detect <game>
vntl translate <game> --model <name>
vntl write <game>
```

<details>
<summary><b>The commands and main options</b></summary>

| Command | What it does |
|---|---|
| `detect <game>` | Shows which engine a game uses |
| `extract <game>` | Reads the game's script, or lists its Unity string tables |
| `translate <game>` | Translates, resumes where it left off, and installs the result |
| `write <game>` | Writes and checks the saved translation, without the model |
| `share <game> <file>` | Puts the game's translation in a `.kidoku` file for another PC |
| `install <game> <file>` | Installs a `.kidoku` file made on another PC, over the same version of the game |
| `fit <game> <image>` | Measures the message box from a screenshot of a long line. Run `write` next to rewrap the text |
| `pull [model]` | Downloads a model into Ollama, VNTL Llama 8B by default. `pull meikiocr` gets the text reader, `pull lama` the inpainting model |
| `vndb <game> [title or id]` | Fills in the synopsis, characters and descriptions from VNDB |

| `translate` option | What it does |
|---|---|
| `--model <name>` | The model to translate with |
| `--url <address>` | The model server, Ollama by default |
| `--history <6-24>` | Earlier lines a VNTL model sees |
| `--vision-model <name>` | An image model, to read and repaint menu images |
| `--reading-model <name>` | A model that reads menu images better, such as `qwen2.5vl:7b`. The image model still writes their English |
| `--no-images` | Leaves menu images alone |
| `--art` | Ren'Py: also paints English over text in artwork. Slow, and it can look edited |
| `--reference <folder>` | A Ren'Py build with an official translation to copy from |
| `--label <name>` | Only this Ren'Py scene |
| `--file <name>` | Only this script or data file |
| `--ui` | With `--label` or `--file`, also translates the interface |
| `--fresh` | Starts over, setting the saved translations aside |
| `--retranslate` | Unity: retranslates text the game already has |
| `--redump` | Ren'Py: reads the script again after a game update |
| `--lang <name>` | The language slot in the game, `english` by default |

</details>

## `>>7` Your files

| Where | What's there |
|---|---|
| `vntl_work/` in the game folder | Saved progress and `characters.txt` |
| `vntl_work/box.txt` | The measured message box, in letters and rows, if you used **Fit text to the box** |
| `*.vntl-orig` next to a changed file | The original, untouched |
| `%APPDATA%\VN Translator\label_memory.txt` | Menu English the app corrected, used again in every game |

**Remove translation** puts the originals back and keeps your progress. If a game update changed a file, the new file stays.

This repo holds no game files. Please use the app on games you own.

Something went wrong? Press **Save log…** on the About page, then [open an issue](https://github.com/vVKamiVv/Kidoku/issues/new/choose) and attach the file. It lists your PC and models too.

## `>>8` Credits and license

Kidoku is free software under the [GNU General Public License, version 3](LICENSE). It builds on arc_unpacker, CrySirror, Slint, VNTL, meikiocr and others: [CREDITS.md](CREDITS.md) thanks them all.

---

<p align="center">
  <img src="docs/cats.png" alt="The board's resident cat: asleep, cheering, worried, alarmed, awake and blinking" width="480">
</p>

<p align="center">
  <img src="app/ui/badge.png" alt="Kidoku, local model" width="88" height="31">
  <br>
  <sub><i>best viewed at night with a warm GPU (^_^)</i></sub>
</p>
