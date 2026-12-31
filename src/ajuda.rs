//! O texto do `ikersetup /ajuda`, que também abre no menu com a tecla `/`.

use crate::itens::ITENS;

const COMANDOS: &str = "\
Comandos
  ikersetup                     abre o menu
  ikersetup aplicar             aplica tudo, menos os opcionais
  ikersetup aplicar <itens>     aplica só estes itens (lista abaixo)
  ikersetup limpar              desfaz o que ele fez neste computador
  ikersetup limpar --sim        o mesmo, sem perguntar
  ikersetup teclas              gerencia as teclas inteligentes
  ikersetup teclas ligar        liga, e inicia com o Windows
  ikersetup teclas desligar     desliga e remove deste computador
  ikersetup teclas status       diz se estão ligadas
  ikersetup --version           mostra a versão
  ikersetup /ajuda              mostra esta ajuda";

/// Montada a partir de [`ITENS`], para nunca esquecer um item novo.
pub fn texto() -> String {
    let chaves = |opcionais: bool| {
        let itens = ITENS.iter().filter(|item| item.opcional() == opcionais);
        itens.map(|item| item.chave).collect::<Vec<_>>().join(" ")
    };
    format!("{COMANDOS}\n\nItens\n  {}\n  opcionais: {}", chaves(false), chaves(true))
}
