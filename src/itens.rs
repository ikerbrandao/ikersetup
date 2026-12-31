//! Tudo o que o Iker Setup sabe fazer. Para incluir um programa, basta um item
//! novo em [`ITENS`] com o ID dele no winget (`winget search nome`).

use crate::{
    diario, navegador,
    programas::{Origem, Programa, Remocao},
    rastro::Rastro::{
        AreaDeTrabalho, ArquivosDeProgramas, ArquivosDeProgramasX86, Credencial, Dependencia,
        Local, Registro, Roaming, Usuario,
    },
    sistema, teclas,
    winget::Instalacao,
};

pub enum Acao {
    TemaEscuro,
    BarraCentralizada,
    Programa(Programa),
    ChromePadrao,
    Teclas,
}

pub struct Item {
    /// Nome usado em `ikersetup aplicar <chave>` e no diário.
    pub chave: &'static str,
    pub grupo: &'static str,
    pub nome: &'static str,
    pub nota: &'static str,
    pub acao: Acao,
}

pub const OPCIONAIS: &str = "Opcionais";

const fn item(
    chave: &'static str,
    grupo: &'static str,
    nome: &'static str,
    nota: &'static str,
    acao: Acao,
) -> Item {
    Item { chave, grupo, nome, nota, acao }
}

const fn programa(
    chave: &'static str,
    grupo: &'static str,
    nome: &'static str,
    programa: Programa,
) -> Item {
    item(chave, grupo, nome, "", Acao::Programa(programa))
}

pub static ITENS: [Item; 16] = [
    item("tema", "Windows", "Tema escuro", "", Acao::TemaEscuro),
    item("barra", "Windows", "Barra de tarefas centralizada", "", Acao::BarraCentralizada),
    programa(
        "chrome",
        "Programas",
        "Google Chrome",
        Programa {
            origem: Origem::Winget("Google.Chrome"),
            remocao: Remocao::PelaOrigem,
            processos: &["chrome.exe"],
            rastros: &[Local(r"Google\Chrome"), Local(r"Google\Chrome\User Data")],
        },
    ),
    item(
        "chrome-padrao",
        "Programas",
        "Chrome como navegador padrão",
        "pede um clique seu no final",
        Acao::ChromePadrao,
    ),
    programa(
        "gh",
        "Programas",
        "GitHub CLI",
        Programa {
            origem: Origem::Winget("GitHub.cli"),
            remocao: Remocao::PelaOrigem,
            processos: &["gh.exe"],
            rastros: &[
                Roaming("GitHub CLI"),
                Local("GitHub CLI"),
                Usuario(".gitconfig"),
                Credencial("gh:github.com"),
                Credencial("git:https://github.com"),
            ],
        },
    ),
    programa(
        "claude-code",
        "Programas",
        "Claude Code",
        Programa {
            origem: Origem::Winget("Anthropic.ClaudeCode"),
            remocao: Remocao::PelaOrigem,
            processos: &["claude.exe"],
            rastros: &[Usuario(".claude"), Usuario(".claude.json")],
        },
    ),
    programa(
        "claude",
        "Programas",
        "Claude (aplicativo)",
        Programa {
            origem: Origem::Winget("Anthropic.Claude"),
            remocao: Remocao::PelaOrigem,
            processos: &["claude.exe"],
            rastros: &[
                Roaming("Claude"),
                Local("Claude"),
                Local("AnthropicClaude"),
                Local("SquirrelTemp"),
            ],
        },
    ),
    programa(
        "rscode",
        "Programas",
        "RS Code",
        Programa {
            origem: Origem::RsCode,
            remocao: Remocao::PelaOrigem,
            processos: &["rscode.exe"],
            rastros: &[
                Usuario(".rscode"),
                Usuario(".vscode-gpui-shared"),
                Local(r"Programs\RSCode"),
            ],
        },
    ),
    item("teclas", "Teclado", "Teclas inteligentes", "( ) [ ] { } \" \" ' '", Acao::Teclas),
    programa(
        "firefox",
        OPCIONAIS,
        "Firefox",
        Programa {
            origem: Origem::Winget("Mozilla.Firefox.pt-BR"),
            remocao: Remocao::Desinstalador(ArquivosDeProgramas(
                r"Mozilla Firefox\uninstall\helper.exe",
            )),
            processos: &["firefox.exe"],
            rastros: &[
                Roaming("Mozilla"),
                Local("Mozilla"),
                Roaming(r"Mozilla\Firefox"),
                Local(r"Mozilla\Firefox"),
            ],
        },
    ),
    programa(
        "tor",
        OPCIONAIS,
        "Tor Browser",
        Programa {
            origem: Origem::Winget("TorProject.TorBrowser"),
            remocao: Remocao::Pasta(AreaDeTrabalho("Tor Browser")),
            processos: &[],
            rastros: &[AreaDeTrabalho("Tor Browser")],
        },
    ),
    programa(
        "codex",
        OPCIONAIS,
        "Codex (OpenAI)",
        Programa {
            origem: Origem::Winget("OpenAI.Codex"),
            remocao: Remocao::PelaOrigem,
            processos: &["codex.exe"],
            rastros: &[Usuario(".codex"), Dependencia("BurntSushi.ripgrep.MSVC")],
        },
    ),
    programa(
        "steam",
        OPCIONAIS,
        "Steam",
        Programa {
            origem: Origem::Winget("Valve.Steam"),
            remocao: Remocao::Desinstalador(ArquivosDeProgramasX86(r"Steam\uninstall.exe")),
            processos: &[],
            rastros: &[
                ArquivosDeProgramasX86("Steam"),
                Local("Steam"),
                Registro(r"Software\Valve\Steam"),
            ],
        },
    ),
    programa(
        "epic",
        OPCIONAIS,
        "Epic Games",
        Programa {
            origem: Origem::Winget("EpicGames.EpicGamesLauncher"),
            remocao: Remocao::PelaOrigemDepoisDe(&[
                "EpicGamesUpdater.exe",
                "EpicOnlineServicesInstaller.exe",
            ]),
            processos: &["EpicGamesLauncher.exe", "EpicWebHelper.exe"],
            rastros: &[
                Local("EpicGamesLauncher"),
                Local("Epic Games"),
                Registro(r"Software\Epic Games"),
            ],
        },
    ),
    programa(
        "discord",
        OPCIONAIS,
        "Discord",
        Programa {
            origem: Origem::WingetPorProcessador {
                x64: "Discord.Discord",
                arm: "Discord.Discord.arm64",
            },
            remocao: Remocao::PelaOrigem,
            processos: &["Discord.exe"],
            rastros: &[
                Roaming("discord"),
                Local("Discord"),
                Local("SquirrelTemp"),
                AreaDeTrabalho("Discord.lnk"),
            ],
        },
    ),
    programa(
        "obs",
        OPCIONAIS,
        "OBS Studio",
        Programa {
            origem: Origem::Winget("OBSProject.OBSStudio"),
            remocao: Remocao::Desinstalador(ArquivosDeProgramas(r"obs-studio\uninstall.exe")),
            processos: &[],
            rastros: &[Roaming("obs-studio")],
        },
    ),
];

pub enum Desfecho {
    Feito,
    JaEstava,
    /// Deu certo, ou quase: falta algo que só a pessoa pode fazer.
    Atencao(String),
    Falhou(String),
}

impl Item {
    pub fn opcional(&self) -> bool {
        self.grupo == OPCIONAIS
    }

    pub fn aplicar(&self) -> Desfecho {
        self.tentar().unwrap_or_else(Desfecho::Falhou)
    }

    fn tentar(&self) -> Result<Desfecho, String> {
        match &self.acao {
            Acao::TemaEscuro if sistema::tema_escuro_ativo() => return Ok(Desfecho::JaEstava),
            Acao::TemaEscuro => {
                sistema::ativar_tema_escuro(self.chave).map_err(|e| e.to_string())?;
            }
            Acao::BarraCentralizada if !sistema::windows_11() => {
                return Ok(Desfecho::Atencao("só existe no Windows 11".to_string()));
            }
            Acao::BarraCentralizada if sistema::barra_centralizada() => {
                return Ok(Desfecho::JaEstava);
            }
            Acao::BarraCentralizada => {
                sistema::centralizar_barra(self.chave).map_err(|e| e.to_string())?;
            }
            Acao::Programa(Programa { origem: Origem::RsCode, .. })
                if sistema::processador_arm() =>
            {
                return Ok(Desfecho::Atencao("ainda não tem versão para Windows ARM".to_string()));
            }
            Acao::Programa(programa) => match programa.instalar(self.chave)? {
                Instalacao::Nova => {}
                Instalacao::JaExistia => return Ok(Desfecho::JaEstava),
                Instalacao::PrecisaReiniciar => {
                    return Ok(Desfecho::Atencao(
                        "reinicie o computador para concluir".to_string(),
                    ));
                }
            },
            Acao::ChromePadrao if !navegador::chrome_instalado() => {
                return Err("o Chrome não está instalado".to_string());
            }
            Acao::ChromePadrao if navegador::chrome_e_padrao() => return Ok(Desfecho::JaEstava),
            Acao::ChromePadrao => {
                navegador::abrir_configuracoes()?;
                if !crate::ui::esperar_clique(navegador::chrome_e_padrao) {
                    return Ok(Desfecho::Atencao("falta clicar em \"Definir padrão\"".to_string()));
                }
                diario::anotar(self.chave, &["trocado".to_string()]).map_err(|e| e.to_string())?;
            }
            // Mesmo já ligadas, refaz: é assim que uma versão nova entra no lugar.
            Acao::Teclas => teclas::ligar().map_err(|e| e.to_string())?,
        }
        Ok(Desfecho::Feito)
    }
}
