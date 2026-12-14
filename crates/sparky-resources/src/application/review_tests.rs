use super::encoding::Sample;
use super::learning::{Verdict, shape};
use super::learning_support::sample;
use super::progress::Outcome;
use super::review::{Review, Rivals};
use super::review_support::{learner, plan, reviewing, round, rows, units};
use super::validation::{Holdout, tally};
use crate::domain::{Activities, Features};
use crate::neural::Hybrid;

const SPLIT: usize = 280;
const SLICES: [usize; 4] = [1, 7, 150, usize::MAX];

fn steady() -> Hybrid {
    Hybrid::still(shape(&plan()), 3)
}

fn noisy(seed: u64) -> Hybrid {
    Hybrid::new(shape(&plan()), seed)
}

fn silent() -> Vec<Sample> {
    (0..400)
        .map(|index| Sample {
            at: f64::from(index) * 2.0,
            features: Features::default(),
            activities: Activities::default(),
        })
        .collect()
}

#[test]
fn a_avaliacao_para_na_unidade_em_que_o_prazo_acaba() {
    let holdout = Holdout::new(rows(), SPLIT);
    let model = noisy(5);
    let mut pass = holdout.pass();
    assert!(!holdout.advance(&mut pass, Some(&model), &mut units(0)));
    assert_eq!(pass.seen(), 0);
    assert!(!holdout.advance(&mut pass, Some(&model), &mut units(SPLIT + 3)));
    assert_eq!(pass.seen(), SPLIT + 3);
    assert!(!holdout.advance(&mut pass, Some(&model), &mut units(1)));
    assert_eq!(pass.seen(), SPLIT + 4);
}

fn compare(fresh: &Hybrid, previous: &Hybrid) -> Hybrid {
    let active = noisy(9);
    let rivals = Rivals {
        previous: Some(previous),
        active: Some(&active),
    };
    let measured = [previous, fresh].map(|model| tally(&rows(), SPLIT, Some(model)));
    let errors = measured.each_ref().map(|tally| tally.errors(true));
    let keeps = errors[0].neural <= errors[1].neural;
    let (model, chosen) = match keeps {
        true => (previous, &measured[0]),
        false => (fresh, &measured[1]),
    };
    let current = tally(&rows(), SPLIT, Some(&active)).errors(true).neural;
    assert!(errors[0].count > 0);
    for slice in SLICES {
        let mut review = Review::new(rows(), SPLIT, fresh.clone());
        while !review.advance(&rivals, &mut units(slice)) {}
        let report = review.report(&rivals);
        assert_eq!(&report.model, model, "fatia {slice}");
        assert_eq!(&report.diagnosis, chosen, "fatia {slice}");
        assert_eq!(report.current, current, "fatia {slice}");
    }
    model.clone()
}

#[test]
fn fatias_de_qualquer_tamanho_dao_o_mesmo_modelo_cobertura_e_erro() {
    let (one, other) = (noisy(5), steady());
    assert_ne!(
        tally(&rows(), SPLIT, Some(&one)).errors(true),
        tally(&rows(), SPLIT, Some(&other)).errors(true)
    );
    assert_eq!(compare(&one, &other), compare(&other, &one));
}

#[test]
fn sem_rivais_fica_o_modelo_novo() {
    let fresh = noisy(5);
    let rivals = Rivals {
        previous: None,
        active: None,
    };
    let mut review = Review::new(rows(), SPLIT, fresh.clone());
    assert!(review.advance(&rivals, &mut || true));
    let report = review.report(&rivals);
    assert_eq!(report.diagnosis, tally(&rows(), SPLIT, Some(&fresh)));
    assert_eq!((report.model, report.current), (fresh, None));
}

#[test]
fn a_rodada_fatiada_chega_ao_veredito_da_rodada_inteira() {
    let active = noisy(9);
    for incumbent in [None, Some(steady()), Some(noisy(9))] {
        let mut whole = learner(incumbent.clone());
        let expected = round(&mut whole, Some(&active), usize::MAX);
        assert!(!matches!(expected, Verdict::Training | Verdict::Waiting));
        for slice in SLICES {
            let mut sliced = learner(incumbent.clone());
            assert_eq!(round(&mut sliced, Some(&active), slice), expected);
            assert_eq!(sliced.incumbent(), whole.incumbent());
            assert_eq!(sliced.diagnosis(), whole.diagnosis());
        }
    }
}

#[test]
fn a_validacao_so_comeca_na_fatia_seguinte_a_do_treino() {
    let mut learner = learner(None);
    assert_eq!(learner.advance(None, &mut || true), Verdict::Training);
    assert!(!learner.is_reviewing());
    assert_eq!(learner.progress().epoch, plan().epochs);
    assert_eq!(learner.advance(None, &mut units(1)), Verdict::Training);
    assert!(learner.is_reviewing());
    assert_eq!(learner.progress().epoch, plan().epochs);
}

#[test]
fn amostras_novas_durante_a_avaliacao_nao_mudam_o_veredito() {
    let mut whole = learner(Some(steady()));
    let expected = round(&mut whole, None, usize::MAX);
    let mut paused = learner(Some(steady()));
    assert!(reviewing(&mut paused));
    for index in 0..50 {
        paused.record(sample(1000.0 + f64::from(index), 99.0));
        assert_eq!(paused.advance(None, &mut units(2)), Verdict::Training);
    }
    assert_eq!(round(&mut paused, None, 11), expected);
}

#[test]
fn o_candidato_continua_guardado_ate_o_fim_da_avaliacao() {
    let mut learner = learner(Some(steady()));
    assert!(reviewing(&mut learner));
    assert_eq!(learner.incumbent(), Some(&steady()));
}

#[test]
fn esquecer_durante_a_avaliacao_descarta_a_rodada() {
    let mut learner = learner(Some(steady()));
    assert!(reviewing(&mut learner));
    learner.forget();
    assert!(!learner.is_reviewing());
    assert!(learner.incumbent().is_none());
    assert_eq!(learner.progress().epoch, 0);
    assert_eq!(learner.advance(None, &mut || true), Verdict::Waiting);
}

#[test]
fn rodada_fatiada_sem_alvos_mantem_o_candidato() {
    let mut learner = learner(None);
    learner.resume(silent(), Some(noisy(9)));
    assert!(matches!(
        round(&mut learner, None, 7),
        Verdict::Rejected(_, Outcome::NoData)
    ));
    assert_eq!(learner.incumbent(), Some(&noisy(9)));
}
