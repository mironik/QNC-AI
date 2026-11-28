//! The intra strip of a clip (user 2026-11-28: "taj intraklip bi služio kao remote kontroler za
//! player"). Every picture of the original is decoded once and kept as a small JPEG at the size
//! SigLIP looks at (`SIZE`), in one file (`intra.jpgs`) with its index (`intra.idx`: for every
//! frame its place and length, little-endian u64 and u32). A picture is read by its frame at once,
//! with no decoder: the zoom, the pictures of a cut, a mark being dragged and the filmstrip take
//! theirs from it, the player plays as before. It is made under names of its own and renamed once
//! whole, so a strip half made is never read. It reads the original only and writes in the folder
//! given.

use std::{
    fs,
    io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
};

pub const MODULE_ID: &str = "qnc.module.intra-strip";

/// The size of every picture: the size SigLIP looks at (`qnc-shot-analysis` `LOOK_SIZE`).
pub const SIZE: [u32; 2] = [384, 216];
/// The file of the pictures and the file of their index, in the clip's folder.
pub const PICTURES: &str = "intra.jpgs";
pub const INDEX: &str = "intra.idx";
/// What one frame takes in the index: its place (u64) and its length (u32).
const ENTRY: usize = 12;

/// The folder of a clip's intra strip in the folder `root` (the project's filmstrip folder).
pub fn folder(root: &Path, clip_id: &str) -> PathBuf {
    root.join(clip_id)
}

/// Whether the clip's intra strip is there, whole.
pub fn ready(root: &Path, clip_id: &str) -> bool {
    let dir = folder(root, clip_id);
    dir.join(PICTURES).is_file() && dir.join(INDEX).is_file()
}

/// Makes the intra strip of the original `source` with `ffmpeg` in `folder(root, clip_id)`: every
/// picture as it is in the original (none dropped or repeated), on `threads` threads, below the
/// player (background priority); `cancel` stops it and leaves nothing. Gives how many pictures.
pub fn make(ffmpeg: &Path, source: &Path, root: &Path, clip_id: &str, threads: usize, cancel: &AtomicBool) -> Result<usize, String> {
    let [width, height] = SIZE;
    let mut command = Command::new(ffmpeg);
    command
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-threads", &threads.max(1).to_string(), "-i"])
        .arg(source)
        .args(["-an", "-fps_mode", "passthrough", "-vf", &format!("scale={width}:{height}:flags=bilinear,format=yuvj420p")])
        .args(["-c:v", "mjpeg", "-q:v", "5", "-f", "image2pipe", "-"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // No window, below normal: as the filmstrip's decoders.
        command.creation_flags(0x0800_0000 | 0x0000_4000);
    }
    let mut child = command.spawn().map_err(|error| format!("intra strip ffmpeg start: {error}"))?;
    let stdout = child.stdout.take().ok_or("intra strip: no output")?;
    let written = write_from(stdout, root, clip_id, cancel);
    if written.is_err() || cancel.load(Ordering::Acquire) {
        let _ = child.kill();
    }
    let status = child.wait().map_err(|error| error.to_string())?;
    let count = written?;
    if !status.success() {
        discard(root, clip_id);
        return Err("intra strip: ffmpeg failed".into());
    }
    Ok(count)
}

/// The JPEGs of an MJPEG stream written as the clip's intra strip: under names of its own while it
/// is written, renamed once whole; cancelled or failed, nothing is left.
pub fn write_from(stream: impl Read, root: &Path, clip_id: &str, cancel: &AtomicBool) -> Result<usize, String> {
    let dir = folder(root, clip_id);
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    let (pictures_part, index_part) = (dir.join(format!("{PICTURES}.part")), dir.join(format!("{INDEX}.part")));
    let result = (|| -> Result<usize, String> {
        let mut pictures = BufWriter::new(fs::File::create(&pictures_part).map_err(|e| e.to_string())?);
        let mut index = BufWriter::new(fs::File::create(&index_part).map_err(|e| e.to_string())?);
        let (mut offset, mut count) = (0u64, 0usize);
        let mut jpeg: Vec<u8> = Vec::with_capacity(16 * 1024);
        let (mut inside, mut previous) = (false, 0u8);
        let mut reader = BufReader::with_capacity(1 << 20, stream);
        let mut buffer = vec![0u8; 1 << 16];
        loop {
            if cancel.load(Ordering::Acquire) {
                return Err("intra strip cancelled".into());
            }
            let read = reader.read(&mut buffer).map_err(|e| e.to_string())?;
            if read == 0 {
                break;
            }
            for &byte in &buffer[..read] {
                if !inside {
                    // A picture starts at FF D8.
                    if previous == 0xFF && byte == 0xD8 {
                        inside = true;
                        jpeg.clear();
                        jpeg.extend_from_slice(&[0xFF, 0xD8]);
                    }
                } else {
                    jpeg.push(byte);
                    // It ends at FF D9: inside a picture an FF is followed by 00 or a marker.
                    if previous == 0xFF && byte == 0xD9 {
                        pictures.write_all(&jpeg).map_err(|e| e.to_string())?;
                        index.write_all(&offset.to_le_bytes()).map_err(|e| e.to_string())?;
                        index.write_all(&(jpeg.len() as u32).to_le_bytes()).map_err(|e| e.to_string())?;
                        offset += jpeg.len() as u64;
                        count += 1;
                        inside = false;
                    }
                }
                previous = byte;
            }
        }
        pictures.flush().map_err(|e| e.to_string())?;
        index.flush().map_err(|e| e.to_string())?;
        if count == 0 {
            return Err("intra strip: no picture".into());
        }
        Ok(count)
    })();
    match result {
        Ok(count) => {
            fs::rename(&pictures_part, dir.join(PICTURES)).map_err(|e| e.to_string())?;
            fs::rename(&index_part, dir.join(INDEX)).map_err(|e| e.to_string())?;
            Ok(count)
        }
        Err(error) => {
            let _ = fs::remove_file(&pictures_part);
            let _ = fs::remove_file(&index_part);
            Err(error)
        }
    }
}

/// The clip's intra strip let go (made again later).
pub fn discard(root: &Path, clip_id: &str) {
    let dir = folder(root, clip_id);
    let _ = fs::remove_file(dir.join(PICTURES));
    let _ = fs::remove_file(dir.join(INDEX));
}

/// An intra strip opened for reading: its pictures by frame.
pub struct IntraStrip {
    pictures: fs::File,
    index: Vec<u8>,
}

impl IntraStrip {
    /// The clip's intra strip when it is there, whole.
    pub fn open(root: &Path, clip_id: &str) -> Option<Self> {
        let dir = folder(root, clip_id);
        let index = fs::read(dir.join(INDEX)).ok().filter(|index| !index.is_empty() && index.len() % ENTRY == 0)?;
        let pictures = fs::File::open(dir.join(PICTURES)).ok()?;
        Some(Self { pictures, index })
    }

    /// How many pictures (frames) it has.
    pub fn frames(&self) -> usize {
        self.index.len() / ENTRY
    }

    /// The JPEG of frame `frame` (counted from the clip's first picture); `None` past its end.
    pub fn picture(&mut self, frame: u64) -> Option<Vec<u8>> {
        let at = usize::try_from(frame).ok()?.checked_mul(ENTRY)?;
        let entry = self.index.get(at..at + ENTRY)?;
        let offset = u64::from_le_bytes(entry[..8].try_into().ok()?);
        let len = u32::from_le_bytes(entry[8..].try_into().ok()?) as usize;
        let mut jpeg = vec![0u8; len];
        self.pictures.seek(SeekFrom::Start(offset)).ok()?;
        self.pictures.read_exact(&mut jpeg).ok()?;
        Some(jpeg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jpeg(shade: u8) -> Vec<u8> {
        let mut bytes = Vec::new();
        image::RgbImage::from_pixel(SIZE[0], SIZE[1], image::Rgb([shade, shade, shade])).write_with_encoder(image::codecs::jpeg::JpegEncoder::new(&mut bytes)).unwrap();
        bytes
    }

    /// The pictures of an MJPEG stream are kept in order and each is read again by its frame.
    #[test]
    fn every_picture_is_read_again_by_its_frame() {
        let dir = tempfile::tempdir().unwrap();
        let pictures: Vec<Vec<u8>> = (0..5).map(|n| jpeg(n * 50)).collect();
        let stream: Vec<u8> = pictures.concat();
        assert!(!ready(dir.path(), "c"));
        assert_eq!(write_from(stream.as_slice(), dir.path(), "c", &AtomicBool::new(false)).unwrap(), 5);
        assert!(ready(dir.path(), "c"));
        let mut strip = IntraStrip::open(dir.path(), "c").unwrap();
        assert_eq!(strip.frames(), 5);
        for (frame, picture) in pictures.iter().enumerate() {
            assert_eq!(strip.picture(frame as u64).as_ref(), Some(picture));
        }
        assert_eq!(strip.picture(5), None, "past its end");
    }

    /// A strip cancelled or without a picture leaves nothing, and a strip half written is never read.
    #[test]
    fn a_strip_cancelled_or_empty_leaves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let stream = jpeg(10);
        assert!(write_from(stream.as_slice(), dir.path(), "c", &AtomicBool::new(true)).is_err());
        assert!(!ready(dir.path(), "c") && IntraStrip::open(dir.path(), "c").is_none());
        assert!(write_from(&b"no pictures"[..], dir.path(), "c", &AtomicBool::new(false)).is_err());
        assert!(!folder(dir.path(), "c").join(format!("{PICTURES}.part")).exists(), "no part left");
    }
}
