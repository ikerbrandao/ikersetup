//! O ciclo de vida das teclas pela linha de comando.

#![cfg(windows)]

use std::{env, path::Path, process::Command};

use ikersetup::{
    itens::ITENS,
    registro::{Raiz, ler_texto},
};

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

#[test]
fn a_ajuda_mostra_todos_os_comandos_e_itens() {
    let (deu_certo, ajuda) = ikersetup(&["/ajuda"]);
    assert!(deu_certo);
    for comando in ["aplicar", "limpar", "limpar --sim", "teclas ligar", "teclas desligar"] {
        assert!(ajuda.contains(&format!("ikersetup {comando}")), "falta {comando}");
    }
    for item in &ITENS {
        assert!(ajuda.split_whitespace().any(|palavra| palavra == item.chave), "{}", item.chave);
    }
    for outra in ["ajuda", "--ajuda", "/?", "--help", "-h"] {
        assert_eq!(ikersetup(&[outra]), (true, ajuda.clone()), "{outra}");
    }
}
