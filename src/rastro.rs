//! O que um programa deixa no computador além dele mesmo: pastas com logins e
//! preferências, e senhas no Gerenciador de Credenciais. Desinstalar não apaga.

use std::{
    env, fs, io,
    path::{Path, PathBuf},
    ptr::null_mut,
};

use windows_sys::Win32::{
    Security::Credentials::{CREDENTIALW, CredDeleteW, CredEnumerateW, CredFree},
    System::Com::CoTaskMemFree,
    UI::Shell::{FOLDERID_Desktop, SHGetKnownFolderPath},
};

use crate::{registro, utf16, winget};

pub enum Rastro {
    /// Em `%APPDATA%`.
    Roaming(&'static str),
    /// Em `%LOCALAPPDATA%`.
    Local(&'static str),
    /// Na pasta do usuário.
    Usuario(&'static str),
    AreaDeTrabalho(&'static str),
    /// Em `C:\Program Files`.
    ArquivosDeProgramas(&'static str),
    /// Em `C:\Program Files (x86)`.
    ArquivosDeProgramasX86(&'static str),
    /// Uma chave de `HKEY_CURRENT_USER`, com tudo dentro.
    Registro(&'static str),
    /// Um pacote que o winget traz junto com outro.
    Dependencia(&'static str),
    /// As credenciais do Windows deste endereço, de qualquer conta.
    Credencial(&'static str),
}

impl Rastro {
    /// Como aparece no diário. É só para comparar: o que será apagado sai sempre
    /// da lista fixa no código, nunca de um caminho lido do registro.
    pub fn nome(&self) -> String {
        match self {
            Rastro::Roaming(nome) => format!("roaming:{nome}"),
            Rastro::Local(nome) => format!("local:{nome}"),
            Rastro::Usuario(nome) => format!("usuario:{nome}"),
            Rastro::AreaDeTrabalho(nome) => format!("area-de-trabalho:{nome}"),
            Rastro::ArquivosDeProgramas(nome) => format!("arquivos-de-programas:{nome}"),
            Rastro::ArquivosDeProgramasX86(nome) => format!("arquivos-de-programas-x86:{nome}"),
            Rastro::Registro(nome) => format!("registro:{nome}"),
            Rastro::Dependencia(nome) => format!("dependencia:{nome}"),
            Rastro::Credencial(nome) => format!("credencial:{nome}"),
        }
    }

    pub fn existe(&self) -> bool {
        match self {
            Rastro::Credencial(prefixo) => !credenciais(prefixo).is_empty(),
            Rastro::Registro(chave) => registro::existe(chave),
            _ => self.caminho().is_ok_and(|caminho| caminho.symlink_metadata().is_ok()),
        }
    }

    pub fn apagar(&self) -> io::Result<()> {
        match self {
            Rastro::Credencial(prefixo) => {
                return credenciais(prefixo).iter().try_for_each(apagar_credencial);
            }
            Rastro::Registro(chave) => return registro::apagar_chave(chave),
            Rastro::Dependencia(id) if self.existe() => {
                return winget::desinstalar(id).map(|_| ()).map_err(io::Error::other);
            }
            _ => {}
        }
        let caminho = self.caminho()?;
        match caminho.symlink_metadata() {
            Err(erro) if erro.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(erro) => Err(erro),
            Ok(dados) if dados.is_dir() => fs::remove_dir_all(&caminho),
            Ok(_) => fs::remove_file(&caminho),
        }
        .map_err(|erro| io::Error::other(format!("{}: {erro}", caminho.display())))
    }

    pub fn caminho(&self) -> io::Result<PathBuf> {
        let (base, nome) = match self {
            Rastro::Roaming(nome) => (pasta("APPDATA")?, nome),
            Rastro::Local(nome) => (pasta("LOCALAPPDATA")?, nome),
            Rastro::Usuario(nome) => (pasta("USERPROFILE")?, nome),
            Rastro::AreaDeTrabalho(nome) => (area_de_trabalho()?, nome),
            Rastro::ArquivosDeProgramas(nome) => (pasta("ProgramFiles")?, nome),
            Rastro::ArquivosDeProgramasX86(nome) => (pasta("ProgramFiles(x86)")?, nome),
            Rastro::Dependencia(id) => {
                let pacotes = pasta("LOCALAPPDATA")?.join(r"Microsoft\WinGet\Packages");
                return Ok(pacotes.join(format!("{id}_Microsoft.Winget.Source_8wekyb3d8bbwe")));
            }
            Rastro::Credencial(_) | Rastro::Registro(_) => {
                return Err(io::Error::other("isto não é um arquivo"));
            }
        };
        Ok(base.join(nome))
    }
}

fn pasta(variavel: &str) -> io::Result<PathBuf> {
    env::var_os(variavel)
        .map(PathBuf::from)
        .filter(|caminho| caminho.is_absolute())
        .ok_or_else(|| io::Error::other(format!("a variável {variavel} não existe")))
}

/// Pergunta ao Windows, porque ela muda de lugar com o idioma e o OneDrive.
fn area_de_trabalho() -> io::Result<PathBuf> {
    let mut texto = null_mut();
    unsafe {
        let codigo = SHGetKnownFolderPath(&FOLDERID_Desktop, 0, null_mut(), &mut texto);
        let caminho = (codigo == 0).then(|| ler_utf16(texto));
        CoTaskMemFree(texto.cast());
        caminho
            .map(|caminho| Path::new(&caminho).to_path_buf())
            .ok_or_else(|| io::Error::other("não achei a Área de Trabalho"))
    }
}

/// Copia um texto UTF-16 terminado em zero.
unsafe fn ler_utf16(texto: *const u16) -> String {
    unsafe {
        let tamanho = (0..).take_while(|i| *texto.add(*i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(texto, tamanho))
    }
}

struct Credencial {
    nome: String,
    tipo: u32,
}

/// `github.com` acha `github.com/iker` e `github.com:iker`, mas não `github.company.com`.
fn credenciais(prefixo: &str) -> Vec<Credencial> {
    let filtro = utf16(&format!("{prefixo}*"));
    let mut quantidade = 0;
    let mut lista: *mut *mut CREDENTIALW = null_mut();
    unsafe {
        if CredEnumerateW(filtro.as_ptr(), 0, &mut quantidade, &mut lista) == 0 {
            return Vec::new();
        }
        let achadas = (0..quantidade as usize)
            .map(|i| &**lista.add(i))
            .map(|c| Credencial { nome: ler_utf16(c.TargetName), tipo: c.Type })
            .filter(|c| {
                let resto = c.nome.get(prefixo.len()..).unwrap_or_default();
                !resto.starts_with(|letra: char| letra.is_alphanumeric() || "-.".contains(letra))
            })
            .collect();
        CredFree(lista.cast::<std::ffi::c_void>());
        achadas
    }
}

fn apagar_credencial(credencial: &Credencial) -> io::Result<()> {
    let nome = utf16(&credencial.nome);
    match unsafe { CredDeleteW(nome.as_ptr(), credencial.tipo, 0) } {
        0 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod testes {
    use std::ptr::null_mut;

    use windows_sys::Win32::Security::Credentials::{
        CRED_PERSIST_SESSION, CRED_TYPE_GENERIC, CredWriteW,
    };

    use super::*;

    fn guardar(nome: &str) {
        let (mut alvo, mut conta) = (utf16(nome), utf16("teste"));
        let credencial = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: alvo.as_mut_ptr(),
            UserName: conta.as_mut_ptr(),
            Persist: CRED_PERSIST_SESSION,
            CredentialBlob: null_mut(),
            ..unsafe { std::mem::zeroed() }
        };
        assert_ne!(unsafe { CredWriteW(&credencial, 0) }, 0, "{}", io::Error::last_os_error());
    }

    #[test]
    fn apaga_so_as_credenciais_do_endereco() {
        const NOSSA: Rastro = Rastro::Credencial("ikersetup-teste:https://a.com");
        const DE_OUTRO: Rastro = Rastro::Credencial("ikersetup-teste:https://a.company.com");
        assert!(!NOSSA.existe());
        guardar("ikersetup-teste:https://a.com");
        guardar("ikersetup-teste:https://a.com:iker");
        guardar("ikersetup-teste:https://a.company.com");

        assert!(NOSSA.existe());
        NOSSA.apagar().unwrap();
        assert!(!NOSSA.existe());
        assert!(DE_OUTRO.existe(), "apagou a credencial de outro endereço");
        DE_OUTRO.apagar().unwrap();
        assert!(!DE_OUTRO.existe());
    }

    #[test]
    fn apaga_pasta_com_tudo_dentro_e_aceita_que_nao_exista() {
        const PASTA: Rastro = Rastro::Local(r"IkerSetup-teste-rastro");
        let dentro = PASTA.caminho().unwrap().join("a").join("b");
        fs::create_dir_all(&dentro).unwrap();
        let arquivo = dentro.join("só leitura.txt");
        fs::write(&arquivo, "x").unwrap();
        let mut permissoes = arquivo.metadata().unwrap().permissions();
        permissoes.set_readonly(true);
        fs::set_permissions(&arquivo, permissoes).unwrap();

        assert!(PASTA.existe());
        PASTA.apagar().unwrap();
        assert!(!PASTA.existe());
        PASTA.apagar().unwrap();
    }
}
