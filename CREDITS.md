# Credits

Kidoku stands on other people's work. Thank you all.

## Code

- [arc_unpacker](https://github.com/vn-tools/arc_unpacker) by rr- and contributors, GPL-3.0-or-later. Reading BGI's CBG
  pictures (`app/src/cbg.rs`), and the encryption of KiriKiri archives by title (`app/src/xp3.rs`), follow it.
- [CrySirror](https://github.com/xmoezzz/CrySirror) by xmoezzz and contributors, MPL-2.0. Finding RealLive's second key
  (`app/src/reallive.rs`), and two of KiriKiri's encryptions (`app/src/xp3.rs`), follow it.
- [Slint](https://slint.dev) draws the window. Kidoku uses it under the GPL, version 3.
- Every other library, with its version, is in [`app/Cargo.toml`](app/Cargo.toml).

## Models and fonts

Kidoku downloads these when you ask for them. None of them is in this repo.

- [VNTL](https://huggingface.co/lmg-anon) by lmg-anon translates the story.
- [meikiocr](https://huggingface.co/rtr46) by rtr46, LGPL-3.0, reads text in pictures.
- [AnimeMangaInpainting](https://huggingface.co/dreMaz/AnimeMangaInpainting) by dreMaz, MIT, in
  [mayocream's version](https://huggingface.co/mayocream/lama-manga-onnx), Apache-2.0, fills in behind text.
- [Google Fonts](https://github.com/google/fonts) has the font pack, under the SIL Open Font License.
- [Ollama](https://ollama.com) runs the models, and [VNDB](https://vndb.org) has the synopses and characters.

## Website

- [DotGothic16](https://github.com/fontworks-fonts/DotGothic16) and [M PLUS 1](https://github.com/coz-m/MPLUS_FONTS),
  under the SIL Open Font License. Their licences are in [`site/fonts`](site/fonts).

## Pictures

- *Born Freaks!* is by Liar-Soft. Its scene shows a translation, and belongs to them.
