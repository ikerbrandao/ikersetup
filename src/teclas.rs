//! Liga, desliga e reinicia o processo das teclas inteligentes.

use std::{
    env, fs, io,
    path::{Path, PathBuf},
    ptr::null,
    thread,
    time::{Duration, Instant},
};

use windows_sys::Win32::{
    Foundation::CloseHandle,
    System::Threading::{
        CreateProcessW, EVENT_MODIFY_STATE, OpenEventW, OpenMutexW, PROCESS_INFORMATION,
        STARTUPINFOW, SYNCHRONIZATION_SYNCHRONIZE, SetEvent,
    },
};

use crate::{registro, utf16};

/// Existe enquanto o processo das teclas está rodando.
pub const MUTEX: &str = r"Local\IkerSetupTeclas";
/// Sinalizado para pedir que ele termine.
pub const EVENTO_PARAR: &str = r"Local\IkerSetupTeclasParar";

const EXECUTAVEL: &str = "ikersetup-keys.exe";
const INICIAR_COM_WINDOWS: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NOME_NO_INICIAR: &str = "IkerSetupTeclas";
const ESPERA: Duration = Duration::from_secs(3);

pub fn ligadas() -> bool {
    let nome = utf16(MUTEX);
    unsafe {
        let mutex = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, nome.as_ptr());
        !mutex.is_null() && CloseHandle(mutex) != 0
    }
}

/// Liga agora e em todo início do Windows.
pub fn ligar() -> io::Result<()> {
    let instalado = caminho_instalado()?;
    parar()?;
    if let Some(pasta) = instalado.parent() {
        fs::create_dir_all(pasta)?;
    }
    // Roda de uma cópia: assim o winget consegue atualizar ou remover o
    // ikersetup mesmo com as teclas ligadas.
    insistir(|| fs::copy(caminho_original()?, &instalado))?;
    registro::gravar_texto(
        INICIAR_COM_WINDOWS,
        NOME_NO_INICIAR,
        &format!("\"{}\"", instalado.display()),
    )?;
    iniciar(&instalado)
}

/// Desliga e tira do computador o executável e o início automático.
pub fn desligar() -> io::Result<()> {
    registro::apagar(INICIAR_COM_WINDOWS, NOME_NO_INICIAR)?;
    parar()?;
    let instalado = caminho_instalado()?;
    if instalado.exists() {
        insistir(|| fs::remove_file(&instalado))?;
    }
    Ok(())
}

/// Aplica uma mudança nos pares, se as teclas estiverem ligadas.
pub fn recarregar() -> io::Result<()> {
    if !ligadas() {
        return Ok(());
    }
    parar()?;
    iniciar(&caminho_instalado()?)
}

fn caminho_instalado() -> io::Result<PathBuf> {
    let base = env::var_os("LOCALAPPDATA")
        .ok_or_else(|| io::Error::other("a variável LOCALAPPDATA não existe"))?;
    Ok(Path::new(&base).join("IkerSetup").join(EXECUTAVEL))
}

/// O executável das teclas vem ao lado do ikersetup. O winget chama o ikersetup
/// por um link simbólico em outra pasta, por isso é preciso resolver o caminho.
fn caminho_original() -> io::Result<PathBuf> {
    let caminho = env::current_exe()?.canonicalize()?.with_file_name(EXECUTAVEL);
    if caminho.exists() {
        Ok(caminho)
    } else {
        Err(io::Error::other(format!("{EXECUTAVEL} deveria estar junto do ikersetup")))
    }
}

fn iniciar(executavel: &Path) -> io::Result<()> {
    let mut comando = utf16(&format!("\"{}\"", executavel.display()));
    // Direto pela API porque o Command do Rust repassa os handles abertos, e o
    // terminal ficaria esperando um processo que nunca termina.
    unsafe {
        let configuracao =
            STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..std::mem::zeroed() };
        let mut processo: PROCESS_INFORMATION = std::mem::zeroed();
        let criado = CreateProcessW(
            null(),
            comando.as_mut_ptr(),
            null(),
            null(),
            0,
            0,
            null(),
            null(),
            &configuracao,
            &mut processo,
        );
        if criado == 0 {
            return Err(io::Error::last_os_error());
        }
        CloseHandle(processo.hThread);
        CloseHandle(processo.hProcess);
    }
    esperar(ligadas, "o processo das teclas não iniciou")
}

fn parar() -> io::Result<()> {
    let nome = utf16(EVENTO_PARAR);
    unsafe {
        let evento = OpenEventW(EVENT_MODIFY_STATE, 0, nome.as_ptr());
        if !evento.is_null() {
            SetEvent(evento);
            CloseHandle(evento);
        }
    }
    esperar(|| !ligadas(), "o processo das teclas não terminou")
}

fn esperar(pronto: impl Fn() -> bool, erro: &str) -> io::Result<()> {
    let inicio = Instant::now();
    while !pronto() {
        if inicio.elapsed() > ESPERA {
            return Err(io::Error::other(erro));
        }
        thread::sleep(Duration::from_millis(10));
    }
    Ok(())
}

/// Logo depois de um processo terminar, o Windows (ou o antivírus) ainda pode
/// segurar o arquivo por um instante.
fn insistir<T>(tentar: impl Fn() -> io::Result<T>) -> io::Result<T> {
    let inicio = Instant::now();
    loop {
        match tentar() {
            Err(_) if inicio.elapsed() < ESPERA => thread::sleep(Duration::from_millis(50)),
            resultado => return resultado,
        }
    }
}
