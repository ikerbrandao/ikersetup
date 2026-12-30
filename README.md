# Iker Setup

Deixa um Windows que não é meu do meu jeito, em um comando.

```powershell
winget install ikersetup
```

Abra outra janela do PowerShell (o winget só atualiza o PATH em janelas novas) e:

```powershell
ikersetup
```

O menu abre com tudo marcado. **Enter** aplica; **Espaço** desmarca o que você não quiser.

Sem winget, ou para instalar e já abrir de uma vez:

```powershell
irm https://raw.githubusercontent.com/ikerbrandao/ikersetup/main/install.ps1 | iex
```

## O que ele faz

| Item | `ikersetup aplicar …` |
| --- | --- |
| Tema escuro | `tema` |
| Barra de tarefas centralizada (Windows 11) | `barra` |
| Google Chrome | `chrome` |
| Chrome como navegador padrão | `chrome-padrao` |
| GitHub CLI | `gh` |
| Claude Code | `claude-code` |
| Claude (aplicativo) | `claude` |
| RS Code | `rscode` |
| Teclas inteligentes | `teclas` |

O que já estiver instalado ou configurado fica como está. Alguns programas pedem
permissão de administrador na hora de instalar.

**Chrome como padrão pede um clique.** O Windows não deixa nenhum programa trocar o
navegador padrão sozinho. O Iker Setup abre as Configurações na página do Chrome e
espera você clicar em "Definir padrão".

**O RS Code vem do GitHub.** O [VS Code reescrito em Rust](https://github.com/rokartur/rscode)
ainda não está no winget. O Iker Setup baixa a versão mais recente do repositório oficial e
só instala se a assinatura digital for a do autor. Em computadores com processador ARM ele é
pulado, porque o projeto só publica para x64.

## Teclas inteligentes

Digite `(` e sai `()`, com o cursor no meio. O mesmo para `[`, `{`, `"` e `'`.
Para gerenciar, tecle **T** no menu ou use:

```powershell
ikersetup teclas
```

Dá para ligar, desligar e escolher os pares; cada mudança vale na hora. Pela linha de
comando: `ikersetup teclas ligar`, `desligar` e `status`.

- Em layouts onde as aspas são teclas de acento (como "Estados Unidos (Internacional)"),
  elas ficam de fora, para você continuar conseguindo digitar `á`.
- Não funcionam em janelas abertas como administrador, a menos que o `ikersetup` também
  tenha sido aberto assim.
- Antes de devolver o computador, rode `ikersetup teclas desligar`: para o processo e
  tira o arquivo e o início automático. Só depois desinstale o `ikersetup`.

## Desenvolvimento

Para incluir um programa, acrescente uma linha em `ITENS`, no arquivo `src/itens.rs`,
com o ID dele no winget.

```powershell
cargo test                  # abre uma janela e digita nela; não mexa no teclado
cargo run
```

Para publicar uma versão, ajuste `version` no `Cargo.toml` e envie a tag:

```powershell
git tag v0.1.0
git push origin v0.1.0
```

O GitHub Actions cria a release com o zip e os manifestos do winget
(`winget-manifestos.zip`). Extraia os manifestos e envie para o repositório da Microsoft:

```powershell
winget install Microsoft.WingetCreate
wingetcreate submit <pasta dos manifestos>
```
