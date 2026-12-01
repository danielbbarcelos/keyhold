# Keyhold

Specs, decisões e o perfil de mocks ficam no vault, em `Projetos/labs/` (specs em
`Projetos/labs/[2026-11-17] specs/`). Este arquivo guarda só as regras de trabalho do repo.

## Versão e release

A versão que aparece no rodapé de todas as telas vem do binário (`CARGO_PKG_VERSION`). Por isso,
**toda vez que for fechar uma release nova, a versão no código tem que ser a da release que vai
fechar**, antes do push e da tag:

1. `Cargo.toml` e `web/package.json` com a versão da release (o `Cargo.lock` e o
   `web/package-lock.json` acompanham). `scripts/check-version.sh` confere que os dois batem e que
   a versão está à frente da última tag.
2. No `CHANGELOG.md`, a seção `## X.Y.Z (unreleased)` vira `## X.Y.Z`, com uma frase de resumo
   embaixo do título. As notas da release no GitHub saem dessa seção.
3. Commit "Release X.Y.Z", push no `main`, e depois a tag anotada `vX.Y.Z` nesse commit. A tag
   dispara o `release.yml`, que compila e publica a release.
4. A release publicada por último vira a "Latest". Ao fechar mais de uma, empurre as tags em ordem
   de versão e espere cada build terminar antes da próxima.

A próxima versão começa já no commit seguinte ou junto do primeiro trabalho dela: versão subida e
`## X.Y.Z (unreleased)` no topo do CHANGELOG. Funcionalidade nova sobe o minor; só correção sobe o
patch.

## Interface

- Mudança de tela passa por mock (`mock-validation`) antes do código, salvo quando o Daniel
  dispensar. Perfil e regras de UI aprovadas: `Projetos/labs/[2026-11-10] Mocks — perfil do Keyhold.md`.
- Toda lista ou tabela com ação por linha tem hover (`transition-colors hover:bg-hover`); lista em
  cartão vai com divisor (`divide-y rounded-xl border`).
- A interface não usa `localStorage`, `sessionStorage` nem IndexedDB (`tests/hardening.rs`).
- Todo texto de tela passa por `t()` e tem inglês: `npm run i18n:check` e `npm run lint:copy`.
