use std::fs;

use super::test_scene::Cena;
use crate::domain::clip::Clip;

fn ler(caminho: &std::path::Path) -> String {
    fs::read_to_string(caminho).unwrap_or_default()
}

#[test]
fn mesmo_nome_de_pastas_diferentes_respeita_cada_decisao() {
    let mut cena = Cena::nova();
    let [a, b, destino] = ["a", "b", "destino"].map(|nome| cena.work().join(nome));
    for (pasta, texto) in [(&a, "de a"), (&b, "de b"), (&destino, "antiga")] {
        assert!(fs::create_dir(pasta).is_ok());
        assert!(fs::write(pasta.join("r.txt"), texto).is_ok());
    }
    let clip = Clip::Cut(vec![a.join("r.txt"), b.join("r.txt")]);
    let _ = cena.files.transfer(clip, destino.clone());
    cena.tecla("p");
    cena.tecla_concluida("s");
    assert_eq!(ler(&a.join("r.txt")), "de a");
    assert_eq!(ler(&destino.join("r.txt")), "de b");
}

#[test]
fn substituir_dois_do_mesmo_nome_nao_apaga_o_primeiro() {
    let mut cena = Cena::nova();
    let [a, b, destino] = ["a", "b", "destino"].map(|nome| cena.work().join(nome));
    for (pasta, texto) in [(&a, "de a"), (&b, "de b"), (&destino, "antiga")] {
        assert!(fs::create_dir(pasta).is_ok());
        assert!(fs::write(pasta.join("r.txt"), texto).is_ok());
    }
    let clip = Clip::Copy(vec![a.join("r.txt"), b.join("r.txt")]);
    let _ = cena.files.transfer(clip, destino.clone());
    cena.tecla_concluida("S");
    let mut textos: Vec<String> = fs::read_dir(&destino)
        .map(|itens| {
            itens
                .filter_map(Result::ok)
                .map(|item| ler(&item.path()))
                .collect()
        })
        .unwrap_or_default();
    textos.sort();
    assert_eq!(textos, ["de a", "de b"]);
}
