//! Aparência do Windows: tema escuro e posição da barra de tarefas.

use std::io;

use windows_sys::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
};

use crate::{
    registro::{Raiz, gravar_dword, ler_dword, ler_texto},
    utf16,
};

const PERSONALIZAR: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const EXPLORER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const VERSAO: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

const AMBIENTE: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";

const PRIMEIRO_WINDOWS_11: u32 = 22000;

pub fn tema_escuro_ativo() -> bool {
    ["AppsUseLightTheme", "SystemUsesLightTheme"]
        .iter()
        .all(|nome| ler_dword(Raiz::Usuario, PERSONALIZAR, nome) == Some(0))
}

pub fn ativar_tema_escuro() -> io::Result<()> {
    gravar_dword(PERSONALIZAR, "AppsUseLightTheme", 0)?;
    gravar_dword(PERSONALIZAR, "SystemUsesLightTheme", 0)?;
    avisar_janelas("ImmersiveColorSet");
    Ok(())
}

pub fn windows_11() -> bool {
    ler_texto(Raiz::Maquina, VERSAO, "CurrentBuildNumber")
        .and_then(|build| build.parse::<u32>().ok())
        .is_some_and(|build| build >= PRIMEIRO_WINDOWS_11)
}

/// Se o processador é ARM. A variável de ambiente não serve: para um programa
/// x64 emulado, como este, ela diz AMD64.
pub fn processador_arm() -> bool {
    ler_texto(Raiz::Maquina, AMBIENTE, "PROCESSOR_ARCHITECTURE").as_deref() == Some("ARM64")
}

/// Centralizada é o padrão do Windows 11, então sem valor salvo ela já está.
pub fn barra_centralizada() -> bool {
    ler_dword(Raiz::Usuario, EXPLORER, "TaskbarAl").unwrap_or(1) == 1
}

pub fn centralizar_barra() -> io::Result<()> {
    gravar_dword(EXPLORER, "TaskbarAl", 1)?;
    avisar_janelas("TraySettings");
    Ok(())
}

/// Faz as janelas abertas relerem a configuração, sem reiniciar o Explorer.
fn avisar_janelas(assunto: &str) {
    let assunto = utf16(assunto);
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            assunto.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            100,
            std::ptr::null_mut(),
        );
    }
}
