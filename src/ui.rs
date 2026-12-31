//! As telas no terminal.

use std::{
    env,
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
    ajuda,
    banner::{self, BANNER},
    itens::{Acao, Desfecho, ITENS, Item},
    limpeza,
    pares::{self, PARES},
    teclas,
};

const DESTAQUE: Color = Color::Cyan;
const APAGADO: Color = Color::DarkGrey;
const REMOVER: &str = "https://raw.githubusercontent.com/ikerbrandao/ikersetup/main/uninstall.ps1";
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

/// Espera a próxima tecla. `None` pede só para desenhar de novo. A barra abre a
/// ajuda em qualquer tela.
fn proxima_tecla() -> io::Result<Option<KeyCode>> {
    let tecla = tecla_ou_redimensionou()?;
    if tecla == Some(KeyCode::Char('/')) {
        mostrar_ajuda()?;
        return Ok(None);
    }
    Ok(tecla)
}

/// Só Esc fecha: quem digitar "/ajuda" e Enter não a vê sumir no mesmo instante.
fn mostrar_ajuda() -> io::Result<()> {
    let texto = ajuda::texto();
    loop {
        let mut saida = stdout().lock();
        queue!(saida, MoveTo(0, 0))?;
        abertura(&mut saida, texto.lines().count() as u16 + 5)?;
        linha(&mut saida, APAGADO, "")?;
        for texto in texto.lines() {
            linha(&mut saida, Color::Reset, &format!("  {texto}"))?;
        }
        linha(&mut saida, APAGADO, "")?;
        rodape(&mut saida, "  Esc voltar")?;
        if tecla_ou_redimensionou()? == Some(KeyCode::Esc) {
            return Ok(());
        }
    }
}

/// A próxima tecla, ou `None` se a janela mudou de tamanho.
fn tecla_ou_redimensionou() -> io::Result<Option<KeyCode>> {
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

pub enum Escolha {
    /// Índices em [`ITENS`].
    Aplicar(Vec<usize>),
    Limpar(Vec<usize>),
    Sair,
}

/// Uma lista de itens para marcar, com setas e espaço.
struct Lista {
    /// Índice em [`ITENS`] e a nota ao lado do nome.
    linhas: Vec<(usize, &'static str)>,
    marcados: [bool; ITENS.len()],
    foco: usize,
}

impl Lista {
    fn nova(linhas: Vec<(usize, &'static str)>, marcados: bool) -> Self {
        Self { linhas, marcados: [marcados; ITENS.len()], foco: 0 }
    }

    /// Os itens de sempre, ou os opcionais, com a nota de cada um.
    fn de_itens(opcionais: bool) -> Self {
        let linhas = (0..ITENS.len())
            .filter(|i| ITENS[*i].opcional() == opcionais)
            .map(|i| (i, ITENS[i].nota))
            .collect();
        Self::nova(linhas, !opcionais)
    }

    fn escolhidos(&self) -> Vec<usize> {
        self.linhas.iter().map(|(i, _)| *i).filter(|i| self.marcados[*i]).collect()
    }

    /// Move o foco ou marca, se a tecla for dessas.
    fn tratar(&mut self, tecla: KeyCode) {
        let total = self.linhas.len();
        match tecla {
            KeyCode::Up => self.foco = (self.foco + total - 1) % total,
            KeyCode::Down => self.foco = (self.foco + 1) % total,
            KeyCode::Char(' ') => {
                let marcado = &mut self.marcados[self.linhas[self.foco].0];
                *marcado = !*marcado;
            }
            KeyCode::Char('a' | 'A') => {
                let todos = self.escolhidos().len() == total;
                self.linhas.iter().for_each(|(i, _)| self.marcados[*i] = !todos);
            }
            _ => {}
        }
    }

    fn desenhar(&self, saida: &mut impl Write, com_grupos: bool) -> io::Result<()> {
        let mut grupo = "";
        for (posicao, (i, nota)) in self.linhas.iter().enumerate() {
            let item = &ITENS[*i];
            if com_grupos && item.grupo != grupo {
                grupo = item.grupo;
                linha(saida, APAGADO, "")?;
                linha(saida, Color::Reset, &format!("  {grupo}"))?;
            }
            caixa(saida, posicao == self.foco, self.marcados[*i], item.nome, nota)?;
        }
        linha(saida, APAGADO, "")
    }
}

/// O menu principal, com tudo marcado menos os opcionais.
pub fn menu() -> io::Result<Escolha> {
    let mut principais = Lista::de_itens(false);
    let mut opcionais = Lista::de_itens(true);
    let _tela = Tela::abrir()?;
    loop {
        let escolhidos = [principais.escolhidos(), opcionais.escolhidos()].concat();
        desenhar_menu(&principais, escolhidos.len(), opcionais.escolhidos().len())?;
        match proxima_tecla()? {
            Some(KeyCode::Enter) if !escolhidos.is_empty() => {
                return Ok(Escolha::Aplicar(escolhidos));
            }
            Some(KeyCode::Esc) => return Ok(Escolha::Sair),
            Some(KeyCode::Char('o' | 'O')) => navegar_opcionais(&mut opcionais)?,
            Some(KeyCode::Char('t' | 'T')) => navegar_teclas()?,
            Some(KeyCode::Char('l' | 'L')) => {
                if let Some(escolhidos) = navegar_limpeza()? {
                    return Ok(Escolha::Limpar(escolhidos));
                }
            }
            Some(tecla) => principais.tratar(tecla),
            None => {}
        }
    }
}

fn desenhar_menu(principais: &Lista, total: usize, opcionais: usize) -> io::Result<()> {
    let mut saida = stdout().lock();
    queue!(saida, MoveTo(0, 0))?;
    abertura(&mut saida, ALTURA_DO_MENU)?;
    principais.desenhar(&mut saida, true)?;
    let botao = match total {
        0 => "  Marque pelo menos um item".to_string(),
        1 => "  Enter  aplicar 1 item".to_string(),
        total => format!("  Enter  aplicar {total} itens"),
    };
    linha(&mut saida, DESTAQUE, &botao)?;
    let opcionais = match opcionais {
        0 => String::new(),
        1 => " (1 marcado)".to_string(),
        total => format!(" ({total} marcados)"),
    };
    let outras =
        format!("  O opcionais{opcionais}   T teclas inteligentes   L limpar o computador");
    linha(&mut saida, Color::Reset, &outras)?;
    rodape(&mut saida, "  ↑↓ mover   Espaço marcar   A todos/nenhum   / ajuda   Esc sair")
}

/// A última linha da tela: escreve, limpa o resto e mostra tudo de uma vez.
fn rodape(saida: &mut impl Write, texto: &str) -> io::Result<()> {
    queue!(
        saida,
        SetForegroundColor(APAGADO),
        Print(texto),
        ResetColor,
        Clear(ClearType::FromCursorDown)
    )?;
    saida.flush()
}

/// O começo de toda tela secundária: a arte, um título e uma explicação.
fn cabecalho(saida: &mut impl Write, titulo: &str, explicacao: &str) -> io::Result<()> {
    queue!(saida, MoveTo(0, 0))?;
    abertura(saida, ALTURA_DO_MENU)?;
    linha(saida, APAGADO, "")?;
    linha(saida, Color::Reset, &format!("  {titulo}"))?;
    linha(saida, APAGADO, &format!("  {explicacao}"))?;
    linha(saida, APAGADO, "")
}

fn navegar_opcionais(opcionais: &mut Lista) -> io::Result<()> {
    loop {
        let mut saida = stdout().lock();
        cabecalho(
            &mut saida,
            "Programas opcionais",
            "O que você marcar aqui entra junto com o resto quando aplicar.",
        )?;
        opcionais.desenhar(&mut saida, false)?;
        rodape(&mut saida, "  ↑↓ mover   Espaço marcar   A todos/nenhum   Enter voltar ao menu")?;
        match proxima_tecla()? {
            Some(KeyCode::Enter | KeyCode::Esc) => return Ok(()),
            Some(tecla) => opcionais.tratar(tecla),
            None => {}
        }
    }
}

/// A limpeza em tela própria. Devolve o que foi confirmado, ou `None`.
pub fn tela_limpeza() -> io::Result<Option<Vec<usize>>> {
    let _tela = Tela::abrir()?;
    navegar_limpeza()
}

fn navegar_limpeza() -> io::Result<Option<Vec<usize>>> {
    let mut lista = Lista::nova(a_desfazer(), true);
    let mut confirmando = false;
    loop {
        let mut saida = stdout().lock();
        cabecalho(
            &mut saida,
            "Limpar este computador",
            "Desfaz só o que o Iker Setup fez aqui. O que já era do dono fica.",
        )?;
        if lista.linhas.is_empty() {
            linha(&mut saida, Color::Reset, "  Não há nada do Iker Setup para desfazer.")?;
            linha(&mut saida, APAGADO, "")?;
            rodape(&mut saida, "  Esc voltar")?;
            while !matches!(proxima_tecla()?, Some(KeyCode::Esc | KeyCode::Enter)) {}
            return Ok(None);
        }
        lista.desenhar(&mut saida, false)?;
        if confirmando {
            linha(
                &mut saida,
                Color::Red,
                "  Os programas fecham, e os dados deles são apagados de vez,",
            )?;
            linha(&mut saida, Color::Red, "  mesmo os do dono, se ele usou algum depois de você.")?;
            rodape(&mut saida, "  S confirma   qualquer outra tecla cancela")?;
        } else {
            linha(&mut saida, DESTAQUE, "  Enter  limpar o que está marcado")?;
            rodape(&mut saida, "  ↑↓ mover   Espaço marcar   A todos/nenhum   Esc voltar")?;
        }
        match proxima_tecla()? {
            Some(KeyCode::Char('s' | 'S')) if confirmando => return Ok(Some(lista.escolhidos())),
            Some(_) if confirmando => confirmando = false,
            Some(KeyCode::Enter) => confirmando = !lista.escolhidos().is_empty(),
            Some(KeyCode::Esc) => return Ok(None),
            Some(tecla) => lista.tratar(tecla),
            None => {}
        }
    }
}

/// O que há para desfazer: índice em [`ITENS`] e o que será feito.
pub fn a_desfazer() -> Vec<(usize, &'static str)> {
    ITENS.iter().enumerate().filter_map(|(i, item)| Some((i, item.a_desfazer()?))).collect()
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
    cabecalho(
        &mut saida,
        "Teclas inteligentes",
        "Digite a abertura e o par se fecha sozinho, com o cursor no meio.",
    )?;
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
    rodape(&mut saida, "  ↑↓ mover   Espaço ligar/desligar   Esc voltar")
}

/// Aplica os itens escolhidos e mostra o resumo. Devolve se nenhum falhou.
pub fn aplicar(mut escolhidos: Vec<usize>) -> io::Result<bool> {
    // O que depende de um clique fica por último, para o resto andar sozinho.
    escolhidos.sort_by_key(|i| matches!(ITENS[*i].acao, Acao::ChromePadrao));
    let deu_certo = executar(&escolhidos, Item::aplicar)?;
    println!(
        "  Programas novos no terminal (gh, claude, rscode, codex) aparecem ao abrir outra janela."
    );
    println!("  Para gerenciar as teclas depois: ikersetup teclas");
    println!("  Para desfazer tudo antes de devolver o computador: ikersetup limpar");
    Ok(deu_certo)
}

/// Desfaz os itens escolhidos e mostra o resumo. Devolve se nenhum falhou.
pub fn limpar(escolhidos: &[usize]) -> io::Result<bool> {
    if escolhidos.is_empty() {
        println!("Não há nada do Iker Setup para desfazer.");
        return Ok(true);
    }
    println!("  Fechando os programas que vão sair...");
    limpeza::fechar_programas(escolhidos);
    let deu_certo = executar(escolhidos, Item::desfazer)?;
    limpeza::encerrar()?;
    println!("  Confira à mão: se você entrou com sua conta num navegador que já existia,");
    println!("  remova o seu perfil dele; e veja se ficou algo seu em Downloads ou em .ssh.");
    println!("  Por fim, para remover o próprio Iker Setup:");
    // O winget guarda os programas dele numa pasta própria.
    if env::current_exe()?.canonicalize()?.to_string_lossy().contains(r"\WinGet\") {
        println!("    winget uninstall \"Iker Setup\"");
    } else {
        println!("    irm {REMOVER} | iex");
    }
    Ok(deu_certo)
}

/// Roda a ação em cada item, um a um, e mostra o resumo no fim.
fn executar(escolhidos: &[usize], acao: impl Fn(&Item) -> Desfecho) -> io::Result<bool> {
    let mut saida = stdout();
    abertura(&mut saida, 0)?;
    let mut desfechos = Vec::new();
    for (posicao, i) in escolhidos.iter().enumerate() {
        linha(&mut saida, APAGADO, "")?;
        let titulo = format!("  [{}/{}] {}", posicao + 1, escolhidos.len(), ITENS[*i].nome);
        linha(&mut saida, DESTAQUE, &titulo)?;
        saida.flush()?;
        desfechos.push(acao(&ITENS[*i]));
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
