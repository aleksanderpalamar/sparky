use std::ffi::OsString;
use std::path::Path;

pub fn arguments(exec: &str, path: &Path, uri: &str) -> Option<Vec<OsString>> {
    let words = words(&unescaped(exec))?;
    let mut given = false;
    let mut arguments: Vec<OsString> = Vec::with_capacity(words.len() + 1);
    for word in &words {
        let (argument, filled) = expanded(word, path, uri);
        given |= filled;
        if !argument.is_empty() || word.is_empty() {
            arguments.push(argument);
        }
    }
    if arguments.is_empty() {
        return None;
    }
    if !given {
        arguments.push(path.into());
    }
    Some(arguments)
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

fn expanded(word: &str, path: &Path, uri: &str) -> (OsString, bool) {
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
                argument.push(path);
                filled = true;
            }
            Some('u' | 'U') => {
                argument.push(uri);
                filled = true;
            }
            Some('%') => argument.push("%"),
            _ => {}
        }
    }
    (argument, filled)
}
