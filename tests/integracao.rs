//! Testes de integração do ARA 131: núcleo, demo, gráfico e servidor.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use ara131::grafico::grafico_svg;
use ara131::nucleo::{avaliar, demo, extrair_respostas, texto_demo, DIMENSOES};
use ara131::web::{pagina_html, servir_em};

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(texto_demo(), texto_demo());
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    assert!(svg.contains("Recuperação ativa · 22%"));
    assert!(svg.contains("#3b82f6"));
}

#[test]
fn plano_ataca_as_duas_mais_fracas() {
    let a = demo();
    let dimensoes_do_plano: Vec<&str> =
        a.plano.iter().map(|(d, _)| DIMENSOES[*d]).collect();
    assert!(dimensoes_do_plano.contains(&"Recuperação ativa"));
    assert_eq!(a.plano.len(), 6);
}

#[test]
fn avaliar_extremos_e_erros() {
    assert_eq!(avaliar(&[3; 12]).unwrap().percentuais, [100; 4]);
    assert!(avaliar(&[1; 11]).is_err());
    assert!(extrair_respostas("{}").is_err());
}

#[test]
fn pagina_tem_radar_e_questionario() {
    let pagina = pagina_html();
    assert!(pagina.contains("Aprender a Aprender"));
    assert!(pagina.contains("radar"));
    assert!(pagina.contains("/api/avaliar"));
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    stream.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    stream.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_e_avaliar() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || servir_em(listener));

    let health = requisicao(porta, "GET /api/health HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara131\""), "{health}");
    assert!(health.contains("\"porta\":1310"), "{health}");

    let demo_resp = requisicao(porta, "GET /api/demo HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(demo_resp.contains("\"geral\":53"), "{demo_resp}");

    let corpo = "{\"respostas\":[3,3,3,3,3,3,3,3,3,3,3,3]}";
    let pedido = format!(
        "POST /api/avaliar HTTP/1.1\r\nhost: x\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    let avaliacao = requisicao(porta, &pedido);
    assert!(avaliacao.contains("\"geral\":100"), "{avaliacao}");

    let corpo_ruim = "{\"respostas\":[1,2]}";
    let pedido_ruim = format!(
        "POST /api/avaliar HTTP/1.1\r\nhost: x\r\ncontent-length: {}\r\n\r\n{}",
        corpo_ruim.len(),
        corpo_ruim
    );
    let erro = requisicao(porta, &pedido_ruim);
    assert!(erro.contains("400"), "{erro}");

    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(pagina.contains("Aprender a Aprender"));
}
