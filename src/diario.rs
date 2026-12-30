//! Anota o que o Iker Setup mudou, para o `limpar` desfazer só isso.
//!
//! Cada item vira um valor de texto em `HKCU\Software\IkerSetup\Feito`, com
//! partes separadas por `|`.

use std::io;

use crate::{
    rastro::Rastro,
    registro::{self, Raiz},
};

const TUDO: &str = r"Software\IkerSetup";
const FEITO: &str = r"Software\IkerSetup\Feito";
const INSTALADO: &str = "instalado";

pub fn ler(item: &str) -> Option<Vec<String>> {
    registro::ler_texto(Raiz::Usuario, FEITO, item)
        .map(|texto| texto.split('|').map(str::to_string).collect())
}

pub fn anotar(item: &str, partes: &[String]) -> io::Result<()> {
    registro::gravar_texto(FEITO, item, &partes.join("|"))
}

pub fn esquecer(item: &str) -> io::Result<()> {
    registro::apagar(FEITO, item)
}

/// Apaga o diário e as preferências.
pub fn encerrar() -> io::Result<()> {
    registro::apagar_chave(TUDO)
}

/// O que é nosso num programa.
#[derive(Debug, Default, PartialEq)]
pub struct Programa {
    /// Fomos nós que instalamos.
    pub instalado: bool,
    /// Rastros que não existiam antes de nós.
    pub rastros: Vec<String>,
}

impl Programa {
    pub fn ler(item: &str) -> Option<Self> {
        ler(item).map(|partes| Self::interpretar(&partes))
    }

    fn interpretar(partes: &[String]) -> Self {
        let (instalado, rastros): (Vec<_>, Vec<_>) =
            partes.iter().filter(|p| !p.is_empty()).cloned().partition(|p| p == INSTALADO);
        Self { instalado: !instalado.is_empty(), rastros }
    }

    /// Soma ao que já estava anotado: aplicar de novo não faz esquecer nada.
    pub fn somar(mut self, novo: Self) -> Self {
        self.instalado |= novo.instalado;
        for rastro in novo.rastros {
            if !self.rastros.contains(&rastro) {
                self.rastros.push(rastro);
            }
        }
        self
    }

    pub fn anotar(&self, item: &str) -> io::Result<()> {
        let instalado = self.instalado.then(|| INSTALADO.to_string());
        let partes: Vec<String> = instalado.into_iter().chain(self.rastros.clone()).collect();
        anotar(item, &partes)
    }

    pub fn tem(&self, rastro: &Rastro) -> bool {
        self.rastros.contains(&rastro.nome())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn programa(instalado: bool, rastros: &[&str]) -> Programa {
        Programa { instalado, rastros: rastros.iter().map(|r| r.to_string()).collect() }
    }

    #[test]
    fn aplicar_de_novo_nao_esquece_nem_repete() {
        let antes = programa(true, &["local:A", "roaming:B"]);
        let depois = antes.somar(programa(false, &["roaming:B", "usuario:C"]));
        assert_eq!(depois, programa(true, &["local:A", "roaming:B", "usuario:C"]));
    }

    #[test]
    fn interpreta_o_que_foi_salvo() {
        let partes = |texto: &str| texto.split('|').map(str::to_string).collect::<Vec<_>>();
        assert_eq!(
            Programa::interpretar(&partes("instalado|local:A")),
            programa(true, &["local:A"])
        );
        assert_eq!(Programa::interpretar(&partes("local:A")), programa(false, &["local:A"]));
        assert_eq!(Programa::interpretar(&partes("")), programa(false, &[]));
    }
}
