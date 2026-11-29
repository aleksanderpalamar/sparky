#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Owner,
    Group,
    Others,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Read,
    Write,
    Execute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bit {
    pub class: Class,
    pub access: Access,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    On,
    Off,
    Mixed,
}

pub const CLASSES: [Class; 3] = [Class::Owner, Class::Group, Class::Others];
pub const ACCESSES: [Access; 3] = [Access::Read, Access::Write, Access::Execute];

impl Bit {
    pub fn mask(self) -> u32 {
        let access = match self.access {
            Access::Read => 0o4,
            Access::Write => 0o2,
            Access::Execute => 0o1,
        };
        match self.class {
            Class::Owner => access << 6,
            Class::Group => access << 3,
            Class::Others => access,
        }
    }
}

pub fn state(modes: &[u32], bit: Bit) -> State {
    let on = modes.iter().filter(|mode| *mode & bit.mask() != 0).count();
    match on {
        0 => State::Off,
        count if count == modes.len() => State::On,
        _ => State::Mixed,
    }
}

pub fn wanted(modes: &[u32], bit: Bit) -> bool {
    state(modes, bit) != State::On
}

pub fn apply(mode: u32, bit: Bit, enabled: bool) -> u32 {
    match enabled {
        true => mode | bit.mask(),
        false => mode & !bit.mask(),
    }
}

#[cfg(test)]
mod tests {
    use super::{Access, Bit, Class, State, apply, state, wanted};

    const GRUPO_ESCREVE: Bit = Bit {
        class: Class::Group,
        access: Access::Write,
    };

    #[test]
    fn cada_bit_corresponde_ao_modo_unix() {
        let dono_executa = Bit {
            class: Class::Owner,
            access: Access::Execute,
        };
        assert_eq!(dono_executa.mask(), 0o100);
        assert_eq!(GRUPO_ESCREVE.mask(), 0o020);
        assert_eq!(apply(0o644, dono_executa, true), 0o744);
        assert_eq!(apply(0o664, GRUPO_ESCREVE, false), 0o644);
        assert_eq!(apply(0o4755, GRUPO_ESCREVE, true), 0o4775);
    }

    #[test]
    fn selecao_mista_fica_mista_e_alternar_liga_em_todos() {
        let modos = [0o664, 0o644];
        assert_eq!(state(&modos, GRUPO_ESCREVE), State::Mixed);
        assert!(wanted(&modos, GRUPO_ESCREVE));
        assert_eq!(state(&[0o664, 0o660], GRUPO_ESCREVE), State::On);
        assert!(!wanted(&[0o664, 0o660], GRUPO_ESCREVE));
        assert_eq!(state(&[0o644], GRUPO_ESCREVE), State::Off);
    }
}
