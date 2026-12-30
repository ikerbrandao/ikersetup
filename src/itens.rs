//! Tudo o que o Iker Setup sabe fazer. Para incluir um programa, basta uma
//! linha nova em [`ITENS`] com o ID dele no winget (`winget search nome`).

use crate::{navegador, rscode, sistema, teclas, winget};

pub enum Acao {
    TemaEscuro,
    BarraCentralizada,
    Winget(&'static str),
    RsCode,
    ChromePadrao,
    Teclas,
}

pub struct Item {
    /// Nome usado em `ikersetup aplicar <chave>`.
    pub chave: &'static str,
    pub grupo: &'static str,
    pub nome: &'static str,
    pub nota: &'static str,
    pub acao: Acao,
}

const fn item(
    chave: &'static str,
    grupo: &'static str,
    nome: &'static str,
    nota: &'static str,
    acao: Acao,
) -> Item {
    Item { chave, grupo, nome, nota, acao }
}

pub const ITENS: [Item; 9] = [
    item("tema", "Windows", "Tema escuro", "", Acao::TemaEscuro),
    item("barra", "Windows", "Barra de tarefas centralizada", "", Acao::BarraCentralizada),
    item("chrome", "Programas", "Google Chrome", "", Acao::Winget("Google.Chrome")),
    item(
        "chrome-padrao",
        "Programas",
        "Chrome como navegador padrão",
        "pede um clique seu no final",
        Acao::ChromePadrao,
    ),
    item("gh", "Programas", "GitHub CLI", "", Acao::Winget("GitHub.cli")),
    item("claude-code", "Programas", "Claude Code", "", Acao::Winget("Anthropic.ClaudeCode")),
    item("claude", "Programas", "Claude (aplicativo)", "", Acao::Winget("Anthropic.Claude")),
    item("rscode", "Programas", "RS Code", "", Acao::RsCode),
    item("teclas", "Teclado", "Teclas inteligentes", "( ) [ ] { } \" \" ' '", Acao::Teclas),
];

pub enum Desfecho {
    Feito,
    JaEstava,
    /// Deu certo, ou quase: falta algo que só a pessoa pode fazer.
    Atencao(String),
    Falhou(String),
}

impl Item {
    pub fn aplicar(&self) -> Desfecho {
        self.tentar().unwrap_or_else(Desfecho::Falhou)
    }

    fn tentar(&self) -> Result<Desfecho, String> {
        match self.acao {
            Acao::TemaEscuro if sistema::tema_escuro_ativo() => return Ok(Desfecho::JaEstava),
            Acao::TemaEscuro => sistema::ativar_tema_escuro().map_err(|e| e.to_string())?,
            Acao::BarraCentralizada if !sistema::windows_11() => {
                return Ok(Desfecho::Atencao("só existe no Windows 11".to_string()));
            }
            Acao::BarraCentralizada if sistema::barra_centralizada() => {
                return Ok(Desfecho::JaEstava);
            }
            Acao::BarraCentralizada => sistema::centralizar_barra().map_err(|e| e.to_string())?,
            Acao::Winget(id) => match winget::instalar(id)? {
                winget::Instalacao::Nova => {}
                winget::Instalacao::JaExistia => return Ok(Desfecho::JaEstava),
                winget::Instalacao::PrecisaReiniciar => {
                    return Ok(Desfecho::Atencao(
                        "reinicie o computador para concluir".to_string(),
                    ));
                }
            },
            Acao::RsCode if rscode::instalado() => return Ok(Desfecho::JaEstava),
            Acao::RsCode if sistema::processador_arm() => {
                return Ok(Desfecho::Atencao("ainda não tem versão para Windows ARM".to_string()));
            }
            Acao::RsCode => rscode::instalar()?,
            Acao::ChromePadrao if !navegador::chrome_instalado() => {
                return Err("o Chrome não está instalado".to_string());
            }
            Acao::ChromePadrao if navegador::chrome_e_padrao() => return Ok(Desfecho::JaEstava),
            Acao::ChromePadrao => {
                navegador::abrir_configuracoes()?;
                if !crate::ui::esperar_clique(navegador::chrome_e_padrao) {
                    return Ok(Desfecho::Atencao("falta clicar em \"Definir padrão\"".to_string()));
                }
            }
            // Mesmo já ligadas, refaz: é assim que uma versão nova entra no lugar.
            Acao::Teclas => teclas::ligar().map_err(|e| e.to_string())?,
        }
        Ok(Desfecho::Feito)
    }
}
