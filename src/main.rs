//! CLI do ARA 572 E-commerce: demo, loja, grafico, serve.

use std::process::ExitCode;

use ara572::exemplo::demo_json;
use ara572::grafico::grafico_svg;
use ara572::json;
use ara572::nucleo::{analisar, fmt1, fmt_reais, loja_do_json, HOJE_DEMO, VERSAO};
use ara572::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 572 · E-commerce — loja virtual, checkout, frete e pós-venda
Pedidos, funil de conversão, ticket/frete médios e trocas, 100% local.

Uso:
  ara572 demo                    demonstração determinística offline (JSON)
  ara572 loja <arquivo.json> [--hoje AAAA-MM-DD]
                                 analisa a loja do arquivo (funil informado,
                                 pedidos e trocas) e imprime o resumo
  ara572 grafico [caminho]       gera o SVG do funil (padrão: assets/grafico.svg)
  ara572 serve [porta]           caixa de encomenda em http://127.0.0.1:5720/
  ara572 --version | --help

Exemplo:
  ara572 loja exemplo/loja.json --hoje 2026-12-15

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e os números
são os que você informa no arquivo — sem marketplace, cotação de frete
ou pagamento \"ao vivo\". Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {msg}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match comando {
        "demo" => {
            println!("{}", demo_json());
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("ara572 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não gravei {caminho}: {e}")),
            }
        }
        "serve" => {
            let porta: u16 = args
                .get(1)
                .map(|s| s.parse().unwrap_or(PORTA_PADRAO))
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&e),
            }
        }
        "loja" => {
            let Some(caminho) = args.get(1) else {
                return erro("uso: ara572 loja <arquivo.json> [--hoje AAAA-MM-DD]");
            };
            let hoje = args
                .windows(2)
                .find(|j| j[0] == "--hoje")
                .map(|j| j[1].as_str())
                .unwrap_or(HOJE_DEMO);
            let resultado = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))
                .and_then(|t| json::analisar(&t))
                .and_then(|v| loja_do_json(&v))
                .and_then(|loja| analisar(&loja, hoje).map(|a| (loja, a)));
            match resultado {
                Ok((loja, a)) => {
                    println!("{} · {} · referência {hoje}", loja.nome, loja.periodo);
                    println!(
                        "pedidos {} ({} válidos) · receita {} (produtos {} + frete {})",
                        a.total_pedidos,
                        a.pedidos_validos,
                        fmt_reais(a.receita_total),
                        fmt_reais(a.receita_produtos),
                        fmt_reais(a.receita_frete)
                    );
                    println!(
                        "ticket médio {} (com frete {}) · frete médio {} · frete grátis {}/{} ({}%) · itens/pedido {}",
                        fmt_reais(a.ticket_medio),
                        fmt_reais(a.ticket_com_frete),
                        fmt_reais(a.frete_medio),
                        a.frete_gratis,
                        a.pedidos_validos,
                        fmt1(a.frete_gratis_pct),
                        fmt1(a.itens_por_pedido)
                    );
                    print!("status:");
                    for (status, qtd) in &a.por_status {
                        print!(" {status} {qtd} ·");
                    }
                    println!();
                    print!("funil:");
                    for (etapa, qtd, conversao) in &a.funil {
                        print!(" {etapa} {qtd} ({}%) →", fmt1(*conversao));
                    }
                    println!(
                        " conversão geral {}% · abandono carrinho {}% · checkout {}%",
                        fmt1(a.conversao_geral_pct),
                        fmt1(a.abandono_carrinho_pct),
                        fmt1(a.abandono_checkout_pct)
                    );
                    println!(
                        "pós-venda: {} trocas ({} pendentes, {}) · taxa de troca {}% sobre entregues",
                        a.trocas_total,
                        a.trocas_pendentes,
                        fmt_reais(a.valor_em_trocas),
                        fmt1(a.taxa_troca_pct)
                    );
                    for alerta in &a.alertas {
                        println!("⚠ {alerta}");
                    }
                    for rec in &a.recomendacoes {
                        println!("✎ {rec}");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        outro => erro(&format!("comando desconhecido: {outro} (tente --help)")),
    }
}
