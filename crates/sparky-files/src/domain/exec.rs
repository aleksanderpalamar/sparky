use std::ffi::OsString;
use std::path::Path;

const ICON_FLAG: &str = "--icon";

pub struct Fields<'a> {
    pub path: &'a Path,
    pub uri: &'a str,
    pub name: &'a str,
    pub icon: Option<&'a str>,
    pub location: &'a Path,
}

pub fn arguments(exec: &str, fields: &Fields<'_>) -> Option<Vec<OsString>> {
    let words = words(&unescaped(exec))?;
    let mut given = false;
    let mut arguments: Vec<OsString> = Vec::with_capacity(words.len() + 1);
    for word in &words {
        if word == "%i" {
            arguments.extend(icon(fields));
            continue;
        }
        let (argument, filled) = expanded(word, fields);
        given |= filled;
        if !argument.is_empty() || word.is_empty() {
            arguments.push(argument);
        }
    }
    if arguments.is_empty() {
        return None;
    }
    if !given {
        arguments.push(fields.path.into());
    }
    Some(arguments)
}

fn icon(fields: &Fields<'_>) -> impl Iterator<Item = OsString> {
    fields
        .icon
        .into_iter()
        .flat_map(|icon| [ICON_FLAG.into(), icon.into()])
}

fn unescaped(exec: &str) -> String {
    let mut text = String::with_capacity(exec.len());
    let mut characters = exec.chars();
    while let Some(character) = characters.next() {
        if character != '\\' {
            text.push(character);
            continue;
        }
        match characters.next() {
            Some('s') => text.push(' '),
            Some('t') => text.push('\t'),
            Some('\\') | None => text.push('\\'),
            Some(other) => text.extend(['\\', other]),
        }
    }
    text
}

fn words(exec: &str) -> Option<Vec<String>> {
    let mut words = Vec::new();
    let mut current: Option<String> = None;
    let mut quoted = false;
    let mut characters = exec.chars();
    while let Some(character) = characters.next() {
        match character {
            '"' => {
                quoted = !quoted;
                current.get_or_insert_default();
            }
            '\\' => current.get_or_insert_default().extend(characters.next()),
            space if space.is_whitespace() && !quoted => words.extend(current.take()),
            other => current.get_or_insert_default().push(other),
        }
    }
    words.extend(current);
    (!quoted).then_some(words)
}

fn expanded(word: &str, fields: &Fields<'_>) -> (OsString, bool) {
    let mut argument = OsString::new();
    let mut filled = false;
    let mut characters = word.chars();
    while let Some(character) = characters.next() {
        if character != '%' {
            argument.push(character.to_string());
            continue;
        }
        match characters.next() {
            Some('f' | 'F') => {
                argument.push(fields.path);
                filled = true;
            }
            Some('u' | 'U') => {
                argument.push(fields.uri);
                filled = true;
            }
            Some('c') => argument.push(fields.name),
            Some('k') => argument.push(fields.location),
            Some('%') => argument.push("%"),
            _ => {}
        }
    }
    (argument, filled)
}
