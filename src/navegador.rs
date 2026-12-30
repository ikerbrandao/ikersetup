//! Chrome como navegador padrão.
//!
//! O Windows não deixa programas trocarem o navegador padrão: a escolha é
//! protegida e só as Configurações podem gravá-la. O que dá para fazer é abrir a
//! página certa, onde falta um clique, e perceber quando ele aconteceu.

use std::ptr::{null, null_mut};

use windows_sys::Win32::UI::{
    Shell::{ASSOCF_IS_PROTOCOL, ASSOCSTR_PROGID, AssocQueryStringW, ShellExecuteW},
    WindowsAndMessaging::SW_SHOWNORMAL,
};

use crate::{
    registro::{self, Raiz},
    sistema, utf16,
};

const REGISTRADOS: &str = r"Software\RegisteredApplications";

/// Como o Chrome se registrou no Windows, já no formato do link das Configurações.
fn registro_do_chrome() -> Option<String> {
    [(Raiz::Maquina, "registeredAppMachine"), (Raiz::Usuario, "registeredAppUser")]
        .into_iter()
        .find_map(|(raiz, parametro)| {
            // Instalado só para o usuário, o nome ganha um sufixo: "Google Chrome.ABC123".
            let nome = registro::nomes(raiz, REGISTRADOS)
                .into_iter()
                .find(|nome| nome == "Google Chrome" || nome.starts_with("Google Chrome."))?;
            Some(format!("{parametro}={}", nome.replace(' ', "%20")))
        })
}

pub fn chrome_instalado() -> bool {
    registro_do_chrome().is_some()
}

pub fn chrome_e_padrao() -> bool {
    let https = utf16("https");
    let mut programa = [0u16; 256];
    let mut tamanho = programa.len() as u32;
    let codigo = unsafe {
        AssocQueryStringW(
            ASSOCF_IS_PROTOCOL,
            ASSOCSTR_PROGID,
            https.as_ptr(),
            null(),
            programa.as_mut_ptr(),
            &mut tamanho,
        )
    };
    codigo == 0 && String::from_utf16_lossy(&programa).starts_with("ChromeHTML")
}

/// Abre as Configurações na página de padrões do Chrome (no Windows 10, na
/// página geral de aplicativos padrão).
pub fn abrir_configuracoes() -> Result<(), String> {
    match registro_do_chrome() {
        Some(chrome) if sistema::windows_11() => {
            abrir(&format!("ms-settings:defaultapps?{chrome}"))
        }
        _ => abrir_padroes(),
    }
}

/// Abre a página geral de aplicativos padrão.
pub fn abrir_padroes() -> Result<(), String> {
    abrir("ms-settings:defaultapps")
}

fn abrir(endereco: &str) -> Result<(), String> {
    let (verbo, endereco) = (utf16("open"), utf16(endereco));
    let codigo = unsafe {
        ShellExecuteW(null_mut(), verbo.as_ptr(), endereco.as_ptr(), null(), null(), SW_SHOWNORMAL)
    };
    // Por herança do Windows de 16 bits, sucesso é qualquer valor acima de 32.
    if codigo as isize > 32 {
        Ok(())
    } else {
        Err("não consegui abrir as Configurações do Windows".to_string())
    }
}
