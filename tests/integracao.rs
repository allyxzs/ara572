use ara572::exemplo::{demo_json, loja_demo, LOJA_JSON};
use ara572::grafico::grafico_svg;
use ara572::json;
use ara572::nucleo::{analisar, dias_desde_epoch, fmt_reais, loja_do_json, HOJE_DEMO};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

#[test]
fn demo_pedidos_e_status() {
    let loja = loja_demo();
    let a = analisar(&loja, HOJE_DEMO).unwrap();
    assert_eq!((a.total_pedidos, a.pedidos_validos), (20, 19));
    let status: Vec<(&str, usize)> =
        a.por_status.iter().map(|(s, q)| (s.as_str(), *q)).collect();
    assert_eq!(
        status,
        vec![
            ("aguardando_pagamento", 2),
            ("pago", 1),
            ("separando", 2),
            ("enviado", 3),
            ("entregue", 11),
            ("cancelado", 1),
        ]
    );
}

#[test]
fn demo_ticket_frete_e_receita() {
    let a = analisar(&loja_demo(), HOJE_DEMO).unwrap();
    // conferido à mão a partir de exemplo/loja.json (cancelado fora)
    assert_eq!(a.receita_produtos, 3042.41);
    assert_eq!(a.receita_frete, 214.70);
    assert_eq!(a.receita_total, 3257.11);
    assert_eq!(a.ticket_medio, 160.13);
    assert_eq!(a.ticket_com_frete, 171.43);
    assert_eq!(a.frete_medio, 11.30);
    assert_eq!((a.frete_gratis, a.frete_gratis_pct), (6, 31.6));
    assert_eq!(a.frete_sobre_ticket_pct, 7.1);
    assert_eq!(a.itens_por_pedido, 1.79);
    assert_eq!(a.desconto_total, 121.19);
    assert_eq!(a.por_canal[0], ("site".to_string(), 10, 2008.19));
    assert_eq!(a.por_canal[1], ("marketplace".to_string(), 5, 636.92));
    assert_eq!(a.por_canal[2], ("whatsapp".to_string(), 4, 612.0));
}

#[test]
fn demo_funil_de_conversao() {
    let a = analisar(&loja_demo(), HOJE_DEMO).unwrap();
    let quantidades: Vec<u64> = a.funil.iter().map(|(_, q, _)| *q).collect();
    assert_eq!(quantidades, vec![1240, 618, 132, 44, 19]);
    let conversoes: Vec<f64> = a.funil.iter().map(|(_, _, c)| *c).collect();
    assert_eq!(conversoes, vec![100.0, 49.8, 21.4, 33.3, 43.2]);
    assert_eq!(a.conversao_geral_pct, 1.5);
    assert_eq!(a.abandono_carrinho_pct, 66.7);
    assert_eq!(a.abandono_checkout_pct, 56.8);
}

#[test]
fn demo_pos_venda_e_alertas() {
    let a = analisar(&loja_demo(), HOJE_DEMO).unwrap();
    assert_eq!((a.trocas_total, a.trocas_pendentes), (2, 1));
    assert_eq!(a.valor_em_trocas, 177.30);
    assert_eq!(a.taxa_troca_pct, 18.2); // 2 trocas / 11 entregues
    assert_eq!(a.alertas.len(), 3);
    assert!(a.alertas.iter().any(|x| x.contains("PF-1012") && x.contains("6 dias")));
    assert!(a.alertas.iter().any(|x| x.contains("PF-1008") && x.contains("10 dias")));
    assert!(a.alertas.iter().any(|x| x.contains("PF-1007") && x.contains("7 dias")));
    // checkout > 50%, carrinho > 60%, troca > 8% (frete 7,1% não dispara)
    assert_eq!(a.recomendacoes.len(), 3);
}

#[test]
fn funil_incoerente_e_status_desconhecido_sao_erro() {
    let v = json::analisar(
        r#"{"funil":{"visitas":10,"visualizacoes_produto":20,"adicoes_carrinho":1,
            "checkouts_iniciados":1,"pedidos":1},"pedidos":[]}"#,
    )
    .unwrap();
    assert!(loja_do_json(&v).unwrap_err().contains("funil incoerente"));

    let v = json::analisar(
        r#"{"funil":{"visitas":10,"visualizacoes_produto":5,"adicoes_carrinho":2,
            "checkouts_iniciados":1,"pedidos":1},
            "pedidos":[{"id":"X1","data":"2026-12-01","canal":"site","status":"voando",
            "itens":1,"valor_produtos":10,"frete":5}]}"#,
    )
    .unwrap();
    assert!(loja_do_json(&v).unwrap_err().contains("status desconhecido"));

    let v = json::analisar(
        r#"{"funil":{"visitas":10,"visualizacoes_produto":5,"adicoes_carrinho":2,
            "checkouts_iniciados":1,"pedidos":1},
            "pedidos":[{"id":"X1","data":"2026-02-30","canal":"site","status":"pago",
            "itens":1,"valor_produtos":10,"frete":5}]}"#,
    )
    .unwrap();
    assert!(loja_do_json(&v).is_err());
}

#[test]
fn loja_vazia_nao_divide_por_zero() {
    let v = json::analisar(
        r#"{"loja":"vazia","funil":{"visitas":0,"visualizacoes_produto":0,
            "adicoes_carrinho":0,"checkouts_iniciados":0,"pedidos":0},"pedidos":[]}"#,
    )
    .unwrap();
    let loja = loja_do_json(&v).unwrap();
    let a = analisar(&loja, HOJE_DEMO).unwrap();
    assert_eq!((a.ticket_medio, a.frete_medio, a.conversao_geral_pct), (0.0, 0.0, 0.0));
    assert_eq!(a.recomendacoes.len(), 1);
}

#[test]
fn formato_reais_e_datas() {
    assert_eq!(fmt_reais(1234.5), "R$ 1.234,50");
    assert_eq!(fmt_reais(0.0), "R$ 0,00");
    assert_eq!(fmt_reais(160.13), "R$ 160,13");
    assert_eq!(dias_desde_epoch("1970-01-01").unwrap(), 0);
    assert_eq!(
        dias_desde_epoch("2026-12-15").unwrap() - dias_desde_epoch("2026-12-05").unwrap(),
        10
    );
    assert!(dias_desde_epoch("2026-02-29").is_err()); // 2026 não é bissexto
    assert!(dias_desde_epoch("2024-02-29").is_ok());
}

#[test]
fn json_parser_e_escape() {
    let v = json::analisar(r#"{"a":[1,2.5,"xç\n",true,null],"b":{"c":"d"}}"#).unwrap();
    assert_eq!(v.get("b").unwrap().get("c").unwrap().texto(), Some("d"));
    assert_eq!(v.get("a").unwrap().lista().unwrap()[1].numero(), Some(2.5));
    assert_eq!(json::escapar("a\"b\nç"), "\"a\\\"b\\nç\"");
    assert!(json::analisar("{invalido").is_err());
    assert!(json::analisar(LOJA_JSON).is_ok());
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(demo_json(), demo_json());
    assert!(demo_json().contains("\"ticket_medio\":160.13"));
    assert!(demo_json().contains("\"taxa_troca_pct\":18.2"));
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    let asset = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/grafico.svg"
    ))
    .unwrap();
    assert_eq!(svg, asset);
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_pagina_e_post() {
    let porta = 15720;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara572"))
        .args(["serve", &porta.to_string()])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let _servidor = Servidor(filho);
    let mut health = String::new();
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            health = requisicao(
                porta,
                "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            );
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(health.contains("200 OK"), "health: {health}");
    assert!(health.contains("\"ok\":true"));
    assert!(health.contains("\"agente\":\"ara572\""));
    assert!(health.contains(&format!("\"porta\":{porta}")));

    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(pagina.contains("FRÁGIL"), "página sem a caixa");
    assert!(pagina.contains("ESTE LADO"));

    let demo = requisicao(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(demo.contains("\"conversao_geral_pct\":1.5"));

    let corpo = r#"{"loja":"teste","hoje":"2026-12-15","funil":{"visitas":100,"visualizacoes_produto":50,"adicoes_carrinho":10,"checkouts_iniciados":4,"pedidos":2},"pedidos":[{"id":"T1","data":"2026-12-14","canal":"site","status":"entregue","itens":2,"valor_produtos":200,"frete":20,"desconto":0},{"id":"T2","data":"2026-12-14","canal":"site","status":"entregue","itens":1,"valor_produtos":100,"frete":0,"desconto":0}],"trocas":[{"pedido_id":"T1","data_solicitacao":"2026-12-15","motivo":"tamanho","status":"solicitada","valor":100}]}"#;
    let pedido = format!(
        "POST /api/loja HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    let resposta = requisicao(porta, &pedido);
    assert!(resposta.contains("\"ticket_medio\":150"), "resposta: {resposta}");
    assert!(resposta.contains("\"frete_medio\":10"));
    assert!(resposta.contains("\"taxa_troca_pct\":50"));
    assert!(resposta.contains("\"conversao_geral_pct\":2"));

    let corpo_ruim = r#"{"funil":{"visitas":1}}"#;
    let pedido = format!(
        "POST /api/loja HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo_ruim.len(),
        corpo_ruim
    );
    assert!(requisicao(porta, &pedido).contains("400"));
}
