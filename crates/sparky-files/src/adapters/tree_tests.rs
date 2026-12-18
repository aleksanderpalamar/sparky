use std::io;

use rustix::io::Errno;

use super::tree::permissions_kept;

fn falha(errno: Errno) -> io::Result<()> {
    Err(io::Error::from_raw_os_error(errno.raw_os_error()))
}

#[test]
fn destino_sem_permissoes_como_celular_mtp_mantem_a_copia() {
    assert!(permissions_kept(falha(Errno::OPNOTSUPP)).is_ok());
    assert!(permissions_kept(falha(Errno::NOSYS)).is_ok());
}

#[test]
fn destino_que_recusa_mudar_permissoes_como_pendrive_fat_mantem_a_copia() {
    assert!(permissions_kept(falha(Errno::PERM)).is_ok());
}

#[test]
fn outros_erros_ao_gravar_permissoes_continuam_sendo_erro() {
    let erro = permissions_kept(falha(Errno::IO)).err();
    assert_eq!(
        erro.and_then(|erro| erro.raw_os_error()),
        Some(Errno::IO.raw_os_error())
    );
}

#[test]
fn permissoes_gravadas_seguem_normalmente() {
    assert!(permissions_kept(Ok(())).is_ok());
}
