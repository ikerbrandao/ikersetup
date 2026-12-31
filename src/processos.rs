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
        Threading::{
            OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
            QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
        },
    },
    UI::{
        Shell::{SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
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

/// Fecha os programas que passam no teste, que recebe o nome e o caminho atual do
/// executável. Os que o Windows não deixa abrir (de outro usuário ou de
/// administrador) ficam como estão.
///
/// O nome vale mesmo depois de o Windows Installer remover um programa aberto:
/// ele troca o executável em uso de lugar e de nome, e o caminho vai junto.
pub fn fechar(qual: impl Fn(&str, &Path) -> bool) {
    let t = Instant::now();
    for (id, nome) in abertos() {
        if nome.to_ascii_lowercase().contains("steam") {
            let p = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, 0, id) };
            println!("@D {:?} {nome} {id} abriu={} erro={:?} caminho={:?}", t.elapsed(), !p.is_null(), io::Error::last_os_error().raw_os_error(), if p.is_null() { None } else { unsafe { executavel(p) } });
            unsafe { CloseHandle(p) };
        }
    }
    para_cada(PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, |processo, nome, caminho| {
        if qual(nome, caminho) {
            let ok = unsafe { TerminateProcess(processo, 1) };
            let erro = io::Error::last_os_error().raw_os_error();
            let espera = if ok != 0 { unsafe { WaitForSingleObject(processo, ESPERA) } } else { 99 };
            println!("@D {:?} fechar {nome} ok={ok} erro={erro:?} espera={espera}", t.elapsed());
        }
    });
}

/// Espera estes executáveis terminarem e o programa que eles atualizam reabrir.
pub fn esperar(executaveis: &[&str]) {
    let trabalhando = || {
        abertos().iter().any(|(_, nome)| executaveis.iter().any(|e| nome.eq_ignore_ascii_case(e)))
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

fn para_cada(acesso: u32, mut acao: impl FnMut(HANDLE, &str, &Path)) {
    for (id, nome) in abertos() {
        unsafe {
            let processo = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | acesso, 0, id);
            if processo.is_null() {
                continue;
            }
            if let Some(caminho) = executavel(processo) {
                acao(processo, &nome, &caminho);
            }
            CloseHandle(processo);
        }
    }
}

/// O número e o nome de todos os processos, inclusive os que o Windows não deixa
/// abrir, como um atualizador rodando como serviço.
fn abertos() -> Vec<(u32, String)> {
    let mut abertos = Vec::new();
    unsafe {
        let foto = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if foto == INVALID_HANDLE_VALUE {
            return abertos;
        }
        let mut processo =
            PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..std::mem::zeroed() };
        let mut achou = Process32FirstW(foto, &mut processo);
        while achou != 0 {
            let nome = processo.szExeFile.split(|&letra| letra == 0).next().unwrap_or_default();
            abertos.push((processo.th32ProcessID, String::from_utf16_lossy(nome)));
            achou = Process32NextW(foto, &mut processo);
        }
        CloseHandle(foto);
    }
    abertos
}

unsafe fn executavel(processo: HANDLE) -> Option<PathBuf> {
    let mut texto = [0u16; 1024];
    let mut tamanho = texto.len() as u32;
    let achou =
        unsafe { QueryFullProcessImageNameW(processo, 0, texto.as_mut_ptr(), &mut tamanho) };
    (achou != 0).then(|| String::from_utf16_lossy(&texto[..tamanho as usize]).into())
}

/// Roda um desinstalador NSIS sem perguntas (`/S`) e espera ele terminar. Se já não
/// existir, tudo certo.
pub fn desinstalar(desinstalador: &Path) -> Result<(), String> {
    if !desinstalador.exists() {
        return Ok(());
    }
    println!("  Removendo; pode levar alguns minutos...");
    let inicio = Instant::now();
    // Ele só termina depois de abrir a cópia, então não há intervalo entre os dois.
    como_administrador(&desinstalador.to_string_lossy(), "/S")?;
    while copia_trabalhando() {
        if inicio.elapsed() > ESPERA_DESINSTALAR {
            return Err("o desinstalador não terminou".to_string());
        }
        thread::sleep(Duration::from_millis(200));
    }
    Ok(())
}

/// Apaga o desinstalador que terminou sem apagar a si mesmo, o que acontece se o
/// arquivo ainda estava em uso pelo processo que abriu a cópia. A pasta só sai se
/// ficar vazia.
pub fn apagar_desinstalador(desinstalador: &Path) -> Result<(), String> {
    let pasta = desinstalador.parent().unwrap_or(desinstalador);
    let (arquivo, pasta) = (desinstalador.display(), pasta.display());
    como_administrador("cmd.exe", &format!("/d /c del /f /q \"{arquivo}\" & rd \"{pasta}\""))?;
    match desinstalador.exists() {
        true => Err(format!("o programa saiu, mas sobrou {arquivo}")),
        false => Ok(()),
    }
}

/// Roda um programa como administrador, sem janela, e espera ele terminar.
fn como_administrador(programa: &str, opcoes: &str) -> Result<(), String> {
    let (verbo, arquivo, opcoes) = (utf16("runas"), utf16(programa), utf16(opcoes));
    let mut pedido = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_NOCLOSEPROCESS,
        lpVerb: verbo.as_ptr(),
        lpFile: arquivo.as_ptr(),
        lpParameters: opcoes.as_ptr(),
        nShow: SW_HIDE,
        ..unsafe { std::mem::zeroed() }
    };
    if unsafe { ShellExecuteExW(&mut pedido) } == 0 {
        let erro = io::Error::last_os_error();
        return Err(match erro.raw_os_error() {
            Some(codigo) if codigo == ERROR_CANCELLED as i32 => "remoção cancelada".to_string(),
            _ => format!("não consegui abrir {programa}: {erro}"),
        });
    }
    if !pedido.hProcess.is_null() {
        unsafe {
            WaitForSingleObject(pedido.hProcess, ESPERA_DESINSTALAR.as_millis() as u32);
            CloseHandle(pedido.hProcess);
        }
    }
    Ok(())
}

/// Todo desinstalador NSIS devolve o controle logo e continua numa cópia dele em
/// `%TEMP%\~nsu…\Un….exe`, que pode levar minutos apagando os arquivos. O nome serve
/// quando o Windows não mostra o caminho (outra conta de administrador).
fn copia_trabalhando() -> bool {
    let pelo_nome = abertos().iter().any(|(_, nome)| {
        let nome = nome.to_ascii_lowercase();
        nome == "un.exe" || nome == "au_.exe" || (nome.starts_with("un_") && nome.ends_with(".exe"))
    });
    let mut pelo_caminho = false;
    para_cada(0, |_, _, caminho| {
        pelo_caminho |= caminho.to_string_lossy().contains(r"\~nsu");
    });
    pelo_nome || pelo_caminho
}

#[cfg(test)]
mod testes {
    use std::{env, fs, process::Command};

    use super::fechar;

    #[test]
    fn fecha_um_programa_que_trocou_de_nome_enquanto_rodava() {
        let pasta = env::temp_dir().join(format!("ikersetup-teste-{}", std::process::id()));
        let (antes, depois) = (pasta.join("ikersetup-aberto.exe"), pasta.join("4f2a.rbf"));
        fs::create_dir_all(&pasta).unwrap();
        let sistema = env::var("SystemRoot").unwrap();
        fs::copy(format!(r"{sistema}\System32\ping.exe"), &antes).unwrap();
        let mut aberto = Command::new(&antes).args(["-n", "60", "127.0.0.1"]).spawn().unwrap();
        fs::rename(&antes, &depois).unwrap();

        fechar(|nome, _| nome == "ikersetup-aberto.exe");

        let terminou = aberto.try_wait().unwrap().is_some();
        let _ = aberto.kill();
        let _ = aberto.wait();
        fs::remove_dir_all(&pasta).unwrap();
        assert!(terminou);
    }
}
