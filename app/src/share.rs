//! Shared translations: everything Kidoku changed or added in a game, in one `.kidoku` file another
//! PC installs without a model. A changed file goes as its difference from the game's own copy, so the
//! file carries the translation and not the game, and installs only over the same version of it.
//!
//! The file is one zlib stream: a marker line, the engine, then each file as a kind and a path.
//! A changed file gives its base's length and CRC, then copy and literal steps, then the result's
//! length and CRC; an added file gives its length, CRC and bytes.

use crate::renpy::{detect, tl_dir};
use crate::{backup, backups, keep_original, ours, replace_with, stamp_text, updated, write_whole, R};
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::{Compression, Crc};
use std::collections::HashMap;
use std::fs;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Component, Path, PathBuf};

const MAGIC: &[u8] = b"KIDOKU-SHARE 1\n";
/// A game file Kidoku rewrote, kept as *.vntl-orig.
const CHANGED: u8 = 0;
/// A file Kidoku keeps in a folder of its own (Ren'Py's translation folder, `vntl_work`).
const ADDED: u8 = 1;
/// A file Kidoku added among the game's own, marked *.vntl-new.
const MARKED: u8 = 2;
const COPY: u8 = 0;
const LITERAL: u8 = 1;
const END: u8 = 2;
const LANGUAGE: &str = "english";
const CUT: &str = "The translation file is cut short or damaged.";
const DAMAGED: &str = "The translation file is damaged.";

fn crc(b: &[u8]) -> u32 {
    let mut c = Crc::new();
    c.update(b);
    c.sum()
}

/// A file's bytes without reading it all in: a mapped view, or nothing for an empty file.
fn load(p: &Path) -> R<Box<dyn AsRef<[u8]>>> {
    let f = fs::File::open(p).map_err(|e| format!("{}: {e}", p.display()))?;
    if f.metadata().map_err(|e| e.to_string())?.len() == 0 {
        return Ok(Box::new(Vec::new()));
    }
    // SAFETY: game files aren't changed while Kidoku reads them; a file changed underneath only gives wrong bytes.
    Ok(Box::new(unsafe { memmap2::Mmap::map(&f) }.map_err(|e| format!("{}: {e}", p.display()))?))
}

/// The files named in `list`, one per line, under Ren'Py's translation folder `tl`.
fn listed(tl: &Path, list: &Path) -> Vec<PathBuf> {
    fs::read_to_string(list).unwrap_or_default().lines().filter(|l| !l.is_empty()).map(|l| tl.join(l)).collect()
}

/// Every file of the translation, with its kind.
fn translated(game: &Path) -> Vec<(PathBuf, u8)> {
    let mut out: Vec<(PathBuf, u8)> = backups(game).into_iter().filter_map(|b| {
        let name = b.to_string_lossy().into_owned();
        match name.strip_suffix(".vntl-orig") {
            Some(p) => Some((PathBuf::from(p), CHANGED)),
            None => name.strip_suffix(".vntl-new").map(|p| (PathBuf::from(p), MARKED)),
        }
    }).collect();
    // Ren'Py's translation is a folder of its own: our `vntl_` files and the pictures and files they list.
    let tl = tl_dir(game, LANGUAGE);
    let ours_here = fs::read_dir(&tl).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("vntl_")));
    let pictures = game.join("vntl_work").join("image_files.txt");
    let mut added: Vec<PathBuf> = ours_here.chain(listed(&tl, &tl.join("vntl_files.txt"))).chain(listed(&tl, &pictures)).collect();
    added.push(pictures);
    out.extend(added.into_iter().map(|p| (p, ADDED)));
    out.retain(|(p, _)| p.is_file());
    out.sort();
    out.dedup();
    out
}

fn count(n: usize) -> String {
    if n == 1 { "1 file".into() } else { format!("{n} files") }
}

fn put_str(w: &mut impl Write, s: &str) -> io::Result<()> {
    w.write_all(&(s.len() as u32).to_le_bytes())?;
    w.write_all(s.as_bytes())
}

/// rsync's rolling sum over a window of the file.
struct Rolling {
    a: u32,
    b: u32,
}

impl Rolling {
    fn new(w: &[u8]) -> Rolling {
        let n = w.len() as u32;
        let (mut a, mut b) = (0u32, 0u32);
        for (i, &x) in w.iter().enumerate() {
            a = a.wrapping_add(x as u32);
            b = b.wrapping_add((n - i as u32).wrapping_mul(x as u32));
        }
        Rolling { a, b }
    }

    fn value(&self) -> u32 {
        (self.a & 0xFFFF) | (self.b << 16)
    }

    fn roll(&mut self, out: u8, into: u8, n: usize) {
        self.a = self.a.wrapping_sub(out as u32).wrapping_add(into as u32);
        self.b = self.b.wrapping_sub((n as u32).wrapping_mul(out as u32)).wrapping_add(self.a);
    }
}

/// `new` as copies from `base` where they match, and its own bytes where they don't.
fn diff(base: &[u8], new: &[u8], w: &mut impl Write) -> io::Result<()> {
    for v in [base.len() as u64, crc(base) as u64, new.len() as u64, crc(new) as u64] {
        w.write_all(&v.to_le_bytes())?;
    }
    let block = (base.len() >> 20).next_power_of_two().clamp(64, 4096);
    let mut index = HashMap::new();
    for (k, c) in base.chunks_exact(block).enumerate() {
        index.entry(Rolling::new(c).value()).or_insert(k * block);
    }
    let literal = |w: &mut dyn Write, b: &[u8]| -> io::Result<()> {
        if b.is_empty() {
            return Ok(());
        }
        w.write_all(&[LITERAL])?;
        w.write_all(&(b.len() as u64).to_le_bytes())?;
        w.write_all(b)
    };
    let (mut i, mut lit) = (0, 0);
    let mut sum = (new.len() >= block).then(|| Rolling::new(&new[..block]));
    while let Some(s) = sum.as_mut().filter(|_| i + block <= new.len()) {
        if let Some(&o) = index.get(&s.value()) && base[o..o + block] == new[i..i + block] {
            let (mut at, mut from) = (i, o);
            while at > lit && from > 0 && new[at - 1] == base[from - 1] {
                at -= 1;
                from -= 1;
            }
            let n = new[at..].iter().zip(&base[from..]).take_while(|(a, b)| a == b).count();
            literal(w, &new[lit..at])?;
            w.write_all(&[COPY])?;
            w.write_all(&(from as u64).to_le_bytes())?;
            w.write_all(&(n as u64).to_le_bytes())?;
            (i, lit) = (at + n, at + n);
            sum = (i + block <= new.len()).then(|| Rolling::new(&new[i..i + block]));
            continue;
        }
        if i + block < new.len() {
            s.roll(new[i], new[i + block], block);
        }
        i += 1;
    }
    literal(w, &new[lit..])?;
    w.write_all(&[END])
}

/// Writes the game's translation to `to`. Returns a line to show.
pub fn export(game: &Path, to: &Path) -> R<String> {
    let files = translated(game);
    if files.is_empty() {
        return Err("There's no Kidoku translation in this game to share yet.".into());
    }
    let io = |e: io::Error| format!("{}: {e}", to.display());
    let write = || -> R<()> {
        let mut z = ZlibEncoder::new(BufWriter::new(fs::File::create(to).map_err(io)?), Compression::default());
        z.write_all(MAGIC).map_err(io)?;
        put_str(&mut z, detect(game)).map_err(io)?;
        z.write_all(&(files.len() as u32).to_le_bytes()).map_err(io)?;
        for (p, kind) in &files {
            let rel = p.strip_prefix(game).map_err(|_| format!("{}: outside the game folder", p.display()))?;
            let rel = rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
            z.write_all(&[*kind]).map_err(io)?;
            put_str(&mut z, &rel).map_err(io)?;
            if *kind == CHANGED {
                if updated(p) {
                    return Err(format!("{rel}: changed by a game update since it was translated. Translate the game again before sharing it."));
                }
                diff(load(&backup(p))?.as_ref().as_ref(), load(p)?.as_ref().as_ref(), &mut z).map_err(io)?;
            } else {
                let b = load(p)?;
                let b = b.as_ref().as_ref();
                z.write_all(&(b.len() as u64).to_le_bytes()).map_err(io)?;
                z.write_all(&crc(b).to_le_bytes()).map_err(io)?;
                z.write_all(b).map_err(io)?;
            }
        }
        z.finish().and_then(|mut w| w.flush()).map_err(io)
    };
    // a file cut short would only fail on the other PC
    write().inspect_err(|_| _ = fs::remove_file(to))?;
    Ok(format!("Shared {} of this game's translation in {}.", count(files.len()), to.display()))
}

struct Pack<In: Read>(In);

impl<In: Read> Pack<In> {
    fn bytes<const N: usize>(&mut self) -> R<[u8; N]> {
        let mut b = [0; N];
        self.0.read_exact(&mut b).map_err(|_| CUT.to_string())?;
        Ok(b)
    }

    fn u8(&mut self) -> R<u8> {
        Ok(self.bytes::<1>()?[0])
    }

    fn u32(&mut self) -> R<u32> {
        Ok(u32::from_le_bytes(self.bytes()?))
    }

    fn u64(&mut self) -> R<u64> {
        Ok(u64::from_le_bytes(self.bytes()?))
    }

    fn text(&mut self) -> R<String> {
        let n = self.u32()? as usize;
        let mut b = Vec::new();
        (&mut self.0).take(n as u64).read_to_end(&mut b).map_err(|e| e.to_string())?;
        (b.len() == n).then_some(()).ok_or(CUT)?;
        String::from_utf8(b).map_err(|_| DAMAGED.into())
    }

    /// The next `n` bytes, into `out` and a running CRC.
    fn copy(&mut self, n: u64, out: &mut dyn Write, c: &mut Crc) -> R<()> {
        let mut left = n;
        let mut buf = vec![0; 1 << 16];
        while left > 0 {
            let k = left.min(buf.len() as u64) as usize;
            self.0.read_exact(&mut buf[..k]).map_err(|_| CUT.to_string())?;
            c.update(&buf[..k]);
            out.write_all(&buf[..k]).map_err(|e| e.to_string())?;
            left -= k as u64;
        }
        Ok(())
    }

    /// One changed file's steps over `base`, into `out`. Returns the result's length and CRC.
    fn apply(&mut self, base: &[u8], out: &mut dyn Write) -> R<(u64, u32)> {
        let (mut c, mut len) = (Crc::new(), 0u64);
        loop {
            match self.u8()? {
                COPY => {
                    let (at, n) = (self.u64()? as usize, self.u64()? as usize);
                    let part = at.checked_add(n).and_then(|end| base.get(at..end)).ok_or(DAMAGED)?;
                    c.update(part);
                    out.write_all(part).map_err(|e| e.to_string())?;
                    len += n as u64;
                }
                LITERAL => {
                    let n = self.u64()?;
                    self.copy(n, out, &mut c)?;
                    len += n;
                }
                END => return Ok((len, c.sum())),
                _ => return Err(DAMAGED.into()),
            }
        }
    }
}

/// Where a file named in the translation goes: inside the game, never over Kidoku's own backups, and
/// a file of Kidoku's own folders only there.
fn place(game: &Path, rel: &str, kind: u8) -> R<PathBuf> {
    let bad = || format!("The translation file names a file it can't write: {rel}");
    let path = Path::new(rel);
    // Windows ignores case and trailing dots and spaces, and a colon names a file's stream
    let name = rel.trim_end_matches(['.', ' ']).to_ascii_lowercase();
    if rel.is_empty() || rel.contains(':') || path.components().any(|c| !matches!(c, Component::Normal(_))) || name.contains(".vntl-") || name.ends_with(".tmp") {
        return Err(bad());
    }
    if kind == ADDED && !(rel.starts_with("game/tl/") || rel.starts_with("vntl_work/")) {
        return Err(bad());
    }
    Ok(game.join(path))
}

/// Reads the translation at `from`; with `write` false it only checks that every file fits this game.
fn walk(game: &Path, from: &Path, write: bool) -> R<usize> {
    let file = fs::File::open(from).map_err(|e| format!("{}: {e}", from.display()))?;
    let mut pack = Pack(ZlibDecoder::new(BufReader::new(file)));
    let mut magic = [0; MAGIC.len()];
    if pack.0.read_exact(&mut magic).is_err() || magic != MAGIC {
        return Err(format!("{} isn't a Kidoku translation file.", from.display()));
    }
    let (theirs, here) = (pack.text()?, detect(game));
    if theirs != here {
        return Err(format!("This translation is for a {theirs} game, and this folder holds a {here} one."));
    }
    // Ren'Py files of Kidoku's own here, which a translation may replace
    let tl = tl_dir(game, LANGUAGE);
    let mine = listed(&tl, &tl.join("vntl_files.txt"));
    let count = pack.u32()? as usize;
    for _ in 0..count {
        let kind = pack.u8()?;
        let rel = pack.text()?;
        let p = place(game, &rel, kind)?;
        match kind {
            CHANGED => {
                let (base_len, base_sum, new_len, new_sum) = (pack.u64()?, pack.u64()? as u32, pack.u64()?, pack.u64()? as u32);
                let other = || format!("{rel}: this game's copy isn't the one the translation was made from. It may be another version of the game.");
                if write {
                    // so the base is mapped from the backup: Windows can't replace a mapped file
                    keep_original(&p).map_err(|e| format!("{rel}: {e}"))?;
                } else if updated(&p) {
                    return Err(format!("{rel}: changed by a game update since Kidoku last wrote it. Use Remove translation first."));
                }
                let b = backup(&p);
                let base = load(if b.exists() { &b } else { &p }).map_err(|_| other())?;
                let base = base.as_ref().as_ref();
                if base.len() as u64 != base_len || (!write && crc(base) != base_sum) {
                    return Err(other());
                }
                let mut steps = |out: &mut dyn Write| -> R<()> {
                    if pack.apply(base, out)? != (new_len, new_sum) {
                        return Err(format!("{rel}: didn't come out as the translation made it. It may be another version of the game."));
                    }
                    Ok(())
                };
                if write {
                    replace_with(&p, &stamp_text(new_len, new_sum), &mut steps)?;
                } else {
                    steps(&mut io::sink())?;
                }
            }
            ADDED | MARKED => {
                let (len, sum) = (pack.u64()?, pack.u32()?);
                let kidokus = if kind == MARKED {
                    ours(&p).exists()
                } else {
                    rel.starts_with("vntl_work/") || p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("vntl_")) || mine.contains(&p)
                };
                if !write && p.exists() && !kidokus {
                    return Err(format!("{rel}: the game has a file of its own there, which this translation would replace."));
                }
                let (mut bytes, mut sink, mut c) = (Vec::new(), io::sink(), Crc::new());
                pack.copy(len, if write { &mut bytes } else { &mut sink }, &mut c)?;
                if c.sum() != sum {
                    return Err(DAMAGED.into());
                }
                if write {
                    let err = |e: io::Error| format!("{rel}: {e}");
                    p.parent().map(fs::create_dir_all).transpose().map_err(err)?;
                    if kind == MARKED {
                        fs::write(ours(&p), "").map_err(err)?;
                    }
                    write_whole(&p, &bytes).map_err(err)?;
                }
            }
            _ => return Err("The translation file is damaged, or from a newer Kidoku.".into()),
        }
    }
    Ok(count)
}

/// Installs the translation at `from` into the game, after checking it fits every file first.
/// Returns a line to show.
pub fn install(game: &Path, from: &Path) -> R<String> {
    walk(game, from, false)?;
    let n = walk(game, from, true)?;
    Ok(format!("Installed the shared translation: {}. Remove translation takes it out again.", count(n)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vntl-share-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("data")).unwrap();
        dir
    }

    fn game(name: &str, archive: &[u8]) -> PathBuf {
        let dir = folder(name);
        fs::write(dir.join("data").join("arc.bin"), archive).unwrap();
        dir
    }

    #[test]
    fn a_shared_translation_installs_over_the_same_game_and_nothing_else() {
        let original: Vec<u8> = (0..300_000u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 11) as u8).collect();
        let mut translated = original.clone();
        translated[..16].copy_from_slice(b"a header, edited");
        translated.splice(150_000..150_100, b"English in the middle".iter().copied());
        translated.extend(b"a new index on the end");

        let from = game("from", &original);
        crate::replace_file(&from.join("data").join("arc.bin"), &translated).unwrap();
        let added = from.join("data").join("english.pak");
        fs::write(&added, b"our own archive").unwrap();
        fs::write(ours(&added), "").unwrap();
        let pack = from.join("shared.kidoku");
        export(&from, &pack).unwrap();
        assert!(fs::metadata(&pack).unwrap().len() < 2_000, "the game's own bytes aren't in it");

        let to = game("to", &original);
        install(&to, &pack).unwrap();
        assert_eq!(fs::read(to.join("data").join("arc.bin")).unwrap(), translated);
        assert_eq!(fs::read(backup(&to.join("data").join("arc.bin"))).unwrap(), original);
        assert_eq!(fs::read(to.join("data").join("english.pak")).unwrap(), b"our own archive");
        assert!(ours(&to.join("data").join("english.pak")).exists());
        install(&to, &pack).unwrap();
        assert_eq!(fs::read(to.join("data").join("arc.bin")).unwrap(), translated, "a second install gives the same");

        let mut other = original.clone();
        other[200_000] ^= 1;
        let elsewhere = game("other", &other);
        assert!(install(&elsewhere, &pack).unwrap_err().contains("another version"));
        assert_eq!(fs::read(elsewhere.join("data").join("arc.bin")).unwrap(), other, "nothing written");
        assert!(!elsewhere.join("data").join("english.pak").exists());

        fs::write(from.join("data").join("arc.bin"), b"a game update").unwrap();
        assert!(export(&from, &pack).unwrap_err().contains("game update"));
        assert!(!pack.exists(), "no file cut short is left to share");
        for d in [from, to, elsewhere] {
            let _ = fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_diff_rebuilds_the_file_at_every_edge() {
        let base: Vec<u8> = (0..5000u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
        let cases: [(&[u8], Vec<u8>); 9] = [
            (&[], vec![]),
            (&[], b"new".to_vec()),
            (&base[..], vec![]),
            (&base[..], base.clone()),
            (&base[..], base[..63].to_vec()),
            (&base[..63], base.clone()),
            (&base[..], [&b"x"[..], &base[..]].concat()),
            (&base[..], base[base.len() - 64..].to_vec()),
            (&base[..], [&base[64..128], &b"mid"[..], &base[..64], &base[..64]].concat()),
        ];
        for (old, new) in cases {
            let mut out = Vec::new();
            diff(old, &new, &mut out).unwrap();
            let (mut got, mut pack) = (Vec::new(), Pack(&out[32..]));
            assert_eq!(pack.apply(old, &mut got).unwrap(), (new.len() as u64, crc(&new)));
            assert_eq!(got, new);
        }
    }

    #[test]
    fn a_renpy_translation_makes_its_folders_and_never_replaces_the_games_own_files() {
        let renpy = |name: &str| {
            let dir = folder(name);
            fs::create_dir_all(dir.join("renpy")).unwrap();
            fs::create_dir_all(dir.join("game")).unwrap();
            dir
        };
        let from = renpy("renpy-from");
        let tl = tl_dir(&from, LANGUAGE);
        fs::create_dir_all(tl.join("gui")).unwrap();
        fs::write(tl.join("vntl_a.rpy"), "translate english x:").unwrap();
        fs::write(tl.join("vntl_files.txt"), "gui/a.png\n").unwrap();
        fs::write(tl.join("gui").join("a.png"), b"our picture").unwrap();
        let pack = from.join("shared.kidoku");
        export(&from, &pack).unwrap();

        let to = renpy("renpy-to");
        install(&to, &pack).unwrap();
        assert_eq!(fs::read(tl_dir(&to, LANGUAGE).join("gui").join("a.png")).unwrap(), b"our picture");
        install(&to, &pack).unwrap();

        let official = renpy("renpy-official");
        fs::create_dir_all(tl_dir(&official, LANGUAGE).join("gui")).unwrap();
        fs::write(tl_dir(&official, LANGUAGE).join("gui").join("a.png"), b"the game's own").unwrap();
        assert!(install(&official, &pack).unwrap_err().contains("of its own"));
        assert_eq!(fs::read(tl_dir(&official, LANGUAGE).join("gui").join("a.png")).unwrap(), b"the game's own");
        for d in [from, to, official] {
            let _ = fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_file_named_outside_the_game_or_over_a_backup_is_refused() {
        let dir = folder("paths");
        for rel in ["../x", "data/arc.bin.vntl-orig", "/abs", "C:/x", "data/arc.bin.VNTL-ORIG", "data/arc.bin.vntl-orig. ", "data/arc.bin::$DATA", "data/arc.bin.vntl-orig.old-1"] {
            assert!(place(&dir, rel, MARKED).is_err(), "{rel}");
        }
        assert!(place(&dir, "data/x.png", ADDED).is_err(), "Kidoku's own folders only");
        assert!(place(&dir, "game/tl/english/vntl_a.rpy", ADDED).is_ok());
        let _ = fs::remove_dir_all(dir);
    }
}
