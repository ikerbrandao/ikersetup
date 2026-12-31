use std::{env, io, process::ExitCode};

use ikersetup::{
    ajuda,
    itens::ITENS,
    teclas,
    ui::{self, Escolha},
};

fn main() -> ExitCode {
    let argumentos: Vec<String> = env::args().skip(1).collect();
    let argumentos: Vec<&str> = argumentos.iter().map(String::as_str).collect();
    match executar(&argumentos) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(erro) => {
            eprintln!("ikersetup: {erro}");
            ExitCode::FAILURE
        }
    }
}

fn executar(argumentos: &[&str]) -> io::Result<bool> {
    match argumentos {
        [] => match ui::menu()? {
            Escolha::Aplicar(escolhidos) => return ui::aplicar(escolhidos),
            Escolha::Limpar(escolhidos) => return ui::limpar(&escolhidos),
            Escolha::Sair => {}
        },
        ["aplicar"] => {
            return ui::aplicar((0..ITENS.len()).filter(|i| !ITENS[*i].opcional()).collect());
        }
        ["aplicar", chaves @ ..] => {
            let escolhidos =
                chaves.iter().map(|chave| procurar(chave)).collect::<Result<_, _>>()?;
            return ui::aplicar(escolhidos);
        }
        ["limpar"] => {
            if let Some(escolhidos) = ui::tela_limpeza()? {
                return ui::limpar(&escolhidos);
            }
        }
        ["limpar", "--sim"] => {
            let tudo: Vec<usize> = ui::a_desfazer().into_iter().map(|(i, _)| i).collect();
            return ui::limpar(&tudo);
        }
        ["teclas"] => ui::tela_teclas()?,
        ["teclas", "ligar"] => {
            teclas::ligar()?;
            println!("Teclas inteligentes ligadas.");
        }
        ["teclas", "desligar"] => {
            teclas::desligar()?;
            println!("Teclas inteligentes desligadas.");
        }
        ["teclas", "status"] => {
            println!("{}", if teclas::ligadas() { "ligadas" } else { "desligadas" });
        }
        ["--version" | "-V"] => println!("ikersetup {}", env!("CARGO_PKG_VERSION")),
        ["/ajuda" | "ajuda" | "--ajuda" | "/?" | "--help" | "-h"] => println!("{}", ajuda::texto()),
        _ => {
            eprintln!("Não conheço este comando.\n\n{}", ajuda::texto());
            return Ok(false);
        }
    }
    Ok(true)
}

fn procurar(chave: &str) -> io::Result<usize> {
    ITENS.iter().position(|item| item.chave == chave).ok_or_else(|| {
        let chaves: Vec<&str> = ITENS.iter().map(|item| item.chave).collect();
        io::Error::other(format!("não conheço \"{chave}\"; os itens são: {}", chaves.join(", ")))
    })
}
