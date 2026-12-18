<p align="center"><img src="assets/demo.gif" alt="ARA 1879 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1879 logo" width="120"></p>

# ARA 1879 — EV Home Charging Planner

**Carga de noche a precio valle y despierta listo para salir.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1879/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1879 planifica la carga doméstica del eléctrico: desde batería, carga inicial y objetivo, eficiencia y tarifas calcula la energía a comprar, las horas de cada wallbox, coste valle frente a punta, la última hora para enchufar y el cargador más pequeño que aún cabe en la ventana nocturna.

- Dark premium dashboard with its own garage charger wall hero, accent `#22d3ee`
- Trilingual interface EN (default) / PT / ES with selector and saved preference
- CLI (`demo`, `plan`, `grafico`, `serve`, `--version`) + local JSON API
- Deterministic offline demo, zero dependencies, standard library only (Rust)

## Interfaz

![ARA 1879](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

```bash
./bin/ara1879 demo
./bin/ara1879 plan exemplo/chargers.json
./bin/ara1879 grafico assets/grafico.svg
./bin/ara1879 serve   # http://127.0.0.1:18790
make check
```

## Demo determinista

```text
ARA 1879 — EV Home Charging Planner (demo, 2026-12-18)
- Portable 2.3 kW        score   1.4  slow      13.4 h · cost 5.57 off-peak · plug in by 17:33
- Wallbox 3.7 kW         score  37.0  slow      8.4 h · cost 5.57 off-peak · plug in by 22:38
- Wallbox 7.4 kW         score  66.3  ok        4.2 h · cost 5.57 off-peak · plug in by 02:49
- Wallbox 11 kW          score  75.9  fast      2.8 h · cost 5.57 off-peak · plug in by 04:11
Best: Wallbox 7.4 kW · 30.9 kWh · 7.42 · warnings: long_charge
```

## Ejemplo de entrada

See [`exemplo/chargers.json`](exemplo/chargers.json). Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Edita el JSON y pásalo al comando `plan`, o envíalo por POST a `/api/plan`.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1879","porta":18790}` |
| GET | `/api/demo` | resultado de la demo determinista |
| POST | `/api/plan` | planifica desde un JSON como el ejemplo |

## Pruebas

```bash
make check
```

Las pruebas cubren el núcleo de dominio, la API local, la interfaz trilingüe (diccionarios EN/PT/ES con claves idénticas, selector, preferencia guardada, inglés por defecto) y estos tres README enlazados entre sí.

## Privacidad

Local y privado por diseño: el servidor escucha solo en `127.0.0.1`, sin cuenta, sin telemetría, sin CDN y sin peticiones externas. Tus datos nunca salen de esta máquina.

## Límites honestos

Solo estimación de planificación: la carga real se frena cerca del lleno, tarifas e impuestos varían y el cableado de casa debe revisarlo un electricista autorizado antes de instalar un wallbox.

## Licencia

MIT — ver [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
