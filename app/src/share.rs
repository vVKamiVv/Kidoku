//! Shared translations: everything Kidoku changed or added in a game, in one `.kidoku` file another
//! PC installs without a model. A changed file goes as its difference from the game's own copy, so the
//! file carries the translation and not the game, and installs only over the same version of it.
//!
//! The file is one zlib stream: a marker line, the engine, then each file as a kind and a path.
//! A changed file gives its base's length and CRC, then copy and literal steps, then the result's
//! length and CRC; an added file gives its length, CRC and bytes.

use crate::renpy::{detect, tl_dir};
use crate::{add_with, backup, backups, keep_original, ours, replace_with, stamp_text, updated, write_by, write_whole, R};
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::{Compression, Crc};
use regex::Regex;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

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
const RENPY: &str = "renpy";
/// More than any translation has: a longer path, more files, a longer list of them.
const LONGEST_NAME: usize = 1 << 10;
const MOST_FILES: u32 = 1 << 16;
const LONGEST_LIST: u64 = 1 << 24;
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

/// A part of a path that isn't a plain name to Windows: `..`, one with a drive's or a stream's colon, one
/// whose last dots and spaces get dropped, or a device such as `NUL.txt`.
static ODD_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)^$|[. ]$|[\x00-\x1f:*?"<>|]|^(?:con|prn|aux|nul|conin\$|conout\$|(?:com|lpt)[0-9¹²³]) *(?:\.|$)"#).unwrap()
});
/// The form of the short second name Windows gives a file, as `VNTL_F~1.TXT`: it could be any file's.
static SHORT_NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[^.]{1,6}~[0-9]+(?:\.|$)").unwrap());

fn parts(rel: &str) -> std::str::Split<'_, [char; 2]> {
    rel.split(['/', '\\'])
}

/// Whether `rel` stays under the folder it's joined to, and is the name the file gets.
fn stays_inside(rel: &str) -> bool {
    !parts(rel).any(|n| ODD_NAME.is_match(n))
}

/// The same for every spelling of one path: Windows compares names in capitals.
fn key(p: &Path) -> String {
    p.components().map(|c| c.as_os_str().to_string_lossy().to_uppercase()).collect::<Vec<_>>().join("/")
}

/// The files named in `list`, one per line, under Ren'Py's translation folder `tl`. Remove translation
/// deletes them, so nothing outside `tl` counts.
fn listed(tl: &Path, list: &Path) -> Vec<PathBuf> {
    fs::read_to_string(list).unwrap_or_default().lines().filter(|l| stays_inside(l)).map(|l| tl.join(l)).collect()
}

/// Where Kidoku lists the pictures it painted for Ren'Py, and every file it added to `tl`.
fn lists(game: &Path) -> [PathBuf; 2] {
    [game.join("vntl_work").join("image_files.txt"), tl_dir(game, LANGUAGE).join("vntl_files.txt")]
}

/// A script or list of Kidoku's own, by its name.
fn is_ours(tl: &Path, p: &Path) -> bool {
    p.parent() == Some(tl) && p.file_name().is_some_and(|n| n.to_string_lossy().to_ascii_lowercase().starts_with("vntl_"))
}

/// What a Ren'Py translation put in the game's translation folder, which is what Remove translation
/// deletes: our `vntl_` files and the pictures and fonts they list.
pub fn added(game: &Path) -> Vec<PathBuf> {
    let tl = tl_dir(game, LANGUAGE);
    let scripts = fs::read_dir(&tl).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| is_ours(&tl, p));
    let mut out: Vec<PathBuf> = scripts.chain(lists(game).iter().flat_map(|l| listed(&tl, l))).filter(|p| p.is_file()).collect();
    out.sort_by_key(|p| key(p));
    out.dedup_by_key(|p| key(p));
    out
}

/// Every file of the translation, with its kind. Ren'Py's is a folder of its own beside the game's files.
fn translated(game: &Path) -> Vec<(PathBuf, u8)> {
    let mut out: Vec<(PathBuf, u8)> = if detect(game) == RENPY {
        let [pictures, _] = lists(game);
        added(game).into_iter().chain([pictures]).map(|p| (p, ADDED)).collect()
    } else {
        backups(game).into_iter().filter_map(|b| {
            let name = b.to_string_lossy().into_owned();
            match name.strip_suffix(".vntl-orig") {
                Some(p) => Some((PathBuf::from(p), CHANGED)),
                None => name.strip_suffix(".vntl-new").map(|p| (PathBuf::from(p), MARKED)),
            }
        }).collect()
    };
    out.retain(|(p, _)| p.is_file());
    out.sort();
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
    // a file cut short would only fail on the other PC
    write_by(to, &mut |out| {
        let mut z = ZlibEncoder::new(out, Compression::default());
        z.write_all(MAGIC).map_err(io)?;
        put_str(&mut z, detect(game)).map_err(io)?;
        z.write_all(&(files.len() as u32).to_le_bytes()).map_err(io)?;
        for (p, kind) in &files {
            let rel = p.strip_prefix(game).map_err(|_| format!("{}: outside the game folder", p.display()))?;
            let rel = rel.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
            z.write_all(&[*kind]).map_err(io)?;
            put_str(&mut z, &rel).map_err(io)?;
            place(game, &rel, *kind)?; // or the other PC would refuse it
            if updated(p) {
                return Err(format!("{rel}: changed by a game update since it was translated. Translate the game again before sharing it."));
            }
            if *kind == CHANGED {
                diff(load(&backup(p))?.as_ref().as_ref(), load(p)?.as_ref().as_ref(), &mut z).map_err(io)?;
            } else {
                let b = load(p)?;
                let b = b.as_ref().as_ref();
                z.write_all(&(b.len() as u64).to_le_bytes()).map_err(io)?;
                z.write_all(&crc(b).to_le_bytes()).map_err(io)?;
                z.write_all(b).map_err(io)?;
            }
        }
        z.finish().map(|_| ()).map_err(io)
    })?;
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
        if n > LONGEST_NAME {
            return Err(DAMAGED.into());
        }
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

    /// One changed file's steps over `base`, into `out`, which come to `len` bytes. Returns their CRC.
    fn apply(&mut self, base: &[u8], len: u64, out: &mut dyn Write) -> R<u32> {
        let (mut c, mut left) = (Crc::new(), len);
        loop {
            match self.u8()? {
                COPY => {
                    let (at, n) = (self.u64()? as usize, self.u64()? as usize);
                    let part = at.checked_add(n).and_then(|end| base.get(at..end)).ok_or(DAMAGED)?;
                    left = left.checked_sub(n as u64).ok_or(DAMAGED)?;
                    c.update(part);
                    out.write_all(part).map_err(|e| e.to_string())?;
                }
                LITERAL => {
                    let n = self.u64()?;
                    left = left.checked_sub(n).ok_or(DAMAGED)?;
                    self.copy(n, out, &mut c)?;
                }
                END if left == 0 => return Ok(c.sum()),
                _ => return Err(DAMAGED.into()),
            }
        }
    }
}

/// Where a file named in the translation goes: inside the game, never over Kidoku's own files, and one
/// of a Ren'Py translation only among those.
fn place(game: &Path, rel: &str, kind: u8) -> R<PathBuf> {
    let bad = || format!("The translation file names a file it can't write: {rel}");
    let name = rel.to_ascii_lowercase();
    if !stays_inside(rel) || parts(rel).any(|n| SHORT_NAME.is_match(n)) || name.contains(".vntl-") || name.ends_with(".tmp") {
        return Err(bad());
    }
    let (p, tl) = (game.join(rel), tl_dir(game, LANGUAGE));
    let fits = if kind == ADDED {
        p != tl && p.starts_with(tl) || p == lists(game)[0]
    } else {
        parts(rel).next().is_none_or(|n| !n.eq_ignore_ascii_case("vntl_work"))
    };
    if fits { Ok(p) } else { Err(bad()) }
}

/// Reads the translation at `from`, and gives the files in it by their `key`. First without `files`,
/// which only checks that every one fits this game, then with what that gave, which writes them.
fn walk(game: &Path, from: &Path, files: Option<&BTreeMap<String, PathBuf>>) -> R<BTreeMap<String, PathBuf>> {
    let write = files.is_some();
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
    let tl = tl_dir(game, LANGUAGE);
    let [pictures, list] = lists(game).map(|l| key(&l));
    // Ren'Py files of Kidoku's own here, which a translation may replace
    let mine: HashSet<String> = added(game).iter().map(|p| key(p)).collect();
    let mut found = BTreeMap::new();
    let count = pack.u32()?;
    if count > MOST_FILES {
        return Err(DAMAGED.into());
    }
    for _ in 0..count {
        let kind = pack.u8()?;
        if kind > MARKED {
            return Err("The translation file is damaged, or from a newer Kidoku.".into());
        }
        // Remove translation takes these out by their kind, so the wrong kind would stay for good
        if (kind == ADDED) != (here == RENPY) {
            return Err(DAMAGED.into());
        }
        let rel = pack.text()?;
        let p = place(game, &rel, kind)?;
        let name = key(&p);
        match kind {
            CHANGED => {
                let (base_len, base_sum, new_len, new_sum) = (pack.u64()?, pack.u64()? as u32, pack.u64()?, pack.u64()? as u32);
                let other = || format!("{rel}: this game's copy isn't the one the translation was made from. It may be another version of the game.");
                if ours(&p).exists() {
                    return Err(other()); // a file Kidoku added has no original to go back to
                }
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
                    if pack.apply(base, new_len, out)? != new_sum {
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
            _ => {
                let (len, sum) = (pack.u64()?, pack.u32()?);
                if name == pictures && len > LONGEST_LIST {
                    return Err(DAMAGED.into());
                }
                let mut fill = |out: &mut dyn Write| -> R<()> {
                    let mut c = Crc::new();
                    pack.copy(len, out, &mut c)?;
                    if c.sum() == sum { Ok(()) } else { Err(DAMAGED.into()) }
                };
                if name == list {
                    // `write_list` makes our own: this one could name the game's files, for Remove translation to delete
                    fill(&mut io::sink())?;
                    continue;
                }
                let replaceable = if kind == MARKED { ours(&p).exists() && !updated(&p) } else { name == pictures || is_ours(&tl, &p) || mine.contains(&name) };
                if !write && p.exists() && !replaceable {
                    return Err(format!("{rel}: the game has a file of its own there, which this translation would replace."));
                }
                let err = |e: io::Error| format!("{rel}: {e}");
                match files {
                    None => fill(&mut io::sink())?,
                    Some(files) => {
                        p.parent().map(fs::create_dir_all).transpose().map_err(err)?;
                        if kind == MARKED {
                            add_with(&p, &stamp_text(len, sum), &mut fill)?;
                        } else if name == pictures {
                            let mut text = Vec::new();
                            fill(&mut text)?;
                            let brought = |l: &&str| stays_inside(l) && files.contains_key(&key(&tl.join(l)));
                            let kept: String = String::from_utf8_lossy(&text).lines().filter(brought).map(|l| format!("{l}\n")).collect();
                            write_whole(&p, kept.as_bytes()).map_err(err)?;
                        } else {
                            write_by(&p, &mut fill)?;
                        }
                    }
                }
            }
        }
        if found.insert(name, p).is_some() {
            return Err(DAMAGED.into()); // one file twice: only the last would be there, and neither was checked against it
        }
    }
    Ok(found)
}

/// Lists the files a Ren'Py translation brings, for Remove translation. Its scripts are known by name.
fn write_list(game: &Path, files: &BTreeMap<String, PathBuf>) -> R<()> {
    let (tl, [_, list]) = (tl_dir(game, LANGUAGE), lists(game));
    let names = files.values().filter(|p| !is_ours(&tl, p)).filter_map(|p| p.strip_prefix(&tl).ok());
    let text: String = names.map(|p| format!("{}\n", p.to_string_lossy().replace('\\', "/"))).collect();
    fs::create_dir_all(&tl).and_then(|_| write_whole(&list, text.as_bytes())).map_err(|e| format!("{}: {e}", list.display()))
}

/// Installs the translation at `from` into the game, after checking it fits every file first.
/// Returns a line to show.
pub fn install(game: &Path, from: &Path) -> R<String> {
    let files = walk(game, from, None)?;
    if detect(game) == RENPY {
        // Ren'Py loads every script in the folder, so one left from the translation before says its lines twice
        let [pictures, list] = lists(game);
        for p in added(game).into_iter().chain([pictures]).filter(|p| key(p) != key(&list) && !files.contains_key(&key(p)) && p.is_file()) {
            fs::remove_file(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        }
        // before the files, so that Remove translation finds them if this is cut short
        write_list(game, &files)?;
    }
    walk(game, from, Some(&files))?;
    Ok(format!("Installed the shared translation: {}. Remove translation takes it out again.", count(files.len())))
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
        let patch = to.join("data").join("english.pak");
        fs::write(&patch, b"the game's new patch").unwrap();
        assert!(install(&to, &pack).unwrap_err().contains("a file of its own"));
        assert!(export(&to, &to.join("again.kidoku")).unwrap_err().contains("game update"));
        assert_eq!(fs::read(&patch).unwrap(), b"the game's new patch");

        // changes to a file Kidoku added itself: there's no original to go back to
        let own = game("own", b"our archive");
        fs::write(ours(&own.join("data").join("arc.bin")), "").unwrap();
        assert!(install(&own, &pack).is_err());
        assert!(!backup(&own.join("data").join("arc.bin")).exists());
        let _ = fs::remove_dir_all(own);

        let mut other = original.clone();
        other[200_000] ^= 1;
        let elsewhere = game("other", &other);
        assert!(install(&elsewhere, &pack).unwrap_err().contains("another version"));
        assert_eq!(fs::read(elsewhere.join("data").join("arc.bin")).unwrap(), other, "nothing written");
        assert!(!elsewhere.join("data").join("english.pak").exists());

        fs::write(from.join("data").join("arc.bin"), b"a game update").unwrap();
        let good = fs::read(&pack).unwrap();
        assert!(export(&from, &pack).unwrap_err().contains("game update"));
        assert_eq!(fs::read(&pack).unwrap(), good, "the last good file stays");
        for d in [from, to, elsewhere] {
            let _ = fs::remove_dir_all(d);
        }
    }

    #[test]
    fn steps_that_come_to_more_or_less_than_they_said_are_refused() {
        let copy = [&[COPY][..], &0u64.to_le_bytes(), &4u64.to_le_bytes()].concat();
        let steps = [&copy[..], &copy, &[END]].concat();
        for (len, fits) in [(8, true), (7, false), (9, false), (0, false)] {
            let mut z = ZlibEncoder::new(Vec::new(), Compression::default());
            z.write_all(&steps).unwrap();
            let z = z.finish().unwrap();
            let mut got = Vec::new();
            assert_eq!(Pack(ZlibDecoder::new(BufReader::new(&z[..]))).apply(b"base", len, &mut got).is_ok(), fits, "{len}");
            assert!(got.len() as u64 <= len, "stops before it writes too much");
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
            assert_eq!(pack.apply(old, new.len() as u64, &mut got).unwrap(), crc(&new));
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
        let left = tl_dir(&to, LANGUAGE).join("vntl_before.rpy");
        fs::write(&left, "").unwrap();
        install(&to, &pack).unwrap();
        assert!(!left.exists(), "a script of the translation before would say its lines twice");
        assert_eq!(added(&to).len(), 3);

        let official = renpy("renpy-official");
        fs::create_dir_all(tl_dir(&official, LANGUAGE).join("gui")).unwrap();
        fs::write(tl_dir(&official, LANGUAGE).join("gui").join("a.png"), b"the game's own").unwrap();
        assert!(install(&official, &pack).unwrap_err().contains("of its own"));
        assert_eq!(fs::read(tl_dir(&official, LANGUAGE).join("gui").join("a.png")).unwrap(), b"the game's own");

        // lists that name what isn't the translation's, which Remove translation would delete
        let own = tl_dir(&to, LANGUAGE).join("script.rpy");
        fs::write(&own, b"the game's own").unwrap();
        fs::write(tl.join("vntl_files.txt"), "gui/a.png\nscript.rpy\n").unwrap();
        fs::create_dir_all(from.join("vntl_work")).unwrap();
        fs::write(from.join("vntl_work").join("image_files.txt"), "gui/a.png\nscript.rpy\n").unwrap();
        export(&from, &pack).unwrap();
        install(&to, &pack).unwrap();
        assert_eq!(added(&to).len(), 3);
        assert!(!added(&to).contains(&own));
        assert_eq!(fs::read_to_string(&lists(&to)[0]).unwrap(), "gui/a.png\n");
        fs::write(tl.join("vntl_files.txt"), "gui/a.png\n../../../data\nC:/x.txt\n/x.txt\nx:y\nx. \n\n").unwrap();
        assert_eq!(listed(&tl, &tl.join("vntl_files.txt")), [tl.join("gui/a.png")]);
        for d in [from, to, official] {
            let _ = fs::remove_dir_all(d);
        }
    }

    /// A translation as `export` would never write it: each file with its kind, name and contents.
    fn crafted(game: &Path, files: &[(u8, &str, &[u8])]) -> PathBuf {
        let pack = game.join("crafted.kidoku");
        let mut z = ZlibEncoder::new(fs::File::create(&pack).unwrap(), Compression::default());
        z.write_all(MAGIC).unwrap();
        put_str(&mut z, detect(game)).unwrap();
        z.write_all(&(files.len() as u32).to_le_bytes()).unwrap();
        for (kind, rel, bytes) in files {
            z.write_all(&[*kind]).unwrap();
            put_str(&mut z, rel).unwrap();
            z.write_all(&(bytes.len() as u64).to_le_bytes()).unwrap();
            z.write_all(&crc(bytes).to_le_bytes()).unwrap();
            z.write_all(bytes).unwrap();
        }
        z.finish().unwrap();
        pack
    }

    #[test]
    fn a_crafted_translation_never_gets_at_the_games_own_files() {
        let dir = folder("crafted");
        let tl = tl_dir(&dir, LANGUAGE);
        fs::create_dir_all(dir.join("renpy")).unwrap();
        fs::create_dir_all(dir.join("vntl_work")).unwrap();
        fs::create_dir_all(&tl).unwrap();
        let (progress, own) = (dir.join("vntl_work").join("cache_english.json"), tl.join("script.rpy"));
        fs::write(&progress, "{}").unwrap();
        fs::write(&own, "the game's own").unwrap();
        let names_it = b"script.rpy\n".as_slice();
        let too_long = vec![0; LONGEST_LIST as usize + 1];
        let refused: [&[(u8, &str, &[u8])]; 14] = [
            &[(ADDED, "vntl_work/cache_english.json", b"x")],
            &[(ADDED, "game/tl/other/x.rpy", b"x")],
            &[(ADDED, "game/tl/english/SCRIPT.RPY", b"x")],
            // other spellings of a file: one that ends in a dot, one with a line break, the same twice
            &[(ADDED, "game/tl/english/vntl_files.txt.", names_it)],
            &[(ADDED, "game/tl/english/a\nscript.rpy", b"x")],
            &[(ADDED, "game/tl/english/vntl_x.rpy", b"x"), (ADDED, "game/tl/english/VNTL_X.RPY", b"y")],
            // the short name of the list, a device, the folder itself
            &[(ADDED, "game/tl/english/VNTL_F~1.TXT", names_it), (ADDED, "game/tl/english/b.rpy", b"x")],
            &[(ADDED, "game/tl/english/NUL.rpy", b"x")],
            &[(ADDED, "game/tl/english", b"x")],
            &[(ADDED, "game/tl/english/", b"x")],
            &[(ADDED, "game/tl/english/b.rpy", b"x"), (ADDED, "vntl_work/image_files.txt", &too_long)],
            // kinds Remove translation doesn't look for on Ren'Py
            &[(MARKED, "game/tl/english/vntl_files.txt", names_it)],
            &[(MARKED, "game/x.rpy", b"x")],
            &[(CHANGED, "game/x.rpy", b"x")],
        ];
        for files in refused {
            assert!(install(&dir, &crafted(&dir, files)).is_err(), "{:?}", files.iter().map(|f| f.1).collect::<Vec<_>>());
        }
        assert_eq!(added(&dir), Vec::<PathBuf>::new(), "nothing written");
        let taken: [&[(u8, &str, &[u8])]; 3] = [
            &[(ADDED, "game/tl/english/vntl_files.txt", names_it)],
            &[(ADDED, "game/tl/english/VNTL_FILES.TXT", names_it), (ADDED, "game/tl/english/vntl_files.txt", names_it)],
            &[(ADDED, "game/tl/english/VNTL_FILES.TXT", names_it), (ADDED, "game/tl/english/b.rpy", b"x")],
        ];
        for files in taken {
            install(&dir, &crafted(&dir, files)).unwrap();
            assert!(!added(&dir).contains(&own), "{files:?}");
        }
        assert!(added(&dir).contains(&tl.join("b.rpy")), "a file no list names is still taken out");
        assert_eq!((fs::read(&progress).unwrap(), fs::read(&own).unwrap()), (b"{}".to_vec(), b"the game's own".to_vec()));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn an_install_cut_short_is_found_again_and_can_be_repeated() {
        let dir = folder("cut-short");
        let tl = tl_dir(&dir, LANGUAGE);
        fs::create_dir_all(dir.join("renpy")).unwrap();
        fs::create_dir_all(tl.join("vntl_z.rpy")).unwrap(); // a folder there: this one can't be written
        let pack = crafted(&dir, &[(ADDED, "game/tl/english/gui/a.png", b"x"), (ADDED, "game/tl/english/vntl_z.rpy", b"x")]);
        assert!(install(&dir, &pack).is_err());
        assert!(added(&dir).contains(&tl.join("gui/a.png")));
        fs::remove_dir(tl.join("vntl_z.rpy")).unwrap();
        // the same picture under other capitals is that picture, not one left over
        let pack = crafted(&dir, &[(ADDED, "game/tl/english/gui/A.PNG", b"y"), (ADDED, "game/tl/english/vntl_z.rpy", b"x")]);
        install(&dir, &pack).unwrap();
        assert_eq!(fs::read(tl.join("gui/a.png")).unwrap(), b"y");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_file_named_outside_the_game_or_over_a_backup_is_refused() {
        let dir = folder("paths");
        for rel in ["../x", "data/arc.bin.vntl-orig", "/abs", "C:/x", "data/arc.bin.VNTL-ORIG", "data/arc.bin.vntl-orig. ", "data/arc.bin::$DATA", "data/arc.bin.vntl-orig.old-1", "data/ARCBIN~1.VNT", "VNTL_W~1/characters.txt", "data/x.tmp/", "data/x.tmp/.", "data//x", "COM1", "data/nul .txt"] {
            assert!(place(&dir, rel, MARKED).is_err(), "{rel}");
        }
        assert!(place(&dir, "data/x.png", ADDED).is_err(), "Kidoku's own folders only");
        assert!(place(&dir, "VNTL_work/characters.txt", MARKED).is_err(), "and those only for its own");
        assert!(place(&dir, "vntl_workshop/a.bin", MARKED).is_ok());
        assert!(place(&dir, "data/console~x.pak", MARKED).is_ok());
        assert!(place(&dir, "game/tl/english/vntl_a.rpy", ADDED).is_ok());
        let _ = fs::remove_dir_all(dir);
    }
}
