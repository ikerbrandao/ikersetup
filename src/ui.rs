//! As telas no terminal.

use std::{
    io::{self, Write, stdout},
    time::Duration,
};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute, queue,
    style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor},
    terminal::{
        self, Clear, ClearType, DisableLineWrap, EnableLineWrap, EnterAlternateScreen,
        LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
    },
};

use crate::{
    banner::{self, BANNER},
    itens::{Acao, Desfecho, ITENS},
    pares::{self, PARES},
    teclas,
};

const DESTAQUE: Color = Color::Cyan;
const APAGADO: Color = Color::DarkGrey;
/// Linhas que o menu ocupa abaixo da arte de abertura.
const ALTURA_DO_MENU: u16 = 21;

/// Lê o teclado tecla a tecla enquanto existir, e devolve o terminal ao normal
/// quando sai de escopo, mesmo em caso de erro.
struct Teclado;

impl Teclado {
    fn ler() -> io::Result<Self> {
        enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for Teclado {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
    }
}

/// Tela separada, que some sem deixar rastro no histórico do terminal.
struct Tela(#[allow(dead_code)] Teclado);

impl Tela {
    fn abrir() -> io::Result<Self> {
        let teclado = Teclado::ler()?;
        // Em janela estreita, cortar uma linha estraga menos que quebrá-la.
        execute!(stdout(), EnterAlternateScreen, DisableLineWrap, Hide)?;
        Ok(Self(teclado))
    }
}

impl Drop for Tela {
    fn drop(&mut self) {
        let _ = execute!(stdout(), Show, EnableLineWrap, LeaveAlternateScreen);
    }
}

/// A tecla apertada, se o evento for esse. Ctrl+C vale como Esc.
fn tecla_apertada(evento: &Event) -> Option<KeyCode> {
    match evento {
        Event::Key(tecla) if tecla.kind != KeyEventKind::Release => {
            let ctrl_c =
                tecla.code == KeyCode::Char('c') && tecla.modifiers.contains(KeyModifiers::CONTROL);
            Some(if ctrl_c { KeyCode::Esc } else { tecla.code })
        }
        _ => None,
    }
}

/// Espera a próxima tecla (ou mudança no tamanho da janela, que dá `None`).
fn proxima_tecla() -> io::Result<Option<KeyCode>> {
    loop {
        let evento = event::read()?;
        let tecla = tecla_apertada(&evento);
        if tecla.is_some() || matches!(evento, Event::Resize(..)) {
            return Ok(tecla);
        }
    }
}

/// Uma linha de caixa de seleção.
fn caixa(
    saida: &mut impl Write,
    foco: bool,
    marcada: bool,
    nome: &str,
    nota: &str,
) -> io::Result<()> {
    queue!(
        saida,
        SetForegroundColor(DESTAQUE),
        Print(if foco { "  > " } else { "    " }),
        SetForegroundColor(if marcada { DESTAQUE } else { APAGADO }),
        Print(if marcada { "[x] " } else { "[ ] " }),
        ResetColor,
    )?;
    if foco {
        queue!(saida, SetAttribute(Attribute::Bold))?;
    }
    queue!(saida, Print(format!("{nome:<32}")), SetAttribute(Attribute::Reset))?;
    linha(saida, APAGADO, nota)
}

/// Escreve o texto, limpa o que sobrou da tela anterior e desce uma linha.
fn linha(saida: &mut impl Write, cor: Color, texto: &str) -> io::Result<()> {
    queue!(
        saida,
        SetForegroundColor(cor),
        Print(texto),
        ResetColor,
        Clear(ClearType::UntilNewLine),
        Print("\r\n")
    )
}

/// A arte de abertura, ou só o nome quando a janela é pequena demais para ela.
fn abertura(saida: &mut impl Write, linhas_abaixo: u16) -> io::Result<()> {
    let (largura, altura) = terminal::size().unwrap_or((80, 30));
    linha(saida, DESTAQUE, "")?;
    if usize::from(largura) > banner::LARGURA + 2 && altura > linhas_abaixo + BANNER.len() as u16 {
        for texto in BANNER {
            linha(saida, DESTAQUE, &format!("  {texto}"))?;
        }
    } else {
        linha(saida, DESTAQUE, "  IKER SETUP")?;
    }
    linha(saida, APAGADO, &format!("  v{}", env!("CARGO_PKG_VERSION")))
}

/// Mostra o menu com tudo marcado. Devolve os índices escolhidos em [`ITENS`],
/// ou `None` se a pessoa saiu sem instalar.
pub fn menu() -> io::Result<Option<Vec<usize>>> {
    let mut marcados = [true; ITENS.len()];
    let mut foco = 0;
    let _tela = Tela::abrir()?;
    loop {
        desenhar_menu(&marcados, foco)?;
        match proxima_tecla()? {
            Some(KeyCode::Up) => foco = (foco + ITENS.len() - 1) % ITENS.len(),
            Some(KeyCode::Down) => foco = (foco + 1) % ITENS.len(),
            Some(KeyCode::Char(' ')) => marcados[foco] = !marcados[foco],
            Some(KeyCode::Char('a' | 'A')) => {
                marcados = [!marcados.iter().all(|marcado| *marcado); ITENS.len()];
            }
            Some(KeyCode::Char('t' | 'T')) => navegar_teclas()?,
            Some(KeyCode::Enter) if marcados.contains(&true) => {
                return Ok(Some((0..ITENS.len()).filter(|i| marcados[*i]).collect()));
            }
            Some(KeyCode::Esc) => return Ok(None),
            _ => {}
        }
    }
}

fn desenhar_menu(marcados: &[bool; ITENS.len()], foco: usize) -> io::Result<()> {
    let mut saida = stdout().lock();
    queue!(saida, MoveTo(0, 0))?;
    abertura(&mut saida, ALTURA_DO_MENU)?;
    let mut grupo = "";
    for (i, item) in ITENS.iter().enumerate() {
        if item.grupo != grupo {
            grupo = item.grupo;
            linha(&mut saida, APAGADO, "")?;
            linha(&mut saida, Color::Reset, &format!("  {grupo}"))?;
        }
        caixa(&mut saida, i == foco, marcados[i], item.nome, item.nota)?;
    }
    linha(&mut saida, APAGADO, "")?;
    let botao = match marcados.iter().filter(|marcado| **marcado).count() {
        0 => "  Marque pelo menos um item".to_string(),
        1 => "  Enter  aplicar 1 item".to_string(),
        total => format!("  Enter  aplicar {total} itens"),
    };
    linha(&mut saida, DESTAQUE, &botao)?;
    queue!(
        saida,
        SetForegroundColor(APAGADO),
        Print("  ↑↓ mover   Espaço marcar   A todos/nenhum   T teclas inteligentes   Esc sair"),
        ResetColor,
        Clear(ClearType::FromCursorDown)
    )?;
    saida.flush()
}

/// Tela de gerenciamento das teclas inteligentes. Cada mudança vale na hora.
pub fn tela_teclas() -> io::Result<()> {
    let _tela = Tela::abrir()?;
    navegar_teclas()
}

fn navegar_teclas() -> io::Result<()> {
    let mut foco = 0;
    let mut erro = None;
    loop {
        let (ligadas, mut ativos) = (teclas::ligadas(), pares::ligados());
        desenhar_teclas(ligadas, &ativos, foco, erro.as_ref())?;
        let total = PARES.len() + 1;
        match proxima_tecla()? {
            Some(KeyCode::Up) => foco = (foco + total - 1) % total,
            Some(KeyCode::Down) => foco = (foco + 1) % total,
            Some(KeyCode::Char(' ') | KeyCode::Enter) => {
                erro = match foco {
                    0 if ligadas => teclas::desligar(),
                    0 => teclas::ligar(),
                    par => {
                        ativos[par - 1] = !ativos[par - 1];
                        pares::salvar(&ativos).and_then(|()| teclas::recarregar())
                    }
                }
                .err();
            }
            Some(KeyCode::Esc) => return Ok(()),
            _ => {}
        }
    }
}

fn desenhar_teclas(
    ligadas: bool,
    ativos: &[bool; PARES.len()],
    foco: usize,
    erro: Option<&io::Error>,
) -> io::Result<()> {
    let mut saida = stdout().lock();
    queue!(saida, MoveTo(0, 0))?;
    abertura(&mut saida, ALTURA_DO_MENU)?;
    linha(&mut saida, APAGADO, "")?;
    linha(&mut saida, Color::Reset, "  Teclas inteligentes")?;
    linha(
        &mut saida,
        APAGADO,
        "  Digite a abertura e o par se fecha sozinho, com o cursor no meio.",
    )?;
    linha(&mut saida, APAGADO, "")?;
    let nota = if ligadas { "e iniciam com o Windows" } else { "nada instalado neste computador" };
    caixa(&mut saida, foco == 0, ligadas, "Ligadas", nota)?;
    linha(&mut saida, APAGADO, "")?;
    for (i, par) in PARES.iter().enumerate() {
        let nome = format!("{} {}   {}", par.abre, par.fecha, par.nome);
        caixa(&mut saida, foco == i + 1, ativos[i], &nome, "")?;
    }
    linha(&mut saida, APAGADO, "")?;
    let aviso = erro.map(|erro| format!("  Não deu certo: {erro}")).unwrap_or_default();
    linha(&mut saida, Color::Red, &aviso)?;
    queue!(
        saida,
        SetForegroundColor(APAGADO),
        Print("  ↑↓ mover   Espaço ligar/desligar   Esc voltar"),
        ResetColor,
        Clear(ClearType::FromCursorDown)
    )?;
    saida.flush()
}

/// Aplica os itens escolhidos, um a um, e mostra o resumo no fim. Devolve se
/// nenhum falhou.
pub fn aplicar(mut escolhidos: Vec<usize>) -> io::Result<bool> {
    // O que depende de um clique fica por último, para o resto andar sozinho.
    escolhidos.sort_by_key(|i| matches!(ITENS[*i].acao, Acao::ChromePadrao));

    let mut saida = stdout();
    abertura(&mut saida, 0)?;
    let mut desfechos = Vec::new();
    for (posicao, i) in escolhidos.iter().enumerate() {
        linha(&mut saida, APAGADO, "")?;
        let titulo = format!("  [{}/{}] {}", posicao + 1, escolhidos.len(), ITENS[*i].nome);
        linha(&mut saida, DESTAQUE, &titulo)?;
        saida.flush()?;
        desfechos.push(ITENS[*i].aplicar());
    }

    linha(&mut saida, APAGADO, "")?;
    linha(&mut saida, Color::Reset, "  Resumo")?;
    for (i, desfecho) in escolhidos.iter().zip(&desfechos) {
        let (cor, sinal, detalhe) = match desfecho {
            Desfecho::Feito => (Color::Green, "ok", "feito"),
            Desfecho::JaEstava => (Color::Green, "ok", "já estava"),
            Desfecho::Atencao(detalhe) => (Color::Yellow, "! ", detalhe.as_str()),
            Desfecho::Falhou(detalhe) => (Color::Red, "x ", detalhe.as_str()),
        };
        queue!(saida, SetForegroundColor(cor), Print(format!("  {sinal}  ")), ResetColor)?;
        queue!(saida, Print(format!("{:<32}", ITENS[*i].nome)))?;
        linha(&mut saida, APAGADO, detalhe)?;
    }
    linha(&mut saida, APAGADO, "")?;
    linha(
        &mut saida,
        APAGADO,
        "  Programas novos no terminal (gh, claude, rscode) aparecem ao abrir outra janela.",
    )?;
    linha(&mut saida, APAGADO, "  Para gerenciar as teclas depois: ikersetup teclas")?;
    saida.flush()?;
    Ok(!desfechos.iter().any(|desfecho| matches!(desfecho, Desfecho::Falhou(_))))
}

/// Espera a pessoa clicar em "Definir padrão" nas Configurações. Enter desiste.
pub fn esperar_clique(aconteceu: impl Fn() -> bool) -> bool {
    println!("  Nas Configurações que abriram, clique em \"Definir padrão\" para o Chrome.");
    println!("  Esperando... (Enter pula)");
    esperar_ou_pular(aconteceu).unwrap_or(false)
}

fn esperar_ou_pular(aconteceu: impl Fn() -> bool) -> io::Result<bool> {
    let _teclado = Teclado::ler()?;
    // Um Enter apertado durante as instalações não deve pular esta etapa.
    while event::poll(Duration::ZERO)? {
        event::read()?;
    }
    while !aconteceu() {
        if event::poll(Duration::from_millis(500))?
            && matches!(tecla_apertada(&event::read()?), Some(KeyCode::Enter | KeyCode::Esc))
        {
            return Ok(false);
        }
    }
    Ok(true)
}
