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

Tecle **O** no menu para ver os opcionais. Eles começam desmarcados:

| Opcional | `ikersetup aplicar …` |
| --- | --- |
| Firefox (em português) | `firefox` |
| Tor Browser | `tor` |
| Codex, da OpenAI (no terminal) | `codex` |
| Steam | `steam` |
| Epic Games | `epic` |
| Discord | `discord` |
| OBS Studio | `obs` |

**Sempre a versão mais recente, para o processador certo.** Nenhuma versão fica gravada no
Iker Setup: quem escolhe, na hora, é o winget. Em computadores com processador ARM ele prefere
a versão ARM. Tor Browser, Steam, Epic Games e OBS só existem para x64, e lá o Windows 11 os
roda por emulação. O instalador do Discord pode mostrar um erro no fim em computadores ARM;
feche a janela, que ele fica instalado mesmo assim.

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

## Antes de devolver o computador

Tecle **L** no menu ou use:

```powershell
ikersetup limpar
```

Ele mostra o que vai desfazer, deixa desmarcar e pede confirmação. O que ele faz:

- desinstala os programas que o Iker Setup instalou, e só esses;
- apaga os logins e dados deles, inclusive o acesso ao GitHub guardado no Windows;
- devolve o tema e a barra de tarefas ao que eram;
- desliga e remove as teclas inteligentes.

O Iker Setup anota o que existia antes de mexer. Programa, pasta ou credencial que já estava
lá fica. Mas o que aparecer **depois** nas pastas desses programas é apagado, mesmo que seja do
dono: se ele também usou algum, desmarque. Os jogos baixados pela Steam saem junto com ela.
Firefox e Steam pedem permissão de administrador de novo na saída.

Fica para você conferir à mão:

- sua conta num navegador que já existia no computador (remova o seu perfil);
- arquivos em Downloads, chaves em `.ssh` e jogos baixados pela Epic Games;
- o que foi instalado com a versão 0.1.0, que ainda não anotava nada.

Por fim, remova o próprio Iker Setup com `winget uninstall --id IkerBrandao.IkerSetup` ou, se
usou o `install.ps1`:

```powershell
irm https://raw.githubusercontent.com/ikerbrandao/ikersetup/main/uninstall.ps1 | iex
```

Ficam só restos sem nada pessoal, como componentes da Microsoft que os programas trazem e
pastas de configuração vazias.

## Desenvolvimento

Para incluir um programa, acrescente um item em `ITENS`, no arquivo `src/itens.rs`, com o ID
dele no winget e as pastas onde ele guarda logins e dados (`rastros`), para o `limpar`.

```powershell
cargo test                  # abre uma janela e digita nela; não mexa no teclado
cargo run
```

Para publicar uma versão, ajuste `version` no `Cargo.toml` e crie a release no GitHub com a tag
`v` + versão (por exemplo, `v0.2.0`). O GitHub Actions testa, anexa o zip e os manifestos do
winget, e envia a versão ao repositório da Microsoft, que a revisa antes de liberar.

O envio ao winget só acontece se o segredo `WINGET_TOKEN` existir. Para criar, uma vez:

1. Em <https://github.com/settings/tokens>, gere um token **classic** só com a permissão
   `public_repo` (o wingetcreate não aceita os "fine-grained").
2. No repositório, em Settings > Secrets and variables > Actions, salve-o como `WINGET_TOKEN`.

Sem o token, extraia `winget-manifestos.zip` da release e envie à mão:

```powershell
winget install Microsoft.WingetCreate
wingetcreate submit <pasta dos manifestos>
```
