//! Fechar programas abertos e rodar desinstaladores.

use std::{
    io,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_CANCELLED, HANDLE, INVALID_HANDLE_VALUE},
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        ProcessStatus::EnumProcesses,
        Threading::{
            OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
            QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
        },
    },
    UI::{
        Shell::{SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW},
        WindowsAndMessaging::SW_HIDE,
    },
};

use crate::utf16;

/// Quanto esperar cada programa terminar, em milissegundos.
const ESPERA: u32 = 3000;
/// Um programa se atualizando: leva segundos, ou minutos numa internet lenta.
const ESPERA_ATUALIZAR: Duration = Duration::from_secs(300);
/// A Steam apaga também os jogos, o que pode demorar.
const ESPERA_DESINSTALAR: Duration = Duration::from_secs(600);

/// Fecha os programas cujo executável passa no teste. Os que o Windows não deixa
/// abrir (de outro usuário ou de administrador) ficam como estão.
pub fn fechar(qual: impl Fn(&Path) -> bool) {
    para_cada(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, |processo, executavel| {
        if qual(executavel) && unsafe { TerminateProcess(processo, 1) } != 0 {
            unsafe { WaitForSingleObject(processo, ESPERA) };
        }
    });
}

/// Espera estes executáveis terminarem e o programa que eles atualizam reabrir.
pub fn esperar(executaveis: &[&str]) {
    let trabalhando = || {
        let abertos = nomes();
        executaveis.iter().any(|nome| abertos.iter().any(|a| a.eq_ignore_ascii_case(nome)))
    };
    if !trabalhando() {
        return;
    }
    println!("  Esperando o programa terminar de se atualizar...");
    let inicio = Instant::now();
    while trabalhando() && inicio.elapsed() < ESPERA_ATUALIZAR {
        thread::sleep(Duration::from_millis(500));
    }
    thread::sleep(Duration::from_secs(5));
}

/// Os nomes de todos os processos, inclusive os que o Windows não deixa abrir,
/// como um atualizador rodando como serviço.
fn nomes() -> Vec<String> {
    let mut nomes = Vec::new();
    unsafe {
        let foto = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if foto == INVALID_HANDLE_VALUE {
            return nomes;
        }
        let mut processo =
            PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..std::mem::zeroed() };
        let mut achou = Process32FirstW(foto, &mut processo);
        while achou != 0 {
            let nome = processo.szExeFile.split(|&letra| letra == 0).next().unwrap_or_default();
            nomes.push(String::from_utf16_lossy(nome));
            achou = Process32NextW(foto, &mut processo);
        }
        CloseHandle(foto);
    }
    nomes
}

fn para_cada(acesso: u32, mut acao: impl FnMut(HANDLE, &Path)) {
    for id in abertos() {
        unsafe {
            let processo = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | acesso, 0, id);
            if processo.is_null() {
                continue;
            }
            if let Some(caminho) = executavel(processo) {
                acao(processo, &caminho);
            }
            CloseHandle(processo);
        }
    }
}

fn abertos() -> Vec<u32> {
    let mut ids = vec![0u32; 8192];
    let mut bytes = 0;
    let tamanho = (ids.len() * size_of::<u32>()) as u32;
    match unsafe { EnumProcesses(ids.as_mut_ptr(), tamanho, &mut bytes) } {
        0 => ids.clear(),
        _ => ids.truncate(bytes as usize / size_of::<u32>()),
    }
    ids
}

unsafe fn executavel(processo: HANDLE) -> Option<PathBuf> {
    let mut texto = [0u16; 1024];
    let mut tamanho = texto.len() as u32;
    let achou =
        unsafe { QueryFullProcessImageNameW(processo, 0, texto.as_mut_ptr(), &mut tamanho) };
    (achou != 0).then(|| String::from_utf16_lossy(&texto[..tamanho as usize]).into())
}

/// Roda um desinstalador NSIS sem perguntas (`/S`), como administrador, e espera
/// ele terminar. Se já não existir, tudo certo.
pub fn desinstalar(desinstalador: &Path) -> Result<(), String> {
    if !desinstalador.exists() {
        return Ok(());
    }
    let programa = utf16(&desinstalador.to_string_lossy());
    let (verbo, opcoes) = (utf16("runas"), utf16("/S"));
    let mut pedido = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC,
        lpVerb: verbo.as_ptr(),
        lpFile: programa.as_ptr(),
        lpParameters: opcoes.as_ptr(),
        nShow: SW_HIDE,
        ..unsafe { std::mem::zeroed() }
    };
    if unsafe { ShellExecuteExW(&mut pedido) } == 0 {
        let erro = io::Error::last_os_error();
        return Err(match erro.raw_os_error() {
            Some(codigo) if codigo == ERROR_CANCELLED as i32 => "remoção cancelada".to_string(),
            _ => format!("não consegui abrir o desinstalador: {erro}"),
        });
    }
    println!("  Removendo; pode levar alguns minutos...");
    let inicio = Instant::now();
    while desinstalador.exists() || copia_trabalhando() {
        if inicio.elapsed() > ESPERA_DESINSTALAR {
            return Err("o desinstalador não terminou".to_string());
        }
        thread::sleep(Duration::from_millis(200));
    }
    Ok(())
}

/// Todo desinstalador NSIS devolve o controle logo e continua numa cópia dele em
/// `%TEMP%\~nsu…`, que pode levar minutos apagando os arquivos.
fn copia_trabalhando() -> bool {
    let mut achou = false;
    para_cada(0, |_, executavel| {
        achou |= executavel.to_string_lossy().contains(r"\~nsu");
    });
    achou
}

#[cfg(test)]
mod testes {
    use super::nomes;

    #[test]
    fn acha_o_proprio_processo_pelo_nome() {
        let este = std::env::current_exe().unwrap();
        let este = este.file_name().unwrap().to_string_lossy();
        assert!(nomes().iter().any(|nome| nome.eq_ignore_ascii_case(&este)));
    }
}
