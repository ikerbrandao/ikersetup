//! Instalar e remover programas, venham do winget ou de outro lugar.

use std::{io, path::PathBuf};

use crate::{
    diario, processos,
    rastro::Rastro,
    rscode, sistema,
    winget::{self, Instalacao},
};

pub enum Origem {
    Winget(&'static str),
    /// Para quem publica a versão ARM num pacote separado.
    WingetPorProcessador {
        x64: &'static str,
        arm: &'static str,
    },
    RsCode,
}

pub struct Programa {
    pub origem: Origem,
    /// Se isto já existe, o programa está instalado mesmo que o winget não saiba.
    pub sinal: Option<Rastro>,
    /// Executáveis a fechar antes de remover, além dos que rodam das pastas em `rastros`.
    pub processos: &'static [&'static str],
    pub rastros: &'static [Rastro],
}

impl Programa {
    pub fn instalar(&self, item: &str) -> Result<Instalacao, String> {
        let falha = |erro| format!("não consegui anotar para o limpar: {erro}");
        // Os rastros são anotados antes, para o caso de a janela ser fechada no meio.
        let novos = self.rastros.iter().filter(|r| !r.existe()).map(Rastro::nome).collect();
        let nosso = diario::Programa::ler(item)
            .unwrap_or_default()
            .somar(diario::Programa { instalado: false, rastros: novos });
        nosso.anotar(item).map_err(falha)?;

        let instalacao = self.instalar_sem_anotar()?;
        if !matches!(instalacao, Instalacao::JaExistia) {
            diario::Programa { instalado: true, ..nosso }.anotar(item).map_err(falha)?;
        }
        Ok(instalacao)
    }

    fn instalar_sem_anotar(&self) -> Result<Instalacao, String> {
        if self.sinal.as_ref().is_some_and(Rastro::existe) {
            return Ok(Instalacao::JaExistia);
        }
        match self.winget() {
            Some(id) => winget::instalar(id),
            None if rscode::instalado() => Ok(Instalacao::JaExistia),
            None => rscode::instalar().map(|()| Instalacao::Nova),
        }
    }

    /// Remove o programa, se fomos nós que instalamos, e apaga os rastros que
    /// não existiam antes de nós. Devolve `false` se o winget já não o achou.
    pub fn remover(&self, item: &str, nosso: &diario::Programa) -> Result<bool, String> {
        let rastros: Vec<&Rastro> = self.rastros.iter().filter(|r| nosso.tem(r)).collect();
        // Pela pasta também: o Tor Browser, por exemplo, roda como firefox.exe.
        let pastas: Vec<PathBuf> = rastros.iter().filter_map(|r| r.caminho().ok()).collect();
        processos::fechar(|executavel| {
            let nome = executavel.file_name().unwrap_or_default();
            self.processos.iter().any(|processo| nome.eq_ignore_ascii_case(processo))
                || pastas.iter().any(|pasta| executavel.starts_with(pasta))
        });
        let achou = match self.winget() {
            _ if !nosso.instalado => true,
            Some(id) => winget::desinstalar(id)?,
            None => rscode::desinstalar().map(|()| true)?,
        };
        // Se um não sair, os outros ainda saem.
        let falhas: Vec<String> = rastros
            .iter()
            .filter_map(|rastro| sistema::insistir(|| rastro.apagar()).err())
            .map(|erro| erro.to_string())
            .collect();
        if !falhas.is_empty() {
            return Err(format!("não consegui apagar {}", falhas.join("; ")));
        }
        let saiu = match &self.sinal {
            Some(sinal) if nosso.instalado => {
                let sair = || match sinal.existe() {
                    true => Err(io::Error::other("continua instalado; remova em Configurações")),
                    false => Ok(true),
                };
                sistema::insistir(sair).map_err(|erro| erro.to_string())?
            }
            _ => achou,
        };
        diario::esquecer(item).map_err(|erro| erro.to_string())?;
        Ok(saiu)
    }

    /// O pacote no winget, ou `None` se o programa vem de outro lugar.
    fn winget(&self) -> Option<&'static str> {
        match self.origem {
            Origem::Winget(id) => Some(id),
            Origem::WingetPorProcessador { arm, .. } if sistema::processador_arm() => Some(arm),
            Origem::WingetPorProcessador { x64, .. } => Some(x64),
            Origem::RsCode => None,
        }
    }
}
