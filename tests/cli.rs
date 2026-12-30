//! O ciclo de vida das teclas pela linha de comando.

#![cfg(windows)]

use std::{env, path::Path, process::Command};

use ikersetup::registro::{Raiz, ler_texto};

fn ikersetup(argumentos: &[&str]) -> (bool, String) {
    let saida = Command::new(env!("CARGO_BIN_EXE_ikersetup")).args(argumentos).output().unwrap();
    (saida.status.success(), String::from_utf8(saida.stdout).unwrap().trim().to_string())
}

#[test]
fn liga_e_desliga_sem_deixar_rastro() {
    let (_, status) = ikersetup(&["teclas", "status"]);
    assert_eq!(status, "desligadas", "desligue as teclas antes: ikersetup teclas desligar");
    let executavel =
        Path::new(&env::var_os("LOCALAPPDATA").unwrap()).join(r"IkerSetup\ikersetup-keys.exe");
    let iniciar = || {
        ler_texto(
            Raiz::Usuario,
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            "IkerSetupTeclas",
        )
    };

    // Ligar duas vezes seguidas troca o processo sem erro.
    for _ in 0..2 {
        assert!(ikersetup(&["teclas", "ligar"]).0);
        assert_eq!(ikersetup(&["teclas", "status"]).1, "ligadas");
        assert_eq!(iniciar().unwrap(), format!("\"{}\"", executavel.display()));
    }

    assert!(ikersetup(&["teclas", "desligar"]).0);
    assert_eq!(ikersetup(&["teclas", "status"]).1, "desligadas");
    assert!(!executavel.exists());
    assert_eq!(iniciar(), None);
}

#[test]
fn recusa_item_desconhecido() {
    assert!(!ikersetup(&["aplicar", "inexistente"]).0);
}
