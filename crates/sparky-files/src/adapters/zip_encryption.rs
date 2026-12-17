use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

const END_MARK: [u8; 4] = *b"PK\x05\x06";
const END_SIZE: usize = 22;
const LONGEST_COMMENT: u64 = 0xffff;
const DIRECTORY_SIZE: usize = 12;
const ENTRY_MARK: [u8; 4] = *b"PK\x01\x02";
const ENTRY_SIZE: usize = 46;
const ENTRY_FLAGS: usize = 8;
const ENTRY_LENGTHS: [usize; 3] = [28, 30, 32];
const ENCRYPTED: u16 = 1;

pub(super) fn encrypted(archive: &Path) -> io::Result<bool> {
    let directory = directory(&mut File::open(archive)?)?;
    Ok(directory.is_some_and(|directory| has_encrypted_entry(&directory)))
}

fn directory(file: &mut File) -> io::Result<Option<Vec<u8>>> {
    let length = file.metadata()?.len();
    let tail_start = length.saturating_sub(END_SIZE as u64 + LONGEST_COMMENT);
    file.seek(SeekFrom::Start(tail_start))?;
    let mut tail = Vec::new();
    file.read_to_end(&mut tail)?;
    let Some(end) = tail
        .windows(END_SIZE)
        .rposition(|end| end.starts_with(&END_MARK))
    else {
        return Ok(None);
    };
    let Some(size) = long(&tail[end..], DIRECTORY_SIZE) else {
        return Ok(None);
    };
    let Some(start) = (tail_start + end as u64).checked_sub(u64::from(size)) else {
        return Ok(None);
    };
    file.seek(SeekFrom::Start(start))?;
    let mut directory = Vec::new();
    file.take(u64::from(size)).read_to_end(&mut directory)?;
    Ok(Some(directory))
}

fn has_encrypted_entry(mut directory: &[u8]) -> bool {
    while directory.starts_with(&ENTRY_MARK) {
        if short(directory, ENTRY_FLAGS).is_some_and(|flags| flags & ENCRYPTED != 0) {
            return true;
        }
        let Some(rest) = after_entry(directory) else {
            return false;
        };
        directory = rest;
    }
    false
}

fn after_entry(directory: &[u8]) -> Option<&[u8]> {
    let mut size = ENTRY_SIZE;
    for length in ENTRY_LENGTHS {
        size += usize::from(short(directory, length)?);
    }
    directory.get(size..)
}

fn short(bytes: &[u8], at: usize) -> Option<u16> {
    let bytes = bytes.get(at..at + 2)?;
    Some(u16::from_le_bytes(bytes.try_into().ok()?))
}

fn long(bytes: &[u8], at: usize) -> Option<u32> {
    let bytes = bytes.get(at..at + 4)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}
