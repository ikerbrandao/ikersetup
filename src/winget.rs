//! Instalação e remoção de programas pelo winget, que já escolhe a versão mais
//! recente e a certa para o processador.

use std::{io, process::Command};

pub enum Instalacao {
    Nova,
    JaExistia,
    PrecisaReiniciar,
}

// https://github.com/microsoft/winget-cli/blob/master/doc/windows/package-manager/winget/returnCodes.md
const NAO_ENCONTRADO: u32 = 0x8A15_0014;
const SEM_ATUALIZACAO: u32 = 0x8A15_002B;
const JA_INSTALADO: u32 = 0x8A15_0061;
const REINICIE_PARA_CONCLUIR: u32 = 0x8A15_0109;
const CANCELADO: u32 = 0x8A15_010C;

/// Instala um pacote mostrando o progresso do próprio winget. O que já estiver
/// no computador fica como está, sem atualizar.
pub fn instalar(id: &str) -> Result<Instalacao, String> {
    match executar("install", id, &["--no-upgrade", "--accept-package-agreements"])? {
        0 => Ok(Instalacao::Nova),
        SEM_ATUALIZACAO | JA_INSTALADO => Ok(Instalacao::JaExistia),
        REINICIE_PARA_CONCLUIR => Ok(Instalacao::PrecisaReiniciar),
        CANCELADO => Err("instalação cancelada".to_string()),
        codigo => Err(falha(codigo)),
    }
}

/// Desinstala um pacote. Devolve `false` se o winget não o achou.
pub fn desinstalar(id: &str) -> Result<bool, String> {
    match executar("uninstall", id, &[])? {
        0 => Ok(true),
        NAO_ENCONTRADO => Ok(false),
        CANCELADO => Err("remoção cancelada".to_string()),
        codigo => Err(format!("{}; ou tente limpar de novo", falha(codigo))),
    }
}

/// Se o Windows ainda tem o pacote como instalado. Na dúvida, sim.
pub fn instalado(id: &str) -> bool {
    let saida = comando("list", id).output();
    saida.map_or(true, |saida| saida.status.code() != Some(NAO_ENCONTRADO as i32))
}

fn falha(codigo: u32) -> String {
    format!("falhou; para saber o motivo: winget error 0x{codigo:08X}")
}

fn comando(acao: &str, id: &str) -> Command {
    let mut winget = Command::new("winget");
    winget
        .args([acao, "--exact", "--id", id, "--source", "winget"])
        .args(["--disable-interactivity", "--accept-source-agreements"]);
    winget
}

fn executar(acao: &str, id: &str, opcoes: &[&str]) -> Result<u32, String> {
    let mut winget = comando(acao, id);
    let saida = winget.arg("--silent").args(opcoes).status().map_err(|erro| match erro.kind() {
        io::ErrorKind::NotFound => {
            "winget não encontrado; instale o \"Instalador de Aplicativo\" pela Microsoft Store"
                .to_string()
        }
        _ => format!("não consegui abrir o winget: {erro}"),
    })?;
    Ok(saida.code().unwrap_or(-1) as u32)
}
