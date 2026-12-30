//! Leitura e escrita do registro do Windows, só com o que o projeto usa.

use std::{io, ptr::null_mut};

use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
    System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, REG_DWORD, REG_SZ, RRF_RT_REG_DWORD,
        RRF_RT_REG_SZ, RegCloseKey, RegDeleteKeyValueW, RegDeleteTreeW, RegEnumValueW,
        RegGetValueW, RegOpenKeyExW, RegSetKeyValueW,
    },
};

use crate::utf16;

#[derive(Clone, Copy)]
pub enum Raiz {
    Usuario,
    Maquina,
}

impl Raiz {
    fn hkey(self) -> HKEY {
        match self {
            Raiz::Usuario => HKEY_CURRENT_USER,
            Raiz::Maquina => HKEY_LOCAL_MACHINE,
        }
    }
}

fn resultado(codigo: u32) -> io::Result<()> {
    match codigo {
        ERROR_SUCCESS => Ok(()),
        erro => Err(io::Error::from_raw_os_error(erro as i32)),
    }
}

pub fn ler_texto(raiz: Raiz, chave: &str, nome: &str) -> Option<String> {
    let (chave, nome) = (utf16(chave), utf16(nome));
    let mut dados = [0u16; 1024];
    let mut bytes = size_of_val(&dados) as u32;
    let codigo = unsafe {
        RegGetValueW(
            raiz.hkey(),
            chave.as_ptr(),
            nome.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            dados.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    // O tamanho devolvido inclui o zero final.
    let fim = (bytes as usize / 2).saturating_sub(1);
    (codigo == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&dados[..fim]))
}

pub fn ler_dword(raiz: Raiz, chave: &str, nome: &str) -> Option<u32> {
    let (chave, nome) = (utf16(chave), utf16(nome));
    let mut valor = 0u32;
    let mut bytes = size_of::<u32>() as u32;
    let codigo = unsafe {
        RegGetValueW(
            raiz.hkey(),
            chave.as_ptr(),
            nome.as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&raw mut valor).cast(),
            &mut bytes,
        )
    };
    (codigo == ERROR_SUCCESS).then_some(valor)
}

/// Grava em HKEY_CURRENT_USER, criando a chave se ela não existir.
pub fn gravar_texto(chave: &str, nome: &str, valor: &str) -> io::Result<()> {
    let valor = utf16(valor);
    gravar(chave, nome, REG_SZ, valor.as_ptr().cast(), size_of_val(&valor[..]))
}

/// Grava em HKEY_CURRENT_USER, criando a chave se ela não existir.
pub fn gravar_dword(chave: &str, nome: &str, valor: u32) -> io::Result<()> {
    gravar(chave, nome, REG_DWORD, (&raw const valor).cast(), size_of::<u32>())
}

fn gravar(chave: &str, nome: &str, tipo: u32, dados: *const u8, bytes: usize) -> io::Result<()> {
    let (chave, nome) = (utf16(chave), utf16(nome));
    resultado(unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            chave.as_ptr(),
            nome.as_ptr(),
            tipo,
            dados.cast(),
            bytes as u32,
        )
    })
}

/// Apaga um valor de HKEY_CURRENT_USER. Não existir conta como sucesso.
pub fn apagar(chave: &str, nome: &str) -> io::Result<()> {
    let (chave, nome) = (utf16(chave), utf16(nome));
    match unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, chave.as_ptr(), nome.as_ptr()) } {
        ERROR_FILE_NOT_FOUND => Ok(()),
        codigo => resultado(codigo),
    }
}

/// Se existe esta chave em HKEY_CURRENT_USER.
pub fn existe(chave: &str) -> bool {
    let chave = utf16(chave);
    let mut aberta = null_mut();
    unsafe {
        RegOpenKeyExW(HKEY_CURRENT_USER, chave.as_ptr(), 0, KEY_READ, &mut aberta) == ERROR_SUCCESS
            && RegCloseKey(aberta) == ERROR_SUCCESS
    }
}

/// Apaga uma chave de HKEY_CURRENT_USER com tudo dentro. Não existir conta como sucesso.
pub fn apagar_chave(chave: &str) -> io::Result<()> {
    let chave = utf16(chave);
    match unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, chave.as_ptr()) } {
        ERROR_FILE_NOT_FOUND => Ok(()),
        codigo => resultado(codigo),
    }
}

/// Nomes de todos os valores de uma chave (vazio se ela não existir).
pub fn nomes(raiz: Raiz, chave: &str) -> Vec<String> {
    let chave = utf16(chave);
    let mut aberta: HKEY = null_mut();
    let mut nomes = Vec::new();
    unsafe {
        if RegOpenKeyExW(raiz.hkey(), chave.as_ptr(), 0, KEY_READ, &mut aberta) != ERROR_SUCCESS {
            return nomes;
        }
        for indice in 0.. {
            let mut nome = [0u16; 512];
            let mut tamanho = nome.len() as u32;
            let codigo = RegEnumValueW(
                aberta,
                indice,
                nome.as_mut_ptr(),
                &mut tamanho,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
            );
            if codigo != ERROR_SUCCESS {
                break;
            }
            nomes.push(String::from_utf16_lossy(&nome[..tamanho as usize]));
        }
        RegCloseKey(aberta);
    }
    nomes
}
