use std::time::SystemTime;

use chrono::{DateTime, Datelike, Local, Timelike};
use fluent_bundle::FluentArgs;

use crate::domain::entry::{Entry, Kind};
use crate::domain::size::human;
use crate::i18n;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Directory,
    File,
    Hidden,
}

pub fn tone(entry: &Entry) -> Tone {
    match entry.kind {
        _ if entry.hidden() => Tone::Hidden,
        Kind::Directory => Tone::Directory,
        Kind::File => Tone::File,
    }
}

pub fn name(entry: &Entry) -> String {
    let slash = match entry.kind {
        Kind::Directory => "/",
        Kind::File => "",
    };
    format!("{}{slash}", entry.name)
}

pub fn size(entry: &Entry) -> String {
    match entry.kind {
        Kind::Directory => String::new(),
        Kind::File => entry.size().map(human).unwrap_or_default(),
    }
}

pub fn date(entry: &Entry) -> String {
    entry.modified().map(moment).unwrap_or_default()
}

pub fn moment(time: SystemTime) -> String {
    let local = DateTime::<Local>::from(time);
    let mut args = FluentArgs::new();
    args.set("day", format!("{:02}", local.day()));
    args.set("month", format!("{:02}", local.month()));
    args.set("year", local.year().to_string());
    args.set("hour", format!("{:02}", local.hour()));
    args.set("minute", format!("{:02}", local.minute()));
    i18n::message("date-time", Some(&args))
}

#[cfg(test)]
mod tests {
    use super::{Tone, date, name, size, tone};
    use crate::domain::entry::{Entry, Kind, Meta, entry};
    use chrono::{Local, NaiveDate, TimeZone};
    use std::time::SystemTime;

    #[test]
    fn pasta_ganha_barra_e_arquivo_fica_so_com_o_nome() {
        assert_eq!(name(&entry("Fotos", Kind::Directory)), "Fotos/");
        assert_eq!(name(&entry("a.txt", Kind::File)), "a.txt");
    }

    #[test]
    fn o_tom_segue_oculto_e_tipo() {
        assert_eq!(tone(&entry("a.txt", Kind::File)), Tone::File);
        assert_eq!(tone(&entry(".b", Kind::File)), Tone::Hidden);
        assert_eq!(tone(&entry("Docs", Kind::Directory)), Tone::Directory);
    }

    #[test]
    fn pasta_nao_mostra_tamanho_e_arquivo_mostra() {
        let arquivo = Entry {
            meta: Meta::Known {
                size: 1536,
                modified: None,
            },
            ..entry("a.txt", Kind::File)
        };
        assert_eq!(size(&arquivo), "1,5 kB");
        assert_eq!(size(&entry("Docs", Kind::Directory)), "");
    }

    #[test]
    fn a_data_fica_no_formato_brasileiro() {
        let modified = NaiveDate::from_ymd_opt(2026, 10, 20)
            .and_then(|d| d.and_hms_opt(16, 4, 0))
            .and_then(|moment| Local.from_local_datetime(&moment).single())
            .map(SystemTime::from);
        assert_eq!(
            date(&Entry {
                meta: Meta::Known { size: 0, modified },
                ..entry("a", Kind::File)
            }),
            "20/10/2026 16:04"
        );
        assert_eq!(date(&entry("a", Kind::File)), "");
    }
}
