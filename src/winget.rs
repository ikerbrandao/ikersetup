//! Instalação de programas pelo winget.

use std::{io, process::Command};

pub enum Instalacao {
    Nova,
    JaExistia,
    PrecisaReiniciar,
}

// https://github.com/microsoft/winget-cli/blob/master/doc/windows/package-manager/winget/returnCodes.md
const SEM_ATUALIZACAO: u32 = 0x8A15_002B;
const JA_INSTALADO: u32 = 0x8A15_0061;
const REINICIE_PARA_CONCLUIR: u32 = 0x8A15_0109;
const CANCELADO: u32 = 0x8A15_010C;

/// Instala um pacote mostrando o progresso do próprio winget. O que já estiver
/// no computador fica como está, sem atualizar.
pub fn instalar(id: &str) -> Result<Instalacao, String> {
    let saida = Command::new("winget")
        .args(["install", "--exact", "--id", id, "--source", "winget"])
        .args(["--silent", "--no-upgrade", "--disable-interactivity"])
        .args(["--accept-package-agreements", "--accept-source-agreements"])
        .status()
        .map_err(|erro| match erro.kind() {
            io::ErrorKind::NotFound => {
                "winget não encontrado; instale o \"Instalador de Aplicativo\" pela Microsoft Store"
                    .to_string()
            }
            _ => format!("não consegui abrir o winget: {erro}"),
        })?;
    match saida.code().unwrap_or(-1) as u32 {
        0 => Ok(Instalacao::Nova),
        SEM_ATUALIZACAO | JA_INSTALADO => Ok(Instalacao::JaExistia),
        REINICIE_PARA_CONCLUIR => Ok(Instalacao::PrecisaReiniciar),
        CANCELADO => Err("instalação cancelada".to_string()),
        codigo => Err(format!("falhou; para saber o motivo: winget error 0x{codigo:08X}")),
    }
}
