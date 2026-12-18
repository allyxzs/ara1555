<p align="center"><img src="assets/demo.gif" alt="ARA 1555 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1555 logo" width="120"></p>

# ARA 1555 — Planejador de Audiência Pública

**Ordem de fala, cronômetro do púlpito e preparo — antes de pegar o microfone.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1555/actions/workflows/ci.yml/badge.svg)

## O que faz

Monta a escala de falas de uma audiência pública: horário de início, limite por orador, horários de cada fala, alertas de excesso e nota de preparo de quem já preparou a declaração.

- Dashboard escuro de vidro único: microphone podium timer, acento #f59e0b
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código
- Ressalva jurídica honesta na interface e nos três READMEs

## Interface

![ARA 1555](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1555 demo
./bin/ara1555 plan exemplo/hearing.json
./bin/ara1555 grafico assets/grafico.svg
./bin/ara1555 serve   # http://127.0.0.1:15550
make check
```

## Demo determinística

```text
ARA 1555 — Public Hearing Planner (demo, 2026-12-18)
- Ana Ribeiro                  18:00–18:03 · Bus routes · 3 min
- Carlos Mota                  18:03–18:07 · Street lighting · 4 min
- Beatriz Lima                 18:07–18:09 · School meals · 2 min
- Diego Santos                 18:09–18:12 · Park maintenance · 3 min · not ready
- Elisa Prado                  18:12–18:17 · Clinic hours · 5 min
- Fabio Nunes                  18:17–18:20 · Waste collection · 3 min · not ready
score 47/100 · 18:20 · 6 · 20 · 2 · 18:20
⚠ Carlos Mota speaks 4 min, over the 3 min limit
⚠ Elisa Prado speaks 5 min, over the 3 min limit
```

## Exemplo de entrada

[`exemplo/hearing.json`](exemplo/hearing.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1555","porta":15550}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/plan` | analyze JSON like the example |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Apenas ajuda de planejamento — isto não é aconselhamento jurídico e não substitui advogado, contador ou órgão oficial qualificado. Regras, prazos e formulários variam por local e mudam com o tempo; confirme em fontes oficiais antes de agir.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
