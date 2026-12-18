<p align="center"><img src="assets/demo.gif" alt="ARA 1555 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1555 logo" width="120"></p>

# ARA 1555 — Planificador de Audiencia Pública

**Orden de palabra, temporizador del podio y preparación, antes de tomar el micrófono.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1555/actions/workflows/ci.yml/badge.svg)

## Qué hace

Arma el orden de intervenciones de una audiencia pública: hora de inicio, límite por orador, horarios de cada turno, alertas de exceso y nota de preparación.

- Panel oscuro de cristal único: microphone podium timer, acento #f59e0b
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código
- Aviso legal honesto en la interfaz y en los tres README

## Interfaz

![ARA 1555](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1555 demo
./bin/ara1555 plan exemplo/hearing.json
./bin/ara1555 grafico assets/grafico.svg
./bin/ara1555 serve   # http://127.0.0.1:15550
make check
```

## Demo determinista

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

## Ejemplo de entrada

[`exemplo/hearing.json`](exemplo/hearing.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1555","porta":15550}` |
| GET | `/api/demo` | deterministic demo summary |
| POST | `/api/plan` | analyze JSON like the example |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Solo ayuda de planificación: esto no es asesoramiento legal y no sustituye a un abogado, contador u organismo oficial cualificado. Las reglas, plazos y formularios varían según el lugar y cambian con el tiempo; confirma en fuentes oficiales antes de actuar.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
