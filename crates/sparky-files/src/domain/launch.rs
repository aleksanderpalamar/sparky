use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::domain::archive::extractable;
use crate::domain::clip_payload::path_of;

pub const SELECT: &str = "--select";
pub const PROPERTIES: &str = "--properties";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Start {
    Folder(Option<PathBuf>),
    Select(Vec<PathBuf>),
    Properties(PathBuf),
    Extract(PathBuf),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    Folders,
    Items,
    Properties,
}

pub fn parse(args: &[String]) -> Start {
    match args {
        [flag, items @ ..] if flag == SELECT && !items.is_empty() => {
            Start::Select(items.iter().map(PathBuf::from).collect())
        }
        [flag, item, ..] if flag == PROPERTIES => Start::Properties(PathBuf::from(item)),
        [folder, ..] if !folder.starts_with("--") => Start::Folder(Some(PathBuf::from(folder))),
        _ => Start::Folder(None),
    }
}

pub fn opened(start: Start, is_file: impl Fn(&Path) -> bool) -> Start {
    match start {
        Start::Folder(Some(path)) if is_file(&path) && archive_name(&path) => Start::Extract(path),
        other => other,
    }
}

fn archive_name(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .and_then(extractable)
        .is_some()
}

pub fn windows(request: Request, uris: &[String]) -> Vec<Vec<String>> {
    let paths: Vec<PathBuf> = uris.iter().filter_map(|uri| path_of(uri)).collect();
    match request {
        Request::Folders => paths.iter().map(|path| vec![shown(path)]).collect(),
        Request::Properties => paths
            .iter()
            .map(|path| vec![PROPERTIES.to_owned(), shown(path)])
            .collect(),
        Request::Items => by_parent(&paths)
            .into_values()
            .map(|items| {
                std::iter::once(SELECT.to_owned())
                    .chain(items.iter().map(|path| shown(path)))
                    .collect()
            })
            .collect(),
    }
}

fn by_parent(paths: &[PathBuf]) -> BTreeMap<PathBuf, Vec<&PathBuf>> {
    let mut groups: BTreeMap<PathBuf, Vec<&PathBuf>> = BTreeMap::new();
    for path in paths {
        let parent = path.parent().map(PathBuf::from).unwrap_or_default();
        groups.entry(parent).or_default().push(path);
    }
    groups
}

fn shown(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{Request, Start, opened, parse, windows};

    fn textos(lista: &[&str]) -> Vec<String> {
        lista.iter().map(|texto| (*texto).to_owned()).collect()
    }

    #[test]
    fn argumentos_escolhem_pasta_selecao_ou_propriedades() {
        assert_eq!(parse(&[]), Start::Folder(None));
        assert_eq!(
            parse(&textos(&["/tmp"])),
            Start::Folder(Some(PathBuf::from("/tmp")))
        );
        assert_eq!(
            parse(&textos(&["--select", "/a/x", "/a/y"])),
            Start::Select(vec![PathBuf::from("/a/x"), PathBuf::from("/a/y")])
        );
        assert_eq!(
            parse(&textos(&["--properties", "/a/x"])),
            Start::Properties(PathBuf::from("/a/x"))
        );
        assert_eq!(parse(&textos(&["--select"])), Start::Folder(None));
        assert_eq!(parse(&textos(&["--outro"])), Start::Folder(None));
    }

    #[test]
    fn compactado_na_linha_de_comando_vira_extracao() {
        let arquivo = |_: &std::path::Path| true;
        let pasta = |_: &std::path::Path| false;
        let zip = Start::Folder(Some(PathBuf::from("/tmp/fotos.zip")));
        assert_eq!(
            opened(zip.clone(), arquivo),
            Start::Extract(PathBuf::from("/tmp/fotos.zip"))
        );
        assert_eq!(opened(zip.clone(), pasta), zip);
        let texto = Start::Folder(Some(PathBuf::from("/tmp/nota.txt")));
        assert_eq!(opened(texto.clone(), arquivo), texto);
        assert_eq!(opened(Start::Folder(None), arquivo), Start::Folder(None));
    }

    #[test]
    fn mostrar_itens_abre_uma_janela_por_pasta_com_todos_selecionados() {
        let uris = textos(&[
            "file:///home/ana/Fotos/a%20b.jpg",
            "https://exemplo.com/x",
            "file:///home/ana/nota.txt",
            "file:///home/ana/Fotos/c.jpg",
        ]);
        assert_eq!(
            windows(Request::Items, &uris),
            vec![
                textos(&["--select", "/home/ana/nota.txt"]),
                textos(&[
                    "--select",
                    "/home/ana/Fotos/a b.jpg",
                    "/home/ana/Fotos/c.jpg"
                ]),
            ]
        );
    }

    #[test]
    fn pastas_e_propriedades_abrem_uma_janela_por_item() {
        let uris = textos(&["file:///srv", "file:///tmp/x"]);
        assert_eq!(
            windows(Request::Folders, &uris),
            vec![textos(&["/srv"]), textos(&["/tmp/x"])]
        );
        assert_eq!(
            windows(Request::Properties, &uris[1..]),
            vec![textos(&["--properties", "/tmp/x"])]
        );
    }
}
