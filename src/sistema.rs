//! Aparência do Windows: tema escuro e posição da barra de tarefas.

use std::{
    io, thread,
    time::{Duration, Instant},
};

use windows_sys::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
};

use crate::{
    diario,
    registro::{Raiz, apagar, gravar_dword, ler_dword, ler_texto},
    utf16,
};

const PERSONALIZAR: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const EXPLORER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const VERSAO: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

const AMBIENTE: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";

const PRIMEIRO_WINDOWS_11: u32 = 22000;

const TEMA: [&str; 2] = ["AppsUseLightTheme", "SystemUsesLightTheme"];
const BARRA: &str = "TaskbarAl";

pub fn tema_escuro_ativo() -> bool {
    TEMA.iter().all(|nome| ler_dword(Raiz::Usuario, PERSONALIZAR, nome) == Some(0))
}

pub fn ativar_tema_escuro(item: &str) -> io::Result<()> {
    trocar(item, PERSONALIZAR, &TEMA, 0)?;
    avisar_janelas("ImmersiveColorSet");
    Ok(())
}

pub fn restaurar_tema(item: &str) -> io::Result<()> {
    restaurar(item, PERSONALIZAR, &TEMA)?;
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
    ler_dword(Raiz::Usuario, EXPLORER, BARRA).unwrap_or(1) == 1
}

pub fn centralizar_barra(item: &str) -> io::Result<()> {
    trocar(item, EXPLORER, &[BARRA], 1)?;
    avisar_janelas("TraySettings");
    Ok(())
}

pub fn restaurar_barra(item: &str) -> io::Result<()> {
    restaurar(item, EXPLORER, &[BARRA])?;
    avisar_janelas("TraySettings");
    Ok(())
}

/// Grava as configurações, anotando antes os valores que o dono tinha.
fn trocar(item: &str, chave: &str, nomes: &[&str], valor: u32) -> io::Result<()> {
    // Se já há anotação, ela é que tem os valores originais.
    if diario::ler(item).is_none() {
        let antes: Vec<String> = nomes
            .iter()
            .map(|nome| ler_dword(Raiz::Usuario, chave, nome))
            .map(|valor| valor.map(|valor| valor.to_string()).unwrap_or_default())
            .collect();
        diario::anotar(item, &antes)?;
    }
    nomes.iter().try_for_each(|nome| gravar_dword(chave, nome, valor))
}

/// Devolve os valores anotados por [`trocar`]. Vazio quer dizer que não havia valor.
fn restaurar(item: &str, chave: &str, nomes: &[&str]) -> io::Result<()> {
    for (nome, antes) in nomes.iter().zip(diario::ler(item).unwrap_or_default()) {
        match antes.parse() {
            Ok(valor) => gravar_dword(chave, nome, valor)?,
            Err(_) => apagar(chave, nome)?,
        }
    }
    diario::esquecer(item)
}

/// Tenta por alguns segundos: logo depois de um programa fechar, o Windows (ou o
/// antivírus) ainda pode segurar os arquivos dele por um instante.
pub fn insistir<T>(tentar: impl Fn() -> io::Result<T>) -> io::Result<T> {
    let inicio = Instant::now();
    loop {
        match tentar() {
            Err(_) if inicio.elapsed() < Duration::from_secs(5) => {
                thread::sleep(Duration::from_millis(50));
            }
            resultado => return resultado,
        }
    }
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
