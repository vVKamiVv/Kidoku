//! vntl - translate Japanese visual novels with a local LLM.
//!
//! Ren'Py: lines are dumped by the game's own engine (no decompiling), translated through any
//! OpenAI-compatible server (Ollama by default) and written as a normal Ren'Py translation in
//! game/tl/<lang>/vntl_*.rpy. Original files are never modified; delete those vntl_* files to go
//! back to Japanese. Every other engine has its text files rewritten instead, with the originals kept
//! next to them as *.vntl-orig. Progress is cached in <game>/vntl_work, so
//! translation can be stopped and resumed.

pub mod advhd;
pub mod artemis;
pub mod avif;
pub mod bgi;
pub mod blowfish;
pub mod catsystem;
pub mod cbg;
pub mod code;
pub mod fit;
pub mod fonts;
pub mod fvp;
pub mod g00;
pub mod inpaint;
pub mod kirikiri;
pub mod lcf;
pub mod liar;
pub mod llm;
pub mod majiro;
pub mod malie;
pub mod menus;
pub mod nscripter;
pub mod ocr;
pub mod pipeline;
pub mod qlie;
pub mod reallive;
pub mod reference;
pub mod renpy;
pub mod siglus;
pub mod softpal;
pub mod rgss;
pub mod rpgmaker;
#[cfg(windows)]
pub mod setup;
pub mod share;
pub mod text;
pub mod tyrano;
pub mod unity;
#[cfg(windows)]
pub mod update;
pub mod usage;
pub mod vndb;
pub mod wolf;
pub mod xp3;
pub mod yarn;
pub mod yuris;

use std::fs;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

pub type R<T> = Result<T, String>;

/// Where the game's own copy of a file we rewrite is kept.
pub(crate) fn backup(p: &Path) -> PathBuf {
    PathBuf::from(format!("{}.vntl-orig", p.display()))
}

/// Marks `p` as a file of ours that the game never had, so Remove translation takes it away.
pub(crate) fn ours(p: &Path) -> PathBuf {
    PathBuf::from(format!("{}.vntl-new", p.display()))
}

/// Where the sum of what we last wrote to a game file is kept, to tell a game update from our work.
pub(crate) fn stamp(p: &Path) -> PathBuf {
    PathBuf::from(format!("{}.vntl-sum", p.display()))
}

fn sum(bytes: &[u8]) -> String {
    let mut crc = flate2::Crc::new();
    crc.update(bytes);
    stamp_text(bytes.len() as u64, crc.sum())
}

/// A stamp for a file of `len` bytes with this CRC-32.
pub(crate) fn stamp_text(len: u64, crc: u32) -> String {
    format!("{len} {crc}")
}

/// Whether something else replaced `p` after we wrote it: it's the game's own now, and a backup is an
/// older game's.
/// Getting the backup's own bytes back doesn't count: that is Steam's "verify" undoing our file.
/// shortcut: a backup without a stamp (made by an older build) is trusted, update or not; nothing
/// else tells such a file from our own, so this holds until that file's next write.
pub(crate) fn updated(p: &Path) -> bool {
    let Ok(stamped) = fs::read_to_string(stamp(p)) else { return false };
    let Some(now) = file_sum(p) else { return false };
    stamped != now && (ours(p).exists() || file_sum(&backup(p)).is_some_and(|b| b != now))
}

/// `sum` of a file read a piece at a time: archives can be bigger than memory.
fn file_sum(p: &Path) -> Option<String> {
    let mut r = flate2::CrcReader::new(fs::File::open(p).ok()?);
    let len = std::io::copy(&mut r, &mut std::io::sink()).ok()?;
    Some(stamp_text(len, r.crc().sum()))
}

fn changed_since(p: &Path) -> String {
    format!(
        "{}: changed since Kidoku wrote it, probably by a game update. Use Remove translation, then \
         translate again (with Start over for a Liar-soft game, whose saved lines go by position).",
        p.display()
    )
}

/// Refuses an archive that a game update replaced after `extend_file` wrote it, so that a run stops at
/// its start and not once it has translated the older game. `head` is how much of the archive's start
/// `extend_file` writes over. Reading whole archives at every start takes long, so this goes by the size
/// and the end of the game's own part, and `extend_file` still compares all of it.
pub(crate) fn refuse_replaced(p: &Path, head: usize) -> R<()> {
    let len = |p: &Path| fs::metadata(p).map(|m| m.len());
    let (Ok(now), Ok(own)) = (len(p), len(&backup(p))) else { return Ok(()) };
    let stamped = fs::read_to_string(stamp(p)).unwrap_or_default();
    // The game's own size is Steam's "verify" at work, which only undid our file.
    if now == own || stamped.split(' ').next() == Some(now.to_string().as_str()) {
        return Ok(());
    }
    // Kidoku up to 0.2.2 left no stamp here, or an older file's. An archive it wrote still holds the
    // game's bytes past its head, while an update that changes a size moves all that follows.
    const COMPARED: u64 = 16 << 20;
    if now > own && same_between(p, &backup(p), own.saturating_sub(COMPARED).max(head as u64), own).map_err(|e| format!("{}: {e}", p.display()))? {
        return Ok(());
    }
    Err(changed_since(p))
}

/// `size` bytes of `f` from `at`. The size comes from an archive's index, and a damaged one can ask for
/// more than there is memory, which would close the app.
pub(crate) fn read_part(f: &mut fs::File, at: u64, size: usize) -> std::io::Result<Vec<u8>> {
    if size > 0 && at.saturating_add(size as u64) > f.metadata()?.len() {
        return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "runs past the end of its archive, which may be damaged"));
    }
    let mut b = vec![0; size];
    f.seek(SeekFrom::Start(at))?;
    f.read_exact(&mut b)?;
    Ok(b)
}

/// Whether two files hold the same bytes from `from` up to `to`.
fn same_between(a: &Path, b: &Path, from: u64, to: u64) -> std::io::Result<bool> {
    let part = |p: &Path| {
        let mut f = fs::File::open(p)?;
        f.seek(SeekFrom::Start(from))?;
        std::io::Result::Ok(BufReader::with_capacity(1 << 20, f).take(to.saturating_sub(from)))
    };
    let (mut a, mut b) = (part(a)?, part(b)?);
    loop {
        let (x, y) = (a.fill_buf()?, b.fill_buf()?);
        let n = x.len().min(y.len());
        if n == 0 {
            return Ok(x.len() == y.len());
        }
        if x[..n] != y[..n] {
            return Ok(false);
        }
        a.consume(n);
        b.consume(n);
    }
}

/// The game's own file, also after we replaced it.
pub(crate) fn original(p: &Path) -> R<Vec<u8>> {
    if updated(p) {
        return Err(changed_since(p));
    }
    let b = backup(p);
    fs::read(if b.exists() { &b } else { p }).map_err(|e| format!("{}: {e}", p.display()))
}

/// Disc installs leave game files read-only, which stops Windows replacing or opening them.
#[allow(clippy::permissions_set_readonly_false)]
fn make_writable(p: &Path) -> std::io::Result<()> {
    match fs::metadata(p) {
        Ok(meta) if meta.permissions().readonly() => {
            let mut perms = meta.permissions();
            perms.set_readonly(false);
            fs::set_permissions(p, perms)
        }
        _ => Ok(()),
    }
}

/// `to` all at once or not at all: `fill` makes it under a temp name, which is then renamed.
fn swap_in(to: &Path, fill: impl FnOnce(&Path) -> std::io::Result<()>) -> std::io::Result<()> {
    let tmp = PathBuf::from(format!("{}.tmp", to.display()));
    let done = fill(&tmp).and_then(|_| make_writable(to)).and_then(|_| fs::rename(&tmp, to));
    if done.is_err() {
        _ = fs::remove_file(&tmp);
    }
    done
}

pub(crate) fn write_whole(to: &Path, bytes: &[u8]) -> std::io::Result<()> {
    swap_in(to, |tmp| fs::File::create(tmp).and_then(|mut f| f.write_all(bytes).and_then(|_| f.sync_all())))
}

/// Keep the game's own copy of `p` as *.vntl-orig, the first time. It appears whole or not at all:
/// restoring a copy that a full disk or a crash had cut short would ruin the game.
pub(crate) fn keep_original(p: &Path) -> std::io::Result<()> {
    if backup(p).exists() {
        return Ok(());
    }
    swap_in(&backup(p), |tmp| {
        // a copy keeps the read-only mark of a disc install, which stops it being flushed or redone
        make_writable(tmp)?;
        fs::copy(p, tmp)?;
        make_writable(tmp)?;
        fs::OpenOptions::new().write(true).open(tmp)?.sync_all()
    })
}

/// Replace a game file with `bytes`, keeping the game's own copy as *.vntl-orig the first time. An
/// interruption never leaves half of either. The stamp is gone during the swap: a missing one only
/// skips the update check, while a stale one would call our own file a game update.
pub(crate) fn replace_file(p: &Path, bytes: &[u8]) -> R<()> {
    replace_with(p, &sum(bytes), &mut |w| w.write_all(bytes).map_err(|e| format!("{}: {e}", p.display())))
}

/// `replace_file` for files too big to hold whole: `fill` writes the new contents, whose stamp is `sum`.
pub(crate) fn replace_with(p: &Path, sum: &str, fill: &mut dyn FnMut(&mut dyn Write) -> R<()>) -> R<()> {
    keep_original(p).map_err(|e| format!("{}: {e}", p.display()))?;
    write_stamped(p, sum, fill)
}

/// `replace_with` for a file the game never had. It's marked before it's written: an unmarked one
/// would look like the game's own.
pub(crate) fn add_with(p: &Path, sum: &str, fill: &mut dyn FnMut(&mut dyn Write) -> R<()>) -> R<()> {
    fs::write(ours(p), "").map_err(|e| format!("{}: {e}", p.display()))?;
    let done = write_stamped(p, sum, fill);
    if done.is_err() && !p.exists() {
        _ = fs::remove_file(ours(p)); // or a file a game update puts here would pass for ours
    }
    done
}

fn write_stamped(p: &Path, sum: &str, fill: &mut dyn FnMut(&mut dyn Write) -> R<()>) -> R<()> {
    let before = fs::read(stamp(p));
    drop_stamp(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let done = write_by(p, fill);
    // a write that failed, as over a file the game holds open, left what the old stamp is about
    if let Some(now) = if done.is_ok() { Some(sum.as_bytes().to_vec()) } else { before.ok() } {
        _ = write_whole(&stamp(p), &now);
    }
    done
}

fn drop_stamp(p: &Path) -> std::io::Result<()> {
    if stamp(p).exists() { fs::remove_file(stamp(p)) } else { Ok(()) }
}

/// `write_whole` for contents too big to hold: `fill` writes them.
pub(crate) fn write_by(to: &Path, fill: &mut dyn FnMut(&mut dyn Write) -> R<()>) -> R<()> {
    let mut failed = None;
    let done = swap_in(to, |tmp| {
        let mut w = std::io::BufWriter::new(fs::File::create(tmp)?);
        if let Err(e) = fill(&mut w) {
            failed = Some(e);
            return Err(std::io::Error::other("stopped"));
        }
        w.into_inner().map_err(|e| e.into_error())?.sync_all()
    });
    done.map_err(|e| failed.unwrap_or_else(|| format!("{}: {e}", to.display())))
}

/// For archives too big to read whole: `new_head` over the start of the file and `tail` on the end
/// of it, with the game's own file (`len` bytes, starting with `old_head`) as the base, so a second
/// run starts from the original. The head goes last: a run cut short leaves a game that still plays.
pub(crate) fn extend_file(p: &Path, len: u64, old_head: &[u8], new_head: &[u8], tail: &[u8]) -> R<()> {
    let err = |e: std::io::Error| format!("{}: {e}", p.display());
    // Kidoku up to 0.2.2 left no stamp here, or an older file's, but it never touched what's between the
    // head and the end, which an update builds anew.
    // `len` can be past the game's own end, where an archive's next part has to start on a round number.
    let own_end = fs::metadata(backup(p)).map_or(len, |m| m.len().min(len));
    let unsure = !stamp(p).exists() || updated(p);
    if backup(p).exists() && unsure && !same_between(p, &backup(p), old_head.len() as u64, own_end).map_err(err)? {
        write_whole(&stamp(p), b"replaced").map_err(err)?; // so Remove translation keeps the new file
        return Err(changed_since(p));
    }
    keep_original(p).map_err(err)?;
    make_writable(p).map_err(err)?;
    let mut f = fs::OpenOptions::new().write(true).open(p).map_err(err)?;
    drop_stamp(p).map_err(err)?; // only now: a game that holds the file open leaves it as it was
    f.write_all(old_head).map_err(err)?;
    f.set_len(len).map_err(err)?;
    f.seek(SeekFrom::Start(len)).map_err(err)?;
    f.write_all(tail).map_err(err)?;
    f.sync_all().map_err(err)?;
    f.seek(SeekFrom::Start(0)).map_err(err)?;
    f.write_all(new_head).map_err(err)?;
    f.sync_all().map_err(err)?;
    drop(f);
    if let Some(sum) = file_sum(p) {
        _ = write_whole(&stamp(p), sum.as_bytes());
    }
    Ok(())
}

/// Where the app keeps its own files: what it downloads, the settings and the label memory.
pub(crate) fn app_folder(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("VN Translator").join(name)
}

/// Whether `files`, as `(file, address, exact size)`, are all in `folder`.
pub(crate) fn have_files(folder: &Path, files: &[(String, String, u64)]) -> bool {
    files.iter().all(|(file, _, size)| fs::metadata(folder.join(file)).is_ok_and(|m| m.len() == *size))
}

/// Download `files`, calling `progress` with bytes done and the total. A file only takes its name
/// once all of it has arrived.
pub(crate) fn download_files(folder: &Path, files: &[(String, String, u64)], progress: &dyn Fn(u64, u64)) -> R<()> {
    let total = files.iter().map(|f| f.2).sum();
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let mut done = 0;
    for (file, url, size) in files {
        let path = folder.join(file);
        if fs::metadata(&path).is_ok_and(|m| m.len() == *size) {
            done += size;
            continue;
        }
        let part = path.with_extension("part");
        let mut resp = ureq::get(url).call().map_err(|e| format!("{file}: {e}"))?;
        let mut body = resp.body_mut().with_config().limit(size + 1).reader();
        let mut out = fs::File::create(&part).map_err(|e| format!("{}: {e}", part.display()))?;
        let (mut buf, mut got) = (vec![0; 1 << 16], 0);
        loop {
            let n = body.read(&mut buf).map_err(|e| format!("{file}: {e}"))?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n]).map_err(|e| format!("{}: {e}", part.display()))?;
            got += n as u64;
            progress(done + got, total);
        }
        drop(out);
        if got != *size {
            let _ = fs::remove_file(&part);
            return Err(format!("{file}: the download stopped at {got} of {size} bytes"));
        }
        fs::rename(&part, &path).map_err(|e| format!("{}: {e}", path.display()))?;
        done += size;
    }
    Ok(())
}

/// The 32-bit number at `p`, in the little-endian order of every engine's files.
pub(crate) fn word(b: &[u8], p: usize) -> usize {
    u32::from_le_bytes(b[p..p + 4].try_into().unwrap()) as usize
}

pub(crate) fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    for p in fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) {
        if p.is_dir() {
            files_under(&p, out)
        } else {
            out.push(p)
        }
    }
}

/// Our backups (*.vntl-orig), and marks of files we added, anywhere in the game folder.
pub fn backups(game: &Path) -> Vec<PathBuf> {
    let mut all = Vec::new();
    files_under(game, &mut all);
    all.retain(|p| p.to_string_lossy().ends_with(".vntl-orig") || p.to_string_lossy().ends_with(".vntl-new"));
    all
}

/// Put the game's original files back. Returns how many were restored, and how many stayed because a
/// game update changed them; their older originals move to *.vntl-orig.old-N, never deleted.
pub fn restore(game: &Path) -> R<(usize, usize)> {
    let (mut restored, mut kept) = (0, 0);
    for b in backups(game) {
        let name = b.to_string_lossy();
        if let Some(added) = name.strip_suffix(".vntl-new") {
            let p = Path::new(added);
            if updated(p) {
                kept += 1;
            } else {
                // a game that's running holds its files: the mark stays, so the next try finds this one
                match fs::remove_file(p) {
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("{added}: {e}")),
                    _ => restored += 1,
                }
            }
            // the stamp last: a mark without one is taken for an older Kidoku's, and its file for ours
            fs::remove_file(&b).map_err(|e| format!("{name}: {e}"))?;
            _ = fs::remove_file(stamp(p));
            continue;
        }
        let p = Path::new(name.strip_suffix(".vntl-orig").unwrap());
        let to = if updated(p) {
            kept += 1;
            (1..).map(|n| PathBuf::from(format!("{name}.old-{n}"))).find(|o| !o.exists()).unwrap()
        } else {
            restored += 1;
            p.to_path_buf()
        };
        make_writable(&to).and_then(|_| fs::rename(&b, to)).map_err(|e| format!("{name}: {e}"))?;
        _ = fs::remove_file(stamp(p));
    }
    Ok((restored, kept))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vntl_lib_{name}_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Answers one request on this machine with `body`, and gives the address.
    pub(crate) fn serve(body: &'static [u8]) -> String {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}/file", server.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut peer, _) = server.accept().unwrap();
            let mut request = [0; 2048];
            let _ = peer.read(&mut request);
            let _ = peer.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes());
            let _ = peer.write_all(body);
        });
        at
    }

    #[test]
    fn a_download_takes_its_name_only_when_it_is_all_there() {
        let dir = temp_dir("download");
        let whole = [("a.bin".to_string(), serve(b"12345"), 5)];
        assert!(!have_files(&dir, &whole));
        download_files(&dir, &whole, &|_, _| {}).unwrap();
        assert_eq!(fs::read(dir.join("a.bin")).unwrap(), b"12345");
        assert!(have_files(&dir, &whole));
        download_files(&dir, &whole, &|_, _| {}).unwrap(); // the server has gone: nothing was fetched

        let short = [("b.bin".to_string(), serve(b"123"), 5)];
        assert!(download_files(&dir, &short, &|_, _| {}).unwrap_err().contains("stopped at 3 of 5"));
        assert!(!dir.join("b.bin").exists() && !dir.join("b.part").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_big_file_keeps_a_whole_backup_whatever_a_crash_left() {
        let dir = temp_dir("extend");
        let f = dir.join("data.xp3");
        let tmp = format!("{}.tmp", backup(&f).display());
        fs::write(&f, "head body").unwrap();
        fs::write(&tmp, "he").unwrap(); // a copy a crash cut short
        extend_file(&f, 9, b"head", b"HEAD", b"+tail").unwrap();
        assert_eq!(fs::read(&f).unwrap(), b"HEAD body+tail");
        assert_eq!(fs::read(backup(&f)).unwrap(), b"head body");
        assert!(!Path::new(&tmp).exists());
        extend_file(&f, 9, b"head", b"AGAIN", b"+more").unwrap();
        assert_eq!(fs::read(backup(&f)).unwrap(), b"head body", "only the first run keeps a copy");
        restore(&dir).unwrap();
        assert_eq!(fs::read(&f).unwrap(), b"head body");
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Replaces the archive at `p` as a game update would, and checks that `open` stops there.
    pub(crate) fn an_update_stops<T>(p: &Path, open: impl Fn() -> R<T>) {
        assert!(open().is_ok(), "our own work is no update");
        let mut new = fs::read(backup(p)).unwrap();
        new.iter_mut().for_each(|b| *b ^= 1);
        new.extend(b"a longer archive");
        fs::write(p, new).unwrap();
        assert!(open().err().unwrap().contains("game update"));
    }

    #[test]
    fn a_big_file_the_game_updated_stops_a_run_at_its_start() {
        let dir = temp_dir("extend_start");
        let f = dir.join("data.xp3");
        fs::write(&f, "head body").unwrap();
        let start = || refuse_replaced(&f, 4);
        assert_eq!(start(), Ok(()), "nothing of ours yet");
        extend_file(&f, 9, b"head", b"HEAD", b"+tail").unwrap();
        let stamped = fs::read(stamp(&f)).unwrap();
        fs::write(stamp(&f), "99 1").unwrap(); // as Kidoku 0.2.1 could leave it
        assert_eq!(start(), Ok(()), "the game's bytes are still there");
        let ours = fs::read(&f).unwrap();
        fs::remove_file(stamp(&f)).unwrap(); // as Kidoku 0.2.2 left it
        an_update_stops(&f, start);
        fs::write(&f, ours).unwrap();
        fs::write(stamp(&f), stamped).unwrap();
        an_update_stops(&f, start);
        fs::write(&f, "short").unwrap();
        assert!(start().unwrap_err().contains("game update"));
        fs::write(&f, "head body").unwrap(); // as Steam's "verify" does
        assert_eq!(start(), Ok(()));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_size_past_the_end_of_an_archive_is_refused_before_memory_is_taken() {
        let dir = temp_dir("read_part");
        fs::write(dir.join("a.arc"), "0123456789").unwrap();
        let mut f = fs::File::open(dir.join("a.arc")).unwrap();
        assert_eq!(read_part(&mut f, 7, 3).unwrap(), b"789");
        assert_eq!(read_part(&mut f, 99, 0).unwrap(), b"", "an empty file can stand anywhere");
        for (at, size) in [(7, 4), (0, usize::MAX), (u64::MAX, 1)] {
            assert!(read_part(&mut f, at, size).unwrap_err().to_string().contains("damaged"));
        }
        drop(f);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_big_file_the_game_updated_is_left_alone() {
        for stamped in [true, false] {
            let dir = temp_dir("extend_updated");
            let f = dir.join("data.xp3");
            fs::write(&f, "head body").unwrap();
            extend_file(&f, 9, b"head", b"HEAD", b"+tail").unwrap();
            assert!(!updated(&f), "our own work is no update");
            if !stamped {
                fs::remove_file(stamp(&f)).unwrap(); // as Kidoku 0.2.2 left it
                extend_file(&f, 9, b"head", b"HEAD", b"+tail").unwrap();
                fs::remove_file(stamp(&f)).unwrap();
            }
            fs::write(&f, "head of a new version").unwrap();
            assert!(extend_file(&f, 9, b"head", b"HEAD", b"+tail").unwrap_err().contains("game update"));
            assert_eq!(fs::read(&f).unwrap(), b"head of a new version");
            assert_eq!(restore(&dir), Ok((0, 1)));
            assert_eq!(fs::read(&f).unwrap(), b"head of a new version", "the older original doesn't come back over it");
            fs::remove_dir_all(&dir).unwrap();
        }
    }

    #[test]
    fn a_write_the_running_game_refuses_leaves_what_tells_an_update() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = temp_dir("refused");
        let (big, small, added) = (dir.join("data.xp3"), dir.join("a.txt"), dir.join("patch.xp3"));
        let write_all = |w: &mut dyn Write| w.write_all(b"ours").map_err(|e| e.to_string());
        let write = |p: &Path| match p {
            p if p == big => extend_file(p, 9, b"head", b"HEAD", b"+tail"),
            p if p == small => replace_file(p, b"ours"),
            p => add_with(p, &sum(b"ours"), &mut { write_all }),
        };
        fs::write(&big, "head body").unwrap();
        fs::write(&small, "theirs").unwrap();
        for p in [&big, &small, &added] {
            write(p).unwrap();
            let held = fs::OpenOptions::new().read(true).share_mode(1).open(p).unwrap();
            assert!(write(p).is_err());
            drop(held);
            fs::write(p, "a new version of it").unwrap();
        }
        assert_eq!(restore(&dir), Ok((0, 3)));
        for p in [&big, &small, &added] {
            assert_eq!(fs::read(p).unwrap(), b"a new version of it");
        }
        let never = dir.join("never.xp3");
        assert!(add_with(&never, "", &mut |_| Err("the disk is full".into())).is_err());
        assert!(!ours(&never).exists(), "a file that isn't there isn't ours");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_big_file_under_an_older_files_stamp_is_still_ours() {
        let dir = temp_dir("extend_old_stamp");
        let f = dir.join("data.xp3");
        fs::write(&f, "head body").unwrap();
        extend_file(&f, 9, b"head", b"HEAD", b"+tail").unwrap();
        fs::write(stamp(&f), sum(b"HEAD body+shared")).unwrap(); // 0.2.2, over a shared translation
        extend_file(&f, 9, b"head", b"HEAD", b"+more").unwrap();
        assert_eq!(restore(&dir), Ok((1, 0)));
        assert_eq!(fs::read(&f).unwrap(), b"head body");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_big_file_with_a_gap_before_our_part_is_no_update() {
        let dir = temp_dir("extend_gap");
        let f = dir.join("data.dat");
        fs::write(&f, "head body").unwrap();
        extend_file(&f, 16, b"head", b"HEAD", b"+tail").unwrap();
        fs::remove_file(stamp(&f)).unwrap(); // as Kidoku 0.2.2 left it
        extend_file(&f, 16, b"head", b"HEAD", b"+more").unwrap();
        assert_eq!(fs::read(&f).unwrap(), b"HEAD body\0\0\0\0\0\0\0+more");
        assert_eq!(restore(&dir), Ok((1, 0)));
        assert_eq!(fs::read(&f).unwrap(), b"head body");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_big_file_over_an_installed_translation_is_still_ours() {
        let dir = temp_dir("extend_stamped");
        let f = dir.join("data.xp3");
        fs::write(&f, "head body").unwrap();
        replace_file(&f, b"HEAD body+shared").unwrap();
        extend_file(&f, 9, b"head", b"HEAD", b"+tail").unwrap();
        assert_eq!(restore(&dir), Ok((1, 0)));
        assert_eq!(fs::read(&f).unwrap(), b"head body");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_file_an_update_put_in_place_of_ours_stays() {
        let dir = temp_dir("restore_replaced");
        let (ours_still, theirs) = (dir.join("english.pak"), dir.join("patch.pak"));
        for p in [&ours_still, &theirs] {
            add_with(p, &sum(b"English"), &mut |w| w.write_all(b"English").map_err(|e| e.to_string())).unwrap();
        }
        fs::write(&theirs, "the game's new patch").unwrap();
        assert_eq!(restore(&dir), Ok((1, 1)));
        assert!(!ours_still.exists());
        assert_eq!(fs::read(&theirs).unwrap(), b"the game's new patch");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1, "no mark or stamp stays");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_added_file_that_cant_go_keeps_its_mark() {
        let dir = temp_dir("restore_held");
        let added = dir.join("english.pak");
        fs::create_dir(&added).unwrap(); // remove_file refuses a folder, as it does a file in use
        fs::write(ours(&added), "").unwrap();
        assert!(restore(&dir).unwrap_err().contains("english.pak"));
        assert!(ours(&added).exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn read_only_game_files_can_be_replaced_and_restored() {
        let dir = temp_dir("read_only");
        let f = dir.join("rio.arc");
        fs::write(&f, "orig").unwrap();
        let mut perms = fs::metadata(&f).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&f, perms).unwrap();
        replace_file(&f, b"one").unwrap();
        assert_eq!(fs::read(&f).unwrap(), b"one");
        assert_eq!(restore(&dir), Ok((1, 0)));
        assert_eq!(fs::read(&f).unwrap(), b"orig");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_first_original_survives_rewrites_and_comes_back() {
        let dir = temp_dir("restore");
        let f = dir.join("scr.xfl");
        fs::write(&f, "orig").unwrap();
        replace_file(&f, b"one").unwrap();
        replace_file(&f, b"two").unwrap();
        assert_eq!(fs::read(backup(&f)).unwrap(), b"orig");
        assert_eq!(fs::read(&f).unwrap(), b"two");
        assert_eq!(original(&f).unwrap(), b"orig");
        assert_eq!(restore(&dir), Ok((1, 0)));
        assert_eq!(fs::read(&f).unwrap(), b"orig");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1); // no backup, stamp or temp file left
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_backup_cut_off_by_a_crash_is_not_the_original() {
        let dir = temp_dir("cut");
        let f = dir.join("scr.xfl");
        fs::write(&f, "whole file").unwrap();
        fs::write(format!("{}.tmp", backup(&f).display()), "whole").unwrap();
        assert!(backups(&dir).is_empty());
        assert_eq!(original(&f).unwrap(), b"whole file");
        replace_file(&f, b"new").unwrap();
        assert_eq!(fs::read(backup(&f)).unwrap(), b"whole file");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_failed_write_keeps_the_game_file_and_no_temp_file() {
        let dir = temp_dir("failed");
        let f = dir.join("scr.xfl");
        fs::write(&f, "orig").unwrap();
        fs::create_dir(format!("{}.tmp", backup(&f).display())).unwrap(); // the backup can't be written
        assert!(replace_file(&f, b"new").is_err());
        assert_eq!(fs::read(&f).unwrap(), b"orig");
        assert!(!backup(&f).exists());
        let occupied = dir.join("sub");
        fs::create_dir_all(occupied.join("x")).unwrap(); // the rename can't happen
        assert!(write_whole(&occupied, b"new").is_err());
        assert!(!dir.join("sub.tmp").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_game_update_stops_the_run_and_is_never_overwritten() {
        let dir = temp_dir("update");
        let f = dir.join("Map001.json");
        fs::write(&f, "v1").unwrap();
        replace_file(&f, b"v1 translated").unwrap();

        fs::write(&f, "v1").unwrap(); // Steam's verify: the game's own file again, nothing to report
        assert_eq!(original(&f).unwrap(), b"v1");
        replace_file(&f, b"v1 translated").unwrap();

        fs::write(&f, "v2").unwrap();
        assert!(original(&f).unwrap_err().contains("game update"));
        assert_eq!(restore(&dir), Ok((0, 1)));
        assert_eq!(fs::read(&f).unwrap(), b"v2");
        assert_eq!(fs::read(format!("{}.old-1", backup(&f).display())).unwrap(), b"v1");
        assert_eq!(original(&f).unwrap(), b"v2");

        replace_file(&f, b"v2 translated").unwrap();
        fs::write(&f, "v3").unwrap();
        assert_eq!(restore(&dir), Ok((0, 1)));
        assert_eq!(fs::read(format!("{}.old-1", backup(&f).display())).unwrap(), b"v1");
        assert_eq!(fs::read(format!("{}.old-2", backup(&f).display())).unwrap(), b"v2");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_backup_from_before_stamps_is_trusted() {
        let dir = temp_dir("old");
        let f = dir.join("scr.xfl");
        fs::write(&f, "translated").unwrap();
        fs::write(backup(&f), "orig").unwrap();
        assert_eq!(original(&f).unwrap(), b"orig");
        assert_eq!(restore(&dir), Ok((1, 0)));
        fs::remove_dir_all(&dir).unwrap();
    }
}
