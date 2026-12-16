//! grafico.rs — radar SVG determinístico gerado pelo próprio código,
//! com os percentuais da demonstração. Azul profundo e neon azul.

use crate::nucleo::{demo, DIMENSOES};

fn ponto(cx: f64, cy: f64, raio: f64, eixo: usize) -> (f64, f64) {
    // Eixos: cima, direita, baixo, esquerda.
    let angulo = -std::f64::consts::FRAC_PI_2 + eixo as f64 * std::f64::consts::FRAC_PI_2;
    (cx + raio * angulo.cos(), cy + raio * angulo.sin())
}

pub fn grafico_svg() -> String {
    let a = demo();
    let (w, h) = (880, 560);
    let (cx, cy, r) = (440.0, 285.0, 185.0);
    let mut partes = vec![
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">"),
        format!("<rect width=\"{w}\" height=\"{h}\" rx=\"24\" fill=\"#030b24\"/>"),
        "<text x=\"48\" y=\"52\" font-family=\"DejaVu Sans, sans-serif\" font-size=\"24\" font-weight=\"bold\" fill=\"#e8f0ff\">ARA 131 · Radar de estratégias</text>".to_string(),
        format!(
            "<text x=\"48\" y=\"82\" font-family=\"DejaVu Sans, sans-serif\" font-size=\"15\" fill=\"#93a8d8\">demonstração · nível geral {}% ({})</text>",
            a.geral, a.nivel
        ),
    ];
    // Anéis de grade em 25/50/75/100%.
    for fracao in [0.25, 0.5, 0.75, 1.0] {
        let pontos: Vec<String> = (0..4)
            .map(|eixo| {
                let (x, y) = ponto(cx, cy, r * fracao, eixo);
                format!("{x:.1},{y:.1}")
            })
            .collect();
        partes.push(format!(
            "<polygon points=\"{}\" fill=\"none\" stroke=\"#1d2f5e\" stroke-width=\"1.5\"/>",
            pontos.join(" ")
        ));
    }
    for eixo in 0..4 {
        let (x, y) = ponto(cx, cy, r, eixo);
        partes.push(format!(
            "<line x1=\"{cx:.0}\" y1=\"{cy:.0}\" x2=\"{x:.1}\" y2=\"{y:.1}\" stroke=\"#1d2f5e\" stroke-width=\"1.5\"/>"
        ));
        let (lx, ly) = ponto(cx, cy, r + 38.0, eixo);
        let ancora = match eixo {
            1 => "start",
            3 => "end",
            _ => "middle",
        };
        partes.push(format!(
            "<text x=\"{lx:.1}\" y=\"{ly:.1}\" text-anchor=\"{ancora}\" font-family=\"DejaVu Sans, sans-serif\" font-size=\"16\" fill=\"#c7d6ff\">{} · {}%</text>",
            DIMENSOES[eixo], a.percentuais[eixo]
        ));
    }
    let poligono: Vec<String> = (0..4)
        .map(|eixo| {
            let (x, y) = ponto(cx, cy, r * a.percentuais[eixo] as f64 / 100.0, eixo);
            format!("{x:.1},{y:.1}")
        })
        .collect();
    partes.push(format!(
        "<polygon points=\"{}\" fill=\"rgba(59,130,246,0.35)\" stroke=\"#3b82f6\" stroke-width=\"3\" stroke-linejoin=\"round\"/>",
        poligono.join(" ")
    ));
    for eixo in 0..4 {
        let (x, y) = ponto(cx, cy, r * a.percentuais[eixo] as f64 / 100.0, eixo);
        partes.push(format!(
            "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"7\" fill=\"#60a5fa\"/>"
        ));
    }
    partes.push("</svg>".to_string());
    partes.join("\n") + "\n"
}
