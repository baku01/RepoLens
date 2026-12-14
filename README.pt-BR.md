<div align="center">

<img src="docs/screenshots/icon.png" width="128" height="128" alt="Ícone do RepoLens">

# RepoLens

**Explore qualquer repositório do GitHub ou GitLab sem cloná-lo.**

Cole um link e veja o grafo de commits, branches e tags, a árvore de arquivos com destaque de
sintaxe, diffs, pull/merge requests e issues. O app é somente leitura e lê tudo direto das APIs de
cada serviço. O RepoLens é um app nativo para macOS e Windows, escrito em Rust com
[GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), o framework de interface do editor Zed.

[![CI](https://github.com/baku01/RepoLens/actions/workflows/ci.yml/badge.svg)](https://github.com/baku01/RepoLens/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/baku01/RepoLens?sort=semver&label=release)](https://github.com/baku01/RepoLens/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/baku01/RepoLens/total?label=downloads)](https://github.com/baku01/RepoLens/releases)
[![Licença](https://img.shields.io/badge/licen%C3%A7a-Apache--2.0-blue)](LICENSE)
<br>
![macOS](https://img.shields.io/badge/macOS-arm64%20%7C%20x86__64-000000?logo=apple&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-x64-0078D6?logo=windows&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-2024-B7410E?logo=rust&logoColor=white)
![GPUI](https://img.shields.io/badge/UI-GPUI-7C5CFF)

[English](README.md) · **Português**

[Download](#instalação) · [Funcionalidades](#funcionalidades) · [Uso](#uso) · [Atalhos](#atalhos-de-teclado) · [Desenvolvimento](#desenvolvimento)

<img src="docs/screenshots/graph.png" alt="Grafo de commits com branches, tags e o painel de detalhes do commit" width="900">

</div>

## Capturas de tela

| Diff | Arquivos |
|---|---|
| <img src="docs/screenshots/diff.png" alt="Diff de commit com destaque de sintaxe" width="440"> | <img src="docs/screenshots/files.png" alt="Árvore de arquivos e visualizador de código com destaque de sintaxe" width="440"> |
| Diffs de commits e PRs, unificados ou lado a lado, com as mudanças marcadas dentro de cada linha. | Árvore de arquivos carregada sob demanda, busca rápida de arquivos e destaque de sintaxe para cerca de 200 linguagens. |

*As capturas mostram o RepoLens navegando no próprio repositório.*

## Funcionalidades

| Área | O que você ganha |
|---|---|
| **Abre qualquer endereço** | `https://github.com/o/r`, `…/tree/<branch>/<caminho>`, `…/blob/…`, `…/commit/<sha>`, `…/pull/1`, URLs do GitLab `…/-/…` (inclusive com subgrupos), `git@host:o/r.git`, `ssh://…`, linhas inteiras de `git clone …` ou só `dono/nome`. Também funciona por argumento de linha de comando e por links `repo-atlas://open?url=…`. |
| **Espaço de trabalho** | Abas, repositórios recentes, favoritos e restauração da sessão. |
| **Grafo de commits** | Faixas em 10 cores, com nós de merge e etiquetas de branches e tags. Dá para ver várias branches ao mesmo tempo e *mostrar* ou *isolar* cada uma. Filtre por mensagem, autor ou SHA, navegue pelo teclado e carregue commits mais antigos quando precisar. |
| **Arquivos** | Árvore de diretórios carregada sob demanda e **busca rápida** com correspondência aproximada (`Ctrl/Cmd+P`). Destaque de sintaxe para cerca de 200 linguagens, **quebra de linha** para linhas longas ou código minificado (`Alt+Z`), detecção de binários, proteção contra arquivos grandes, e copiar caminho / abrir no navegador. |
| **Diffs** | Unificado ou lado a lado, mudanças marcadas dentro de cada linha, indicação de arquivos renomeados, diffs de commits e lista de arquivos de PRs/MRs. |
| **Revisões e issues** | Pull requests do GitHub, merge requests do GitLab e issues, com filtros Open / Closed / All e painel de detalhes. |
| **Servidores próprios** | GitHub Enterprise Server e GitLab auto-hospedado (*Settings → Self-hosted servers*). |
| **Uso econômico da API** | Requisições condicionais com ETag (que não gastam a cota do GitHub), cache de respostas, novas tentativas automáticas, indicador ao vivo de "API restante" e um token por servidor. `GITHUB_TOKEN` e `GITLAB_TOKEN` também são lidos. |
| **Atualizações seguras** | Consulta os Releases do GitHub, confere o SHA-256 **e** uma assinatura Ed25519, e então substitui o app no lugar. Modos: *Automatic* (automático), *Notify only* (só avisar) ou *Off* (desligado). |
| **Aparência** | Temas escuro e claro, escolha das fontes da interface e do código, e uma tela inicial com animação em ASCII. |

Os próximos passos estão em [`docs/ROADMAP.md`](docs/ROADMAP.md) (em inglês).

## Instalação

Baixe o arquivo da sua plataforma na
[**versão mais recente**](https://github.com/baku01/RepoLens/releases/latest):

| Plataforma | Arquivo |
|---|---|
| macOS, Apple Silicon | `repo-atlas-vX.Y.Z-macos-aarch64.zip` |
| macOS, Intel | `repo-atlas-vX.Y.Z-macos-x86_64.zip` |
| Windows x64 | `repo-atlas-vX.Y.Z-windows-x86_64.zip` |

Cada versão também traz o `SHA256SUMS.txt` e a assinatura Ed25519 dele, `SHA256SUMS.txt.sig`.

### macOS

1. Descompacte o arquivo e mova o **RepoLens.app** para `/Applications`.
2. Os pacotes têm assinatura ad-hoc e não passam pela notarização da Apple, então o Gatekeeper
   bloqueia a primeira abertura. Libere uma vez em *Ajustes do Sistema → Privacidade e Segurança →
   Abrir Mesmo Assim*, ou rode:

   ```sh
   xattr -dr com.apple.quarantine /Applications/RepoLens.app
   ```

As atualizações instaladas pelo próprio app não precisam desse passo.

### Windows

Descompacte o arquivo e execute o `repo-atlas.exe`. O executável ainda não tem assinatura de código,
então o SmartScreen pode avisar na primeira execução: escolha *Mais informações → Executar assim mesmo*.

## Uso

1. Cole o endereço de um repositório na tela inicial e aperte `Enter`. Qualquer formato listado em
   [Funcionalidades](#funcionalidades) funciona, inclusive um link direto para um arquivo, commit ou
   pull request.
2. Navegue pelas abas **Graph**, **Files**, **Pull requests** e **Issues**. Clique em um commit para
   ver os detalhes e os arquivos alterados, e abra um arquivo para ver o diff.
3. Troque de branch ou tag pela barra lateral **References**, ou marque várias branches para
   compará-las no mesmo grafo.

### Repositórios privados e limite da API

Sem token, o GitHub permite 60 requisições por hora. Entre com sua conta em **Settings**, ou defina
uma variável de ambiente, para aumentar o limite e ver repositórios privados:

```sh
export GITHUB_TOKEN=ghp_…     # github.com / GitHub Enterprise
export GITLAB_TOKEN=glpat-…   # gitlab.com / GitLab auto-hospedado
```

Os tokens ficam guardados por servidor. Servidores cadastrados em *Settings → Self-hosted servers*
têm token próprio.

## Atalhos de teclado

Use `Cmd` no macOS e `Ctrl` no Windows.

| Atalho | Ação |
|---|---|
| `Cmd/Ctrl+T` | Nova aba (tela inicial) |
| `Cmd/Ctrl+W` | Fechar aba |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Próxima / aba anterior |
| `Cmd/Ctrl+P` | Buscar arquivo na ref atual |
| `Cmd/Ctrl+F` | Ir para o filtro de commits |
| `Cmd/Ctrl+R` | Recarregar o repositório |
| `Alt+Z` | Ligar/desligar a quebra de linha no visualizador de código |
| `Cmd/Ctrl+,` | Configurações |
| `↑` / `↓` | Mover a seleção de commit no grafo |
| `Esc` | Fechar a busca ou o diff |
| `Cmd/Ctrl+Q` | Sair |

## Desenvolvimento

### Política de build: nada é compilado localmente

Toda compilação, lint, teste e empacotamento acontece no **GitHub Actions**. Na máquina local basta
um editor de texto e o `git`. Envie uma branch ou abra um pull request, e o CI faz o resto.

* [`ci.yml`](.github/workflows/ci.yml): `cargo fmt`, clippy (`-D warnings` no motor), testes,
  checagem de tipos do app GPUI no macOS e no Windows, e alertas de segurança das dependências (`cargo deny`).
* [`release.yml`](.github/workflows/release.yml): o [release-please](https://github.com/googleapis/release-please)
  mantém um PR de versão atualizado a partir dos [Conventional Commits](https://www.conventionalcommits.org).
  O merge desse PR cria a tag da versão, compila para macOS (arm64 + x86_64) e Windows (x64), assina
  o `SHA256SUMS.txt` e publica os arquivos que o atualizador do app baixa.

O processo completo de release está em [`docs/RELEASING.md`](docs/RELEASING.md) (em inglês).

### Estrutura do projeto

```
crates/atlas-core    motor: leitura de URLs, provedores GitHub/GitLab, cache HTTP, layout do grafo,
                     diff, destaque de sintaxe, cinema ASCII, configurações, atualizador
crates/atlas-app     aplicativo GPUI (binário `repo-atlas`)
crates/atlas-tools   `atlas-sign`, o assinador Ed25519 usado pelo workflow de release
docs/                arquitetura, notas sobre GPUI, guia de release, roadmap
packaging/ scripts/  modelo do pacote macOS, gerador de ícones, scripts de empacotamento
```

Leitura complementar (em inglês): [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) · [`docs/GPUI.md`](docs/GPUI.md)

### Como contribuir

Issues e pull requests são bem-vindos. Use [Conventional Commits](https://www.conventionalcommits.org)
(`feat:`, `fix:`, `chore:` …) nas mensagens de commit, porque elas geram o changelog e definem a
versão. Confira se o CI está verde antes de pedir revisão.

## Licença

Apache-2.0. Veja [`LICENSE`](LICENSE).
O GPUI é Apache-2.0 (Zed Industries). O campo de texto é baseado no `examples/input.rs` do GPUI.
