//! RS Code, o VS Code reescrito em Rust (https://github.com/rokartur/rscode).
//!
//! Não está no winget, então vem direto das versões publicadas no GitHub. Como
//! o instalador roda sem perguntar nada, só é aceito com a assinatura digital do
//! autor. Se um dia ele entrar no winget, este arquivo vira uma linha em `ITENS`.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const VERSOES: &str = "https://github.com/rokartur/rscode/releases";
const PASTA: &str = r"Programs\RSCode";
const ASSINANTE: &str = "Open Source Developer Artur Rok";

pub fn instalado() -> bool {
    [("LOCALAPPDATA", PASTA), ("ProgramFiles", "RSCode")].iter().any(|(base, pasta)| {
        env::var_os(base)
            .is_some_and(|base| Path::new(&base).join(pasta).join("rscode.exe").exists())
    })
}

/// Baixa, confere e instala a versão mais recente, só para o usuário atual.
pub fn instalar() -> Result<(), String> {
    let versao = versao_mais_recente()?;
    println!("  RS Code {versao}, de {VERSOES}");
    let nome = format!("RSCodeUserSetup-x64-{versao}.exe");
    let instalador = env::temp_dir().join(&nome);
    let resultado = baixar(&format!("{VERSOES}/download/v{versao}/{nome}"), &instalador)
        .and_then(|()| conferir_assinatura(&instalador))
        .and_then(|()| silencioso(&instalador, "o instalador"));
    let _ = fs::remove_file(&instalador);
    resultado
}

/// O desinstalador que o próprio RS Code deixa junto dele.
pub fn desinstalar() -> Result<(), String> {
    let pasta = Path::new(&env::var_os("LOCALAPPDATA").unwrap_or_default()).join(PASTA);
    let desinstalador = pasta.join("unins000.exe");
    if !desinstalador.exists() {
        return Ok(());
    }
    silencioso(&desinstalador, "o desinstalador")?;
    // Ele continua a partir de uma cópia temporária depois de devolver o controle.
    let inicio = Instant::now();
    while pasta.join("rscode.exe").exists() {
        if inicio.elapsed() > Duration::from_secs(60) {
            return Err("o desinstalador não terminou".to_string());
        }
        thread::sleep(Duration::from_millis(200));
    }
    Ok(())
}

/// O endereço ".../releases/latest" redireciona para ".../releases/tag/v1.2.3".
fn versao_mais_recente() -> Result<String, String> {
    let saida = curl()
        .args(["--silent", "--output", "NUL", "--write-out", "%{url_effective}"])
        .arg(format!("{VERSOES}/latest"))
        .output()
        .map_err(|erro| format!("não consegui abrir o curl: {erro}"))?;
    versao_do_endereco(&String::from_utf8_lossy(&saida.stdout))
        .map(str::to_string)
        .ok_or_else(|| "não consegui descobrir a versão mais recente no GitHub".to_string())
}

fn versao_do_endereco(endereco: &str) -> Option<&str> {
    let (_, versao) = endereco.trim().rsplit_once("/releases/tag/v")?;
    let valida = !versao.is_empty() && versao.chars().all(|c| c.is_ascii_digit() || c == '.');
    valida.then_some(versao)
}

fn baixar(endereco: &str, destino: &Path) -> Result<(), String> {
    match curl().args(["--progress-bar", "--output"]).arg(destino).arg(endereco).status() {
        Ok(saida) if saida.success() => Ok(()),
        _ => Err(format!("não consegui baixar {endereco}")),
    }
}

/// O curl que vem com o Windows desde 2018, e não outro que esteja no PATH.
fn curl() -> Command {
    let mut comando = Command::new(do_sistema("curl.exe"));
    comando.args(["--fail", "--location", "--proto", "=https"]);
    comando
}

fn conferir_assinatura(arquivo: &Path) -> Result<(), String> {
    let saida = Command::new(do_sistema(r"WindowsPowerShell\v1.0\powershell.exe"))
        .args(["-NoProfile", "-NonInteractive", "-Command"])
        .arg(
            "$a = Get-AuthenticodeSignature -LiteralPath $env:IKERSETUP_ARQUIVO; \
             if ($a.Status -eq 'Valid') { $a.SignerCertificate.GetNameInfo('SimpleName', $false) }",
        )
        .env("IKERSETUP_ARQUIVO", arquivo)
        // Herdada do PowerShell 7, faria o Windows PowerShell carregar módulos errados.
        .env_remove("PSModulePath")
        .stderr(Stdio::null())
        .output()
        .map_err(|erro| format!("não consegui conferir a assinatura: {erro}"))?;
    match String::from_utf8_lossy(&saida.stdout).trim() {
        ASSINANTE => Ok(()),
        "" => Err("não instalei: o arquivo baixado não tem uma assinatura válida".to_string()),
        outro => Err(format!("não instalei: assinado por \"{outro}\", e não pelo autor")),
    }
}

/// Roda o instalador ou o desinstalador, que aceitam as mesmas opções.
fn silencioso(programa: &Path, nome: &str) -> Result<(), String> {
    let saida = Command::new(programa)
        .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-", "/MERGETASKS=!runcode"])
        .status()
        .map_err(|erro| format!("não consegui abrir {nome}: {erro}"))?;
    match saida.code() {
        Some(0) => Ok(()),
        codigo => Err(format!("{nome} falhou (código {})", codigo.unwrap_or(-1))),
    }
}

fn do_sistema(programa: &str) -> PathBuf {
    let windows = env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    Path::new(&windows).join("System32").join(programa)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_a_versao_do_endereco() {
        let com = |fim: &str| format!("{VERSOES}{fim}");
        assert_eq!(versao_do_endereco(&com("/tag/v1.151.0.6")), Some("1.151.0.6"));
        assert_eq!(versao_do_endereco(&com("/latest")), None);
        assert_eq!(versao_do_endereco(&com("/tag/v1.0/../x")), None);
        assert_eq!(versao_do_endereco(""), None);
    }

    #[test]
    fn recusa_arquivo_de_outro_autor() {
        assert!(conferir_assinatura(&do_sistema("curl.exe")).is_err());
        assert!(conferir_assinatura(&env::current_exe().unwrap()).is_err());
    }
}
