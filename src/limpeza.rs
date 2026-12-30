//! O caminho de volta: desfaz o que foi aplicado, para devolver o computador.

use crate::{
    diario,
    itens::{Acao, Desfecho, ITENS, Item},
    navegador, sistema, teclas,
};

/// Se não sobrou nada a desfazer, apaga também o diário e as preferências.
pub fn encerrar() -> std::io::Result<()> {
    if ITENS.iter().any(|item| item.a_desfazer().is_some()) {
        return Ok(());
    }
    diario::encerrar()
}

impl Item {
    /// O que há para desfazer deste item, em palavras, ou `None` se nada.
    pub fn a_desfazer(&self) -> Option<&'static str> {
        match &self.acao {
            Acao::Teclas => teclas::instaladas().then_some("desligar e remover"),
            Acao::TemaEscuro | Acao::BarraCentralizada => {
                diario::ler(self.chave).map(|_| "voltar ao que era")
            }
            Acao::ChromePadrao => diario::ler(self.chave).map(|_| "voltar ao navegador de antes"),
            Acao::Programa(programa) => {
                let nosso = diario::Programa::ler(self.chave)?;
                let deixou = programa.rastros.iter().any(|r| nosso.tem(r) && r.existe());
                match (nosso.instalado, deixou) {
                    (true, _) => Some("desinstalar e apagar logins e dados"),
                    (false, true) => Some("já existia: só apagar logins e dados"),
                    (false, false) => None,
                }
            }
        }
    }

    pub fn desfazer(&self) -> Desfecho {
        self.tentar_desfazer().unwrap_or_else(Desfecho::Falhou)
    }

    fn tentar_desfazer(&self) -> Result<Desfecho, String> {
        let texto = |erro: std::io::Error| erro.to_string();
        match &self.acao {
            Acao::Teclas => teclas::desligar().map_err(texto)?,
            Acao::TemaEscuro => sistema::restaurar_tema(self.chave).map_err(texto)?,
            Acao::BarraCentralizada => sistema::restaurar_barra(self.chave).map_err(texto)?,
            Acao::Programa(programa) => {
                let nosso = diario::Programa::ler(self.chave).unwrap_or_default();
                if !programa.remover(self.chave, &nosso)? {
                    return Ok(Desfecho::Atencao(
                        "o winget não o achou; confira em Aplicativos instalados".to_string(),
                    ));
                }
            }
            Acao::ChromePadrao => {
                diario::esquecer(self.chave).map_err(texto)?;
                // Sem o Chrome, o Windows volta sozinho para o Edge.
                if navegador::chrome_instalado() && navegador::chrome_e_padrao() {
                    navegador::abrir_padroes()?;
                    return Ok(Desfecho::Atencao(
                        "escolha o navegador de antes nas Configurações que abriram".to_string(),
                    ));
                }
            }
        }
        Ok(Desfecho::Feito)
    }
}
