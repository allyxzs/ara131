//! Núcleo do ARA 131: questionário de estratégias de aprendizagem.
//!
//! Quatro dimensões da metacognição — planejamento, elaboração,
//! recuperação ativa e monitoramento — com 3 perguntas cada,
//! respostas de 0 (nunca) a 3 (sempre). A avaliação devolve o radar
//! (percentual por dimensão), a dimensão mais forte e a mais fraca e
//! um plano com práticas concretas para as duas mais fracas.

pub const DIMENSOES: [&str; 4] = [
    "Planejamento",
    "Elaboração",
    "Recuperação ativa",
    "Monitoramento",
];

/// (pergunta, índice da dimensão)
pub const PERGUNTAS: [(&str, usize); 12] = [
    ("Antes de estudar, defino o que quero conseguir ao final da sessão.", 0),
    ("Divido o assunto em partes e decido a ordem antes de começar.", 0),
    ("Preparo o material e o ambiente antes, sem interrupções no meio.", 0),
    ("Relaciono o conteúdo novo com algo que já sei ou já vivi.", 1),
    ("Explico o assunto com minhas palavras, como se ensinasse alguém.", 1),
    ("Crio exemplos próprios em vez de só reler os do material.", 1),
    ("Fecho o material e tento lembrar de cabeça o que estudei.", 2),
    ("Faço perguntas a mim mesmo e respondo sem consultar.", 2),
    ("Reviso o conteúdo em dias espaçados, não só na véspera.", 2),
    ("Percebo quando não entendi e volto naquele ponto específico.", 3),
    ("No fim, confiro o que aprendi comparando com o objetivo inicial.", 3),
    ("Ajusto a estratégia quando percebo que não está funcionando.", 3),
];

const ESTRATEGIAS: [[&str; 3]; 4] = [
    [
        "Escreva o objetivo da sessão numa frase antes de abrir o material.",
        "Quebre o assunto em blocos de 25 minutos com uma meta por bloco.",
        "Deixe material, água e celular longe prontos antes de sentar.",
    ],
    [
        "Ensine o conteúdo em voz alta para uma plateia imaginária.",
        "Crie um exemplo seu para cada conceito novo, por escrito.",
        "Desenhe um mapa ligando o assunto novo ao que você já domina.",
    ],
    [
        "Ao terminar um bloco, feche tudo e escreva o que lembra.",
        "Transforme títulos em perguntas e responda sem olhar.",
        "Agende revisões em +1, +3, +7 e +14 dias (o ARA 130 ajuda).",
    ],
    [
        "Marque com um ponto de interrogação cada trecho não entendido.",
        "Termine comparando: o que eu sei agora que não sabia antes?",
        "Se travou 10 minutos, troque de estratégia: exemplo, desenho ou pausa.",
    ],
];

#[derive(Debug, Clone, PartialEq)]
pub struct Avaliacao {
    pub percentuais: [u32; 4],
    pub geral: u32,
    pub nivel: &'static str,
    pub mais_forte: usize,
    pub mais_fraca: usize,
    pub plano: Vec<(usize, &'static str)>,
}

pub fn avaliar(respostas: &[i64]) -> Result<Avaliacao, String> {
    if respostas.len() != PERGUNTAS.len() {
        return Err(format!(
            "esperadas {} respostas, recebidas {}",
            PERGUNTAS.len(),
            respostas.len()
        ));
    }
    let mut somas = [0i64; 4];
    for (i, &r) in respostas.iter().enumerate() {
        if !(0..=3).contains(&r) {
            return Err(format!("resposta {} fora da escala 0..3: {}", i + 1, r));
        }
        somas[PERGUNTAS[i].1] += r;
    }
    // Cada dimensão tem 3 perguntas x 3 = 9 pontos máximos.
    let percentuais: [u32; 4] = std::array::from_fn(|d| ((somas[d] * 100 + 4) / 9) as u32);
    let total: i64 = somas.iter().sum();
    let geral = ((total * 100 + 18) / 36) as u32;
    let nivel = match geral {
        0..=39 => "começando",
        40..=64 => "em construção",
        65..=84 => "sólido",
        _ => "autônomo",
    };
    let mais_forte = (0..4).max_by_key(|&d| percentuais[d]).unwrap();
    let mais_fraca = (0..4).min_by_key(|&d| percentuais[d]).unwrap();
    // Plano: práticas das duas dimensões mais fracas (sem repetir).
    let mut ordem: Vec<usize> = (0..4).collect();
    ordem.sort_by_key(|&d| percentuais[d]);
    let mut plano = Vec::new();
    for &d in ordem.iter().take(2) {
        for estrategia in ESTRATEGIAS[d] {
            plano.push((d, estrategia));
        }
    }
    Ok(Avaliacao {
        percentuais,
        geral,
        nivel,
        mais_forte,
        mais_fraca,
        plano,
    })
}

/// Extrai os inteiros de um texto como `{"respostas": [2, 1, ...]}`
/// ou de uma lista pura `[2, 1, ...]`. Suficiente e honesto para o
/// formato de entrada do agente, sem parser JSON completo.
pub fn extrair_respostas(texto: &str) -> Result<Vec<i64>, String> {
    let inicio = texto
        .find('[')
        .ok_or_else(|| "não achei a lista de respostas [...]".to_string())?;
    let fim = texto
        .rfind(']')
        .ok_or_else(|| "lista de respostas sem fechar ]".to_string())?;
    if fim <= inicio {
        return Err("lista de respostas vazia ou malformada".to_string());
    }
    let mut respostas = Vec::new();
    for parte in texto[inicio + 1..fim].split(',') {
        let parte = parte.trim();
        if parte.is_empty() {
            continue;
        }
        let valor: i64 = parte
            .parse()
            .map_err(|_| format!("resposta não é número inteiro: {parte:?}"))?;
        respostas.push(valor);
    }
    Ok(respostas)
}

pub const RESPOSTAS_DEMO: [i64; 12] = [2, 1, 2, 3, 2, 2, 1, 0, 1, 2, 2, 1];
pub const DATA_REFERENCIA: &str = "2026-12-16";

pub fn demo() -> Avaliacao {
    avaliar(&RESPOSTAS_DEMO).expect("respostas da demo são válidas")
}

pub fn formatar(a: &Avaliacao) -> String {
    let mut linhas = vec![
        format!("Nível geral: {}% ({})", a.geral, a.nivel),
        "Radar de estratégias:".to_string(),
    ];
    for d in 0..4 {
        let barras = (a.percentuais[d] as usize * 20 + 50) / 100;
        linhas.push(format!(
            "  {:<18} {:>3}% {}",
            DIMENSOES[d],
            a.percentuais[d],
            "█".repeat(barras)
        ));
    }
    linhas.push(format!(
        "Mais forte: {} · a fortalecer: {}",
        DIMENSOES[a.mais_forte], DIMENSOES[a.mais_fraca]
    ));
    linhas.push("Plano para as duas dimensões mais fracas:".to_string());
    for (d, estrategia) in &a.plano {
        linhas.push(format!("  * [{}] {}", DIMENSOES[*d], estrategia));
    }
    linhas.join("\n")
}

pub fn texto_demo() -> String {
    format!(
        "ARA 131 · Aprender a Aprender — demonstração (dados fictícios, offline)\n\
         Data de referência: {DATA_REFERENCIA}\n\
         Respostas da demo (0=nunca … 3=sempre): {:?}\n\n{}",
        RESPOSTAS_DEMO,
        formatar(&demo())
    )
}

fn escapar_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn avaliacao_json(a: &Avaliacao) -> String {
    let dims: Vec<String> = (0..4)
        .map(|d| {
            format!(
                "{{\"nome\":\"{}\",\"percentual\":{}}}",
                escapar_json(DIMENSOES[d]),
                a.percentuais[d]
            )
        })
        .collect();
    let plano: Vec<String> = a
        .plano
        .iter()
        .map(|(d, e)| {
            format!(
                "{{\"dimensao\":\"{}\",\"estrategia\":\"{}\"}}",
                escapar_json(DIMENSOES[*d]),
                escapar_json(e)
            )
        })
        .collect();
    format!(
        "{{\"geral\":{},\"nivel\":\"{}\",\"dimensoes\":[{}],\"maisForte\":\"{}\",\"maisFraca\":\"{}\",\"plano\":[{}]}}",
        a.geral,
        a.nivel,
        dims.join(","),
        escapar_json(DIMENSOES[a.mais_forte]),
        escapar_json(DIMENSOES[a.mais_fraca]),
        plano.join(",")
    )
}

pub fn perguntas_json() -> String {
    let itens: Vec<String> = PERGUNTAS
        .iter()
        .map(|(p, d)| {
            format!(
                "{{\"pergunta\":\"{}\",\"dimensao\":\"{}\"}}",
                escapar_json(p),
                escapar_json(DIMENSOES[*d])
            )
        })
        .collect();
    format!("[{}]", itens.join(","))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn demo_bate_os_numeros() {
        let a = demo();
        assert_eq!(a.percentuais, [56, 78, 22, 56]);
        assert_eq!(a.geral, 53);
        assert_eq!(DIMENSOES[a.mais_forte], "Elaboração");
        assert_eq!(DIMENSOES[a.mais_fraca], "Recuperação ativa");
        assert_eq!(a.plano.len(), 6);
    }

    #[test]
    fn extremos_da_escala() {
        assert_eq!(avaliar(&[3; 12]).unwrap().geral, 100);
        assert_eq!(avaliar(&[0; 12]).unwrap().nivel, "começando");
    }

    #[test]
    fn entradas_invalidas() {
        assert!(avaliar(&[1, 2]).is_err());
        assert!(avaliar(&[9; 12]).is_err());
        assert!(extrair_respostas("sem lista").is_err());
        assert_eq!(
            extrair_respostas("{\"respostas\": [2, 1, 2]}").unwrap(),
            vec![2, 1, 2]
        );
    }
}
