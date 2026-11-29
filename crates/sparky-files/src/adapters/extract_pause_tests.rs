use std::fs;
use std::process::Command;

use rustix::process::Signal;

use crate::adapters::extract::extract;
use crate::adapters::extract_pace::{Run, steer};
use crate::domain::archive::Extraction;
use crate::domain::transfer::Pace;

#[test]
fn pausar_para_o_processo_e_retomar_continua() {
    assert_eq!(
        steer(Run::Running, Pace::Hold),
        (Run::Stopped, Some(Signal::STOP))
    );
    assert_eq!(steer(Run::Stopped, Pace::Hold), (Run::Stopped, None));
    assert_eq!(
        steer(Run::Stopped, Pace::Go),
        (Run::Running, Some(Signal::CONT))
    );
    assert_eq!(steer(Run::Running, Pace::Go), (Run::Running, None));
}

#[test]
fn extracao_pausada_e_retomada_termina_normalmente() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let origem = dir.path().join("origem");
    assert!(fs::create_dir(&origem).is_ok());
    for numero in 0..20 {
        assert!(fs::write(origem.join(format!("{numero}.txt")), "x").is_ok());
    }
    let arquivo = dir.path().join("x.tar");
    let feito = Command::new("bsdtar")
        .arg("-cf")
        .arg(&arquivo)
        .arg("-C")
        .arg(&origem)
        .arg(".")
        .status();
    assert!(feito.is_ok_and(|status| status.success()));
    let mut chamadas = 0;
    let resultado = extract(&arquivo, dir.path(), None, &mut |_| {
        chamadas += 1;
        match chamadas {
            2..=6 => Pace::Hold,
            _ => Pace::Go,
        }
    });
    assert!(matches!(resultado, Ok(Extraction::Done(_))));
}

#[test]
fn cancelar_durante_a_pausa_encerra_o_processo() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    assert!(fs::write(dir.path().join("a.txt"), "a").is_ok());
    let arquivo = dir.path().join("x.tar");
    let feito = Command::new("bsdtar")
        .arg("-cf")
        .arg(&arquivo)
        .arg("-C")
        .arg(dir.path())
        .arg("a.txt")
        .status();
    assert!(feito.is_ok_and(|status| status.success()));
    let mut chamadas = 0;
    let resultado = extract(&arquivo, dir.path(), None, &mut |_| {
        chamadas += 1;
        match chamadas {
            1 => Pace::Go,
            2..=3 => Pace::Hold,
            _ => Pace::Stop,
        }
    });
    assert_eq!(resultado.ok(), Some(Extraction::Cancelled));
}
