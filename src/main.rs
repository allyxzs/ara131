//! CLI do ARA 131 Aprender a Aprender.

use std::process::ExitCode;

use ara131::grafico::grafico_svg;
use ara131::nucleo::{avaliar, extrair_respostas, formatar, texto_demo};
use ara131::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "ARA 131 · Aprender a Aprender — metacognição e estratégias (local e privado)

Uso:
  ara131 demo                        demonstração determinística offline
  ara131 avaliar <respostas.json>    radar e plano a partir das 12 respostas
  ara131 grafico [saida.svg]         radar SVG da demonstração
  ara131 serve                       UI + API em http://127.0.0.1:1310
  ara131 --version                   versão
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let resultado: Result<(), String> = (|| {
        match args.first().map(String::as_str) {
            Some("demo") => {
                println!("{}", texto_demo());
                Ok(())
            }
            Some("avaliar") => {
                let caminho = args
                    .get(1)
                    .ok_or("uso: ara131 avaliar <respostas.json>")?;
                let texto = std::fs::read_to_string(caminho)
                    .map_err(|e| format!("não consegui ler {caminho}: {e}"))?;
                let respostas = extrair_respostas(&texto)?;
                println!("{}", formatar(&avaliar(&respostas)?));
                Ok(())
            }
            Some("grafico") => {
                let saida = args.get(1).map(String::as_str).unwrap_or("assets/grafico.svg");
                std::fs::write(saida, grafico_svg())
                    .map_err(|e| format!("não consegui escrever {saida}: {e}"))?;
                println!("gráfico escrito em {saida}");
                Ok(())
            }
            Some("serve") => servir(PORTA_PADRAO).map_err(|e| e.to_string()),
            Some("--version") | Some("version") => {
                println!("ara131 {}", env!("CARGO_PKG_VERSION"));
                Ok(())
            }
            Some("--help") | Some("-h") | None => {
                print!("{AJUDA}");
                Ok(())
            }
            Some(outro) => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
        }
    })();
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
