//! web.rs — servidor HTTP local do ARA 131, só em 127.0.0.1:1310,
//! e a página (azul profundo, vidro, neon azul, radar como herói).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::nucleo::{
    avaliacao_json, avaliar, demo, extrair_respostas, perguntas_json, DATA_REFERENCIA,
    RESPOSTAS_DEMO,
};

pub const PORTA_PADRAO: u16 = 1310;
const LIMITE_CORPO: usize = 1024 * 1024;

pub fn pagina_html() -> String {
    PAGINA.to_string()
}

fn responder(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\ncontent-type: {tipo}; charset=utf-8\r\ncontent-length: {}\r\ncache-control: no-store\r\nconnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn tratar(mut stream: TcpStream) {
    let mut buffer = Vec::new();
    let mut pedaco = [0u8; 8192];
    // Lê até o fim dos cabeçalhos e depois o corpo pelo content-length.
    let mut cabecalho_fim = None;
    while cabecalho_fim.is_none() {
        match stream.read(&mut pedaco) {
            Ok(0) => return,
            Ok(n) => {
                buffer.extend_from_slice(&pedaco[..n]);
                cabecalho_fim = buffer
                    .windows(4)
                    .position(|j| j == b"\r\n\r\n")
                    .map(|p| p + 4);
                if buffer.len() > LIMITE_CORPO {
                    return;
                }
            }
            Err(_) => return,
        }
    }
    let fim = cabecalho_fim.unwrap();
    let cabecalho = String::from_utf8_lossy(&buffer[..fim]).to_string();
    let mut linhas = cabecalho.lines();
    let primeira = linhas.next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let tamanho: usize = cabecalho
        .lines()
        .find_map(|l| {
            l.to_lowercase()
                .strip_prefix("content-length:")
                .and_then(|v| v.trim().parse().ok())
        })
        .unwrap_or(0)
        .min(LIMITE_CORPO);
    while buffer.len() - fim < tamanho {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => buffer.extend_from_slice(&pedaco[..n]),
            Err(_) => break,
        }
    }
    let corpo = String::from_utf8_lossy(&buffer[fim..]).to_string();

    match (metodo.as_str(), caminho.as_str()) {
        ("GET", "/") => responder(&mut stream, "200 OK", "text/html", &pagina_html()),
        ("GET", "/api/health") => responder(
            &mut stream,
            "200 OK",
            "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara131\",\"porta\":{PORTA_PADRAO}}}"),
        ),
        ("GET", "/api/demo") => responder(
            &mut stream,
            "200 OK",
            "application/json",
            &format!(
                "{{\"ok\":true,\"agente\":\"ara131\",\"dataReferencia\":\"{DATA_REFERENCIA}\",\"respostas\":{:?},\"perguntas\":{},\"avaliacao\":{}}}",
                RESPOSTAS_DEMO,
                perguntas_json(),
                avaliacao_json(&demo())
            ),
        ),
        ("POST", "/api/avaliar") => {
            let resultado = extrair_respostas(&corpo).and_then(|r| avaliar(&r));
            match resultado {
                Ok(a) => responder(
                    &mut stream,
                    "200 OK",
                    "application/json",
                    &format!("{{\"ok\":true,\"avaliacao\":{}}}", avaliacao_json(&a)),
                ),
                Err(e) => responder(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!(
                        "{{\"ok\":false,\"erro\":\"{}\"}}",
                        e.replace('\\', "\\\\").replace('"', "\\\"")
                    ),
                ),
            }
        }
        _ => responder(
            &mut stream,
            "404 Not Found",
            "application/json",
            "{\"ok\":false,\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir_em(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            std::thread::spawn(move || tratar(stream));
        }
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 131 · Aprender a Aprender em http://127.0.0.1:{porta} (só local, Ctrl+C para sair)");
    servir_em(listener);
    Ok(())
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 131 · Aprender a Aprender</title>
<style>
  * { box-sizing: border-box; margin: 0; }
  body { background: #030b24; color: #e8f0ff; font-family: "Segoe UI", system-ui, sans-serif;
         min-height: 100vh; padding: 28px; background-image:
         radial-gradient(740px 440px at 14% -10%, rgba(59,130,246,.24), transparent 60%),
         radial-gradient(620px 420px at 98% 112%, rgba(147,51,234,.16), transparent 60%); }
  header { display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 14px; }
  h1 { font-size: 30px; } h1 b { color: #60a5fa; }
  .sub { color: #93a8d8; margin-top: 4px; font-size: 14px; }
  .pilulas { display: flex; gap: 8px; flex-wrap: wrap; }
  .pilula { border: 1px solid rgba(96,165,250,.45); background: rgba(255,255,255,.04); color: #dbeafe;
            padding: 9px 18px; border-radius: 999px; font-size: 14px; }
  .pilula.ativa { background: #3b82f6; color: #eaf2ff; font-weight: 700;
                  box-shadow: 0 0 24px rgba(59,130,246,.55); }
  main { display: grid; grid-template-columns: 520px 1fr; gap: 22px; margin-top: 24px; }
  @media (max-width: 960px) { main { grid-template-columns: 1fr; } }
  .cartao { background: rgba(255,255,255,.045); border: 1px solid rgba(96,165,250,.22);
            border-radius: 26px; padding: 24px; backdrop-filter: blur(14px);
            box-shadow: 0 18px 50px rgba(0,0,0,.55); }
  h2 { font-size: 17px; margin-bottom: 14px; }
  .geral { font-size: 56px; font-weight: 800; color: #60a5fa; text-align: center; }
  .nivel { text-align: center; color: #93a8d8; text-transform: uppercase; letter-spacing: 2px; font-size: 13px; }
  .pergunta { padding: 13px 0; border-bottom: 1px solid rgba(96,165,250,.14); }
  .pergunta p { font-size: 15px; line-height: 1.45; }
  .dim { color: #60a5fa; font-size: 12px; text-transform: uppercase; letter-spacing: 1.4px; }
  .escala { display: flex; gap: 7px; margin-top: 9px; }
  .escala button { flex: 1; padding: 8px 0; border-radius: 999px; cursor: pointer;
                   border: 1px solid rgba(96,165,250,.4); background: rgba(255,255,255,.04); color: #dbeafe; }
  .escala button.sel { background: #3b82f6; color: #fff; font-weight: 700;
                       box-shadow: 0 0 16px rgba(59,130,246,.5); }
  button.acao { background: #3b82f6; color: #fff; border: 0; font-weight: 700;
                padding: 13px 28px; border-radius: 999px; cursor: pointer; font-size: 15px;
                box-shadow: 0 0 22px rgba(59,130,246,.45); }
  ul { list-style: none; display: grid; gap: 8px; }
  li { background: rgba(255,255,255,.04); border-radius: 13px; padding: 11px 14px; font-size: 14px; line-height: 1.5; }
  li b { color: #60a5fa; }
  footer { color: #5f74a8; font-size: 13px; margin-top: 22px; }
</style>
</head>
<body>
<header>
  <div>
    <h1>ARA 131 · <b>Aprender a Aprender</b></h1>
    <p class="sub">Metacognição e estratégias para qualquer assunto — responda e veja seu radar.</p>
  </div>
  <nav class="pilulas">
    <span class="pilula ativa">radar</span>
    <span class="pilula">questionário</span>
    <span class="pilula">plano</span>
  </nav>
</header>
<main>
  <section class="cartao">
    <h2>Radar de estratégias</h2>
    <svg id="radar" viewBox="0 0 460 400" width="100%"></svg>
    <div class="geral" id="geral">—</div>
    <div class="nivel" id="nivel">nível geral</div>
  </section>
  <div style="display:grid;gap:22px;align-content:start">
    <section class="cartao">
      <h2>Com que frequência você faz isso? <span style="color:#93a8d8">(0 nunca · 3 sempre)</span></h2>
      <div id="perguntas"></div>
      <div style="margin-top:18px"><button class="acao" id="avaliar">Gerar meu plano</button></div>
    </section>
    <section class="cartao">
      <h2>Plano para fortalecer</h2>
      <ul id="plano"></ul>
    </section>
  </div>
</main>
<footer>ARA 131 roda só em 127.0.0.1:1310 — nenhum dado sai desta máquina.</footer>
<script>
  var respostas = [], perguntas = [];
  var NOMES = ["Planejamento", "Elaboração", "Recuperação ativa", "Monitoramento"];
  function ponto(cx, cy, r, eixo) {
    var ang = -Math.PI / 2 + eixo * Math.PI / 2;
    return [cx + r * Math.cos(ang), cy + r * Math.sin(ang)];
  }
  function desenharRadar(percentuais) {
    var cx = 230, cy = 195, r = 135, svg = "";
    [0.25, 0.5, 0.75, 1].forEach(function (f) {
      var pts = [0, 1, 2, 3].map(function (e) { return ponto(cx, cy, r * f, e).join(","); }).join(" ");
      svg += '<polygon points="' + pts + '" fill="none" stroke="#1d2f5e" stroke-width="1.5"/>';
    });
    [0, 1, 2, 3].forEach(function (e) {
      var p = ponto(cx, cy, r, e), rot = ponto(cx, cy, r + 30, e);
      var ancora = e === 1 ? "start" : (e === 3 ? "end" : "middle");
      svg += '<line x1="' + cx + '" y1="' + cy + '" x2="' + p[0] + '" y2="' + p[1] + '" stroke="#1d2f5e"/>';
      svg += '<text x="' + rot[0] + '" y="' + rot[1] + '" text-anchor="' + ancora +
             '" font-size="13" fill="#c7d6ff">' + NOMES[e] + " · " + percentuais[e] + "%</text>";
    });
    var poli = [0, 1, 2, 3].map(function (e) {
      return ponto(cx, cy, r * percentuais[e] / 100, e).join(",");
    }).join(" ");
    svg += '<polygon points="' + poli + '" fill="rgba(59,130,246,.35)" stroke="#3b82f6" ' +
           'stroke-width="3" stroke-linejoin="round" style="filter:drop-shadow(0 0 10px rgba(59,130,246,.6))"/>';
    [0, 1, 2, 3].forEach(function (e) {
      var p = ponto(cx, cy, r * percentuais[e] / 100, e);
      svg += '<circle cx="' + p[0] + '" cy="' + p[1] + '" r="6" fill="#60a5fa"/>';
    });
    document.getElementById("radar").innerHTML = svg;
  }
  function mostrar(avaliacao) {
    desenharRadar(avaliacao.dimensoes.map(function (d) { return d.percentual; }));
    document.getElementById("geral").textContent = avaliacao.geral + "%";
    document.getElementById("nivel").textContent =
      avaliacao.nivel + " · forte: " + avaliacao.maisForte + " · fortalecer: " + avaliacao.maisFraca;
    var plano = document.getElementById("plano"); plano.innerHTML = "";
    avaliacao.plano.forEach(function (item) {
      var li = document.createElement("li");
      li.innerHTML = "<b>" + item.dimensao + "</b> — " + item.estrategia;
      plano.appendChild(li);
    });
  }
  function desenharPerguntas() {
    var caixa = document.getElementById("perguntas"); caixa.innerHTML = "";
    perguntas.forEach(function (item, i) {
      var div = document.createElement("div"); div.className = "pergunta";
      var html = '<div class="dim">' + item.dimensao + "</div><p>" + item.pergunta + '</p><div class="escala">';
      [0, 1, 2, 3].forEach(function (v) {
        html += '<button data-i="' + i + '" data-v="' + v + '"' +
                (respostas[i] === v ? ' class="sel"' : "") + ">" + v + "</button>";
      });
      div.innerHTML = html + "</div>";
      caixa.appendChild(div);
    });
  }
  document.getElementById("perguntas").addEventListener("click", function (e) {
    var b = e.target.closest("button"); if (!b) return;
    respostas[Number(b.dataset.i)] = Number(b.dataset.v);
    desenharPerguntas();
  });
  document.getElementById("avaliar").addEventListener("click", function () {
    fetch("/api/avaliar", { method: "POST", headers: { "content-type": "application/json" },
      body: JSON.stringify({ respostas: respostas }) })
      .then(function (r) { return r.json(); })
      .then(function (d) { if (d.ok) mostrar(d.avaliacao); });
  });
  fetch("/api/demo").then(function (r) { return r.json(); }).then(function (d) {
    perguntas = d.perguntas; respostas = d.respostas.slice();
    desenharPerguntas(); mostrar(d.avaliacao);
  });
</script>
</body>
</html>
"##;
