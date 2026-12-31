//! Instalar e remover programas, venham do winget ou de outro lugar.

use std::path::{Path, PathBuf};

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

/// Como o programa sai do computador.
pub enum Remocao {
    /// Pelo mesmo caminho por onde veio.
    PelaOrigem,
    /// Pela origem, mas só quando estes executáveis terminarem: é o programa se
    /// atualizando, o que impede a remoção e o abre de novo no fim.
    PelaOrigemDepoisDe(&'static [&'static str]),
    /// Por este desinstalador. Quando o winget o chama, ele abre um assistente
    /// esperando cliques, e o winget diz que deu certo.
    Desinstalador(Rastro),
    /// É só uma pasta, que está em `rastros`; nem o Windows sabe que ele existe.
    Pasta(Rastro),
}

pub struct Programa {
    pub origem: Origem,
    pub remocao: Remocao,
    /// Executáveis a fechar antes de remover, além dos que rodam das pastas em `rastros`
    /// ou da pasta do desinstalador.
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
        // Vale mais que a palavra do winget, que não conhece o Tor Browser nem um
        // Firefox em outro idioma, e instalaria por cima do que é do dono.
        if let Remocao::Desinstalador(sinal) | Remocao::Pasta(sinal) = &self.remocao
            && sinal.existe()
        {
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
        let deste = self.processos_dele(nosso);
        if let Remocao::PelaOrigemDepoisDe(atualizadores) = &self.remocao
            && nosso.instalado
        {
            processos::esperar(atualizadores);
        }
        processos::fechar(&deste);
        let achou = match (&self.remocao, self.winget()) {
            _ if !nosso.instalado => true,
            (Remocao::Pasta(_), _) => true,
            (Remocao::Desinstalador(desinstalador), id) => {
                let caminho = desinstalador.caminho().map_err(|erro| erro.to_string())?;
                processos::desinstalar(&caminho)?;
                if caminho.exists() {
                    if id.is_some_and(winget::instalado) {
                        return Err("o desinstalador terminou sem remover o programa".to_string());
                    }
                    processos::apagar_desinstalador(&caminho)?;
                }
                true
            }
            (Remocao::PelaOrigem | Remocao::PelaOrigemDepoisDe(_), Some(id)) => {
                winget::desinstalar(id)?
            }
            (Remocao::PelaOrigem | Remocao::PelaOrigemDepoisDe(_), None) => {
                rscode::desinstalar().map(|()| true)?
            }
        };
        // O desinstalador do Firefox abre o próprio Firefox, que recriaria o perfil.
        processos::fechar(&deste);
        // Se um não sair, os outros ainda saem.
        let falhas: Vec<String> = rastros
            .iter()
            .filter_map(|rastro| sistema::insistir(|| rastro.apagar()).err())
            .map(|erro| erro.to_string())
            .collect();
        if !falhas.is_empty() {
            return Err(format!("não consegui apagar {}", falhas.join("; ")));
        }
        diario::esquecer(item).map_err(|erro| erro.to_string())?;
        Ok(achou)
    }

    /// O teste que reconhece os processos do programa, pelo nome e pelo caminho.
    pub fn processos_dele(&self, nosso: &diario::Programa) -> impl Fn(&str, &Path) -> bool + use<> {
        // Pela pasta também: o Tor Browser, por exemplo, roda como firefox.exe.
        let rastros = self.rastros.iter().filter(|r| nosso.tem(r));
        let mut pastas: Vec<PathBuf> = rastros.filter_map(|r| r.caminho().ok()).collect();
        if let Remocao::Desinstalador(desinstalador) = &self.remocao
            && let Some(pasta) =
                desinstalador.caminho().ok().and_then(|c| c.parent().map(Path::to_path_buf))
        {
            pastas.push(pasta);
        }
        let processos = self.processos;
        move |nome, executavel| {
            processos.iter().any(|processo| nome.eq_ignore_ascii_case(processo))
                || pastas.iter().any(|pasta| executavel.starts_with(pasta))
        }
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
