<p align="center"><img src="assets/demo.gif" alt="ARA 1879 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1879 logo" width="120"></p>

# ARA 1879 — EV Home Charging Planner

**Recarregue à noite no preço fora de ponta e acorde pronto para sair.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1879/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1879 planeja a recarga doméstica do elétrico: de bateria, carga inicial e alvo, eficiência e tarifas calcula a energia a comprar, as horas de cada wallbox, custo fora de ponta contra ponta, o último horário para plugar e o menor carregador que ainda cabe na janela da noite.

- Dark premium dashboard with its own garage charger wall hero, accent `#22d3ee`
- Trilingual interface EN (default) / PT / ES with selector and saved preference
- CLI (`demo`, `plan`, `grafico`, `serve`, `--version`) + local JSON API
- Deterministic offline demo, zero dependencies, standard library only (Rust)

## Interface

![ARA 1879](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

```bash
./bin/ara1879 demo
./bin/ara1879 plan exemplo/chargers.json
./bin/ara1879 grafico assets/grafico.svg
./bin/ara1879 serve   # http://127.0.0.1:18790
make check
```

## Demo determinística

```text
ARA 1879 — EV Home Charging Planner (demo, 2026-12-18)
- Portable 2.3 kW        score   1.4  slow      13.4 h · cost 5.57 off-peak · plug in by 17:33
- Wallbox 3.7 kW         score  37.0  slow      8.4 h · cost 5.57 off-peak · plug in by 22:38
- Wallbox 7.4 kW         score  66.3  ok        4.2 h · cost 5.57 off-peak · plug in by 02:49
- Wallbox 11 kW          score  75.9  fast      2.8 h · cost 5.57 off-peak · plug in by 04:11
Best: Wallbox 7.4 kW · 30.9 kWh · 7.42 · warnings: long_charge
```

## Exemplo de entrada

See [`exemplo/chargers.json`](exemplo/chargers.json). Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Edite o JSON e passe ao comando `plan`, ou envie via POST para `/api/plan`.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1879","porta":18790}` |
| GET | `/api/demo` | resultado da demo determinística |
| POST | `/api/plan` | planeja a partir de JSON como o exemplo |

## Testes

```bash
make check
```

Os testes cobrem o núcleo de domínio, a API local, a interface trilíngue (dicionários EN/PT/ES com chaves idênticas, seletor, preferência salva, inglês padrão) e estes três READMEs linkados entre si.

## Privacidade

Local e privado por desenho: o servidor escuta só em `127.0.0.1`, sem conta, sem telemetria, sem CDN e sem requisição externa. Seus dados nunca saem desta máquina.

## Limites honestos

Apenas estimativa de planejamento: a recarga real desacelera perto do cheio, tarifas e impostos variam e a fiação de casa deve ser conferida por eletricista habilitado antes de instalar wallbox.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
