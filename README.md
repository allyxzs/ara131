# ARA 131 · Aprender a Aprender

![Demonstração do ARA 131](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="Logo do ARA 131">

> **Quem sabe como aprende, aprende qualquer coisa.**

O ARA 131 é o agente de **metacognição** da família ARA: um questionário de
12 perguntas mede suas estratégias de estudo em quatro dimensões —
**planejamento, elaboração, recuperação ativa e monitoramento** — e devolve
um **radar de estratégias** com um plano prático para fortalecer as duas
dimensões mais fracas. Vale para qualquer assunto: idioma, programação,
concurso, instrumento. Tudo roda **na sua máquina**, em Rust sem nenhuma
crate externa.

![Interface do ARA 131](assets/print.png)

## O que ele faz

- **Questionário de estratégias** — 12 perguntas, escala de 0 (nunca) a 3
  (sempre), 3 por dimensão.
- **Radar de estratégias** — percentual por dimensão, nível geral
  (começando → autônomo), dimensão mais forte e a fortalecer.
- **Plano gerado** — seis práticas concretas mirando as duas dimensões mais
  fracas, sem conselho genérico.
- **UI azul profundo com vidro e neon azul** — radar como herói,
  questionário interativo com pílulas de escala e plano na hora.

![Radar da demonstração](assets/grafico.svg)

## Demonstração

```bash
./bin/ara131 demo
```

Saída real da demonstração (dados fictícios fixos, offline):

```text
ARA 131 · Aprender a Aprender — demonstração (dados fictícios, offline)
Data de referência: 2026-12-16
Respostas da demo (0=nunca … 3=sempre): [2, 1, 2, 3, 2, 2, 1, 0, 1, 2, 2, 1]

Nível geral: 53% (em construção)
Radar de estratégias:
  Planejamento        56% ███████████
  Elaboração          78% ████████████████
  Recuperação ativa   22% ████
  Monitoramento       56% ███████████
Mais forte: Elaboração · a fortalecer: Recuperação ativa
Plano para as duas dimensões mais fracas:
  * [Recuperação ativa] Ao terminar um bloco, feche tudo e escreva o que lembra.
  * [Recuperação ativa] Transforme títulos em perguntas e responda sem olhar.
  * [Recuperação ativa] Agende revisões em +1, +3, +7 e +14 dias (o ARA 130 ajuda).
  * [Planejamento] Escreva o objetivo da sessão numa frase antes de abrir o material.
  * [Planejamento] Quebre o assunto em blocos de 25 minutos com uma meta por bloco.
  * [Planejamento] Deixe material, água e celular longe prontos antes de sentar.
```

## Como rodar

Pré-requisito: Rust/cargo. Nenhuma crate é baixada.

```bash
./bin/ara131 serve                          # UI + API em http://127.0.0.1:1310
./bin/ara131 avaliar exemplo/respostas.json
./bin/ara131 grafico assets/grafico.svg
make check                                  # testes + gráfico byte a byte + demo
```

## Formato das respostas

```json
{ "respostas": [2, 1, 2, 3, 2, 2, 1, 0, 1, 2, 2, 1] }
```

Doze inteiros de 0 a 3, na ordem das perguntas (veja `GET /api/demo` para o
texto de cada uma e sua dimensão).

## API local

Servidor só em `127.0.0.1:1310`:

| Rota | Método | O que faz |
| --- | --- | --- |
| `/` | GET | Interface web |
| `/api/health` | GET | `{"ok":true,"agente":"ara131","porta":1310}` |
| `/api/demo` | GET | Perguntas, respostas da demo e avaliação |
| `/api/avaliar` | POST | Avalia `{"respostas":[...]}` e devolve radar + plano |

## Testes

```bash
cargo test   # ou: make test
```

Cobrem o núcleo (percentuais, plano, erros), demo e gráfico determinísticos
e o servidor (health/demo/POST/página/erro 400).

## Privacidade

Local e privado por desenho: o servidor escuta apenas em `127.0.0.1`, não há
CDN, fonte externa, telemetria nem qualquer chamada de rede.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
