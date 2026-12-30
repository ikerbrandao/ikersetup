//! Os pares que as teclas inteligentes fecham sozinhas, e quais estão ligados.

use std::io;

use crate::registro::{self, Raiz};

const CHAVE: &str = r"Software\IkerSetup";
const VALOR: &str = "Pares";

pub struct Par {
    pub abre: char,
    pub fecha: char,
    pub nome: &'static str,
}

pub const PARES: [Par; 5] = [
    Par { abre: '(', fecha: ')', nome: "parênteses" },
    Par { abre: '[', fecha: ']', nome: "colchetes" },
    Par { abre: '{', fecha: '}', nome: "chaves" },
    Par { abre: '"', fecha: '"', nome: "aspas duplas" },
    Par { abre: '\'', fecha: '\'', nome: "aspas simples" },
];

/// Quais pares estão ligados, na ordem de [`PARES`]. Sem nada salvo, todos.
pub fn ligados() -> [bool; PARES.len()] {
    interpretar(registro::ler_texto(Raiz::Usuario, CHAVE, VALOR).as_deref())
}

pub fn salvar(ligados: &[bool; PARES.len()]) -> io::Result<()> {
    registro::gravar_texto(CHAVE, VALOR, &serializar(ligados))
}

fn interpretar(salvo: Option<&str>) -> [bool; PARES.len()] {
    PARES.each_ref().map(|par| salvo.is_none_or(|texto| texto.contains(par.abre)))
}

fn serializar(ligados: &[bool; PARES.len()]) -> String {
    PARES.iter().zip(ligados).filter(|(_, ligado)| **ligado).map(|(par, _)| par.abre).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sem_configuracao_liga_tudo() {
        assert_eq!(interpretar(None), [true; 5]);
    }

    #[test]
    fn ida_e_volta() {
        for ligados in [[true; 5], [false; 5], [true, false, true, false, true]] {
            assert_eq!(interpretar(Some(&serializar(&ligados))), ligados);
        }
    }
}
