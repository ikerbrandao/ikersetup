//! Fechar programas abertos, para poder remover os arquivos deles.

use std::path::{Path, PathBuf};

use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::{
        ProcessStatus::EnumProcesses,
        Threading::{
            OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
            QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
        },
    },
};

/// Quanto esperar cada programa terminar, em milissegundos.
const ESPERA: u32 = 3000;

/// Fecha os programas cujo executável passa no teste. Os que o Windows não deixa
/// abrir (de outro usuário ou de administrador) ficam como estão.
pub fn fechar(qual: impl Fn(&Path) -> bool) {
    for id in abertos() {
        unsafe {
            let processo = OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE,
                0,
                id,
            );
            if processo.is_null() {
                continue;
            }
            if executavel(processo).is_some_and(|caminho| qual(&caminho))
                && TerminateProcess(processo, 1) != 0
            {
                WaitForSingleObject(processo, ESPERA);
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
