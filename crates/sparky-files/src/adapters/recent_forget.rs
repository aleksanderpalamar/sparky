use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, Writer};

const FILE: &str = "recently-used.xbel";

pub enum Forget<'a> {
    These(&'a [PathBuf]),
    All,
}

pub fn forget(data: &Path, which: Forget<'_>) -> Result<(), String> {
    let file = data.join(FILE);
    let contents = match fs::read_to_string(&file) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.to_string()),
    };
    let kept = filtered(&contents, &which).map_err(|error| error.to_string())?;
    replace(&file, data, &kept).map_err(|error| error.to_string())
}

fn replace(file: &Path, data: &Path, contents: &[u8]) -> std::io::Result<()> {
    let permissions = fs::metadata(file)?.permissions();
    let mut staged = tempfile::NamedTempFile::new_in(data)?;
    staged.as_file().set_permissions(permissions)?;
    staged.write_all(contents)?;
    staged
        .persist(file)
        .map(|_| ())
        .map_err(|error| error.error)
}

fn filtered(contents: &str, which: &Forget<'_>) -> quick_xml::Result<Vec<u8>> {
    let mut reader = Reader::from_str(contents);
    let mut writer = Writer::new(Cursor::new(Vec::new()));
    let mut skipping = 0usize;
    loop {
        let event = reader.read_event()?;
        match (&event, skipping) {
            (Event::Eof, _) => break,
            (Event::Start(tag), 0) if dropped(tag, which) => skipping = 1,
            (Event::Empty(tag), 0) if dropped(tag, which) => {}
            (Event::Start(_), depth) if depth > 0 => skipping += 1,
            (Event::End(_), depth) if depth > 0 => skipping -= 1,
            (_, 0) => writer.write_event(event)?,
            _ => {}
        }
    }
    Ok(writer.into_inner().into_inner())
}

fn dropped(tag: &BytesStart<'_>, which: &Forget<'_>) -> bool {
    if tag.name().as_ref() != b"bookmark" {
        return false;
    }
    let Forget::These(paths) = which else {
        return true;
    };
    tag.attributes()
        .flatten()
        .filter(|attribute| attribute.key.as_ref() == b"href")
        .filter_map(|attribute| {
            let uri = attribute
                .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .ok()?
                .into_owned();
            gio::prelude::FileExt::path(&gio::File::for_uri(&uri))
        })
        .any(|path| paths.contains(&path))
}
