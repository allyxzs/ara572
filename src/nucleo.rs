//! Núcleo do ARA 572 E-commerce: pedidos e status, funil de conversão,
//! ticket médio, frete médio e pós-venda/trocas — a partir dos números
//! que a própria loja informa (arquivo JSON). Nada é consultado na rede:
//! sem marketplace "ao vivo", sem frete cotado de verdade, sem pagamento.

use crate::json::{escapar, lista_textos, Valor};

pub const VERSAO: &str = "1.0.0";
pub const HOJE_DEMO: &str = "2026-12-15";

pub const STATUS_PEDIDO: [&str; 6] = [
    "aguardando_pagamento",
    "pago",
    "separando",
    "enviado",
    "entregue",
    "cancelado",
];
pub const STATUS_TROCA: [&str; 5] = [
    "solicitada",
    "aprovada",
    "aguardando_retorno",
    "concluida",
    "recusada",
];
pub const ETAPAS_FUNIL: [&str; 5] = [
    "visitas",
    "visualizacoes_produto",
    "adicoes_carrinho",
    "checkouts_iniciados",
    "pedidos",
];

pub fn arred1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}
pub fn arred2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}
pub fn fmt1(x: f64) -> String {
    format!("{:.1}", x).replace('.', ",")
}
/// R$ 1.234,56 (separador de milhar com ponto, decimal com vírgula).
pub fn fmt_reais(x: f64) -> String {
    let sinal = if x < 0.0 { "-" } else { "" };
    let centavos = (x.abs() * 100.0).round() as i64;
    let inteiro = (centavos / 100).to_string();
    let mut agrupado = String::new();
    for (i, c) in inteiro.chars().enumerate() {
        if i > 0 && (inteiro.len() - i) % 3 == 0 {
            agrupado.push('.');
        }
        agrupado.push(c);
    }
    format!("{sinal}R$ {agrupado},{:02}", centavos % 100)
}

/// Dias desde 1970-01-01 para uma data civil AAAA-MM-DD (algoritmo de
/// Howard Hinnant), com validação de mês/dia e ano bissexto.
pub fn dias_desde_epoch(data: &str) -> Result<i64, String> {
    let partes: Vec<&str> = data.split('-').collect();
    if partes.len() != 3 {
        return Err(format!("data inválida (esperado AAAA-MM-DD): {data}"));
    }
    let ano: i64 = partes[0].parse().map_err(|_| format!("ano inválido: {data}"))?;
    let mes: i64 = partes[1].parse().map_err(|_| format!("mês inválido: {data}"))?;
    let dia: i64 = partes[2].parse().map_err(|_| format!("dia inválido: {data}"))?;
    if !(1..=12).contains(&mes) {
        return Err(format!("mês fora de 1..12: {data}"));
    }
    let bissexto = ano % 4 == 0 && (ano % 100 != 0 || ano % 400 == 0);
    let dias_no_mes = [31, if bissexto { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if dia < 1 || dia > dias_no_mes[(mes - 1) as usize] {
        return Err(format!("dia inválido para o mês: {data}"));
    }
    let a = if mes <= 2 { ano - 1 } else { ano };
    let era = if a >= 0 { a } else { a - 399 } / 400;
    let yoe = a - era * 400;
    let mp = (mes + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Ok(era * 146097 + doe - 719468)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pedido {
    pub id: String,
    pub data: String,
    pub canal: String,
    pub status: String,
    pub itens: u32,
    pub valor_produtos: f64,
    pub frete: f64,
    pub desconto: f64,
}
impl Pedido {
    /// Valor dos produtos já com desconto (sem frete).
    pub fn liquido(&self) -> f64 {
        arred2(self.valor_produtos - self.desconto)
    }
    /// Total que o cliente paga: produtos − desconto + frete.
    pub fn total(&self) -> f64 {
        arred2(self.valor_produtos - self.desconto + self.frete)
    }
    pub fn json(&self) -> String {
        format!(
            "{{\"id\":{},\"data\":{},\"canal\":{},\"status\":{},\"itens\":{},\
             \"valor_produtos\":{},\"frete\":{},\"desconto\":{},\"total\":{}}}",
            escapar(&self.id),
            escapar(&self.data),
            escapar(&self.canal),
            escapar(&self.status),
            self.itens,
            num(self.valor_produtos),
            num(self.frete),
            num(self.desconto),
            num(self.total()),
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Troca {
    pub pedido_id: String,
    pub data_solicitacao: String,
    pub motivo: String,
    pub status: String,
    pub valor: f64,
}
impl Troca {
    pub fn pendente(&self) -> bool {
        !matches!(self.status.as_str(), "concluida" | "recusada")
    }
    pub fn json(&self) -> String {
        format!(
            "{{\"pedido_id\":{},\"data_solicitacao\":{},\"motivo\":{},\"status\":{},\"valor\":{}}}",
            escapar(&self.pedido_id),
            escapar(&self.data_solicitacao),
            escapar(&self.motivo),
            escapar(&self.status),
            num(self.valor),
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Loja {
    pub nome: String,
    pub periodo: String,
    /// Contagens informadas do funil, na ordem de ETAPAS_FUNIL.
    pub funil: [u64; 5],
    pub pedidos: Vec<Pedido>,
    pub trocas: Vec<Troca>,
}

/// Número JSON sem zeros desnecessários (160.13, 11.3, 19).
pub fn num(x: f64) -> String {
    let r = arred2(x);
    if r == r.trunc() {
        format!("{}", r as i64)
    } else {
        let s = format!("{r:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn texto_obrigatorio(v: &Valor, chave: &str, onde: &str) -> Result<String, String> {
    v.get(chave)
        .and_then(|x| x.texto())
        .map(str::to_string)
        .ok_or_else(|| format!("{onde}: falta o campo de texto \"{chave}\""))
}
fn numero_obrigatorio(v: &Valor, chave: &str, onde: &str) -> Result<f64, String> {
    let n = v
        .get(chave)
        .and_then(|x| x.numero())
        .ok_or_else(|| format!("{onde}: falta o campo numérico \"{chave}\""))?;
    if n < 0.0 {
        return Err(format!("{onde}: \"{chave}\" não pode ser negativo ({n})"));
    }
    Ok(n)
}

/// Lê a loja do JSON informado pelo usuário, validando status, datas e
/// valores. Erros apontam o pedido/campo — nada é "corrigido" em silêncio.
pub fn loja_do_json(v: &Valor) -> Result<Loja, String> {
    let nome = v
        .get("loja")
        .and_then(|x| x.texto())
        .unwrap_or("minha loja")
        .to_string();
    let periodo = v
        .get("periodo")
        .and_then(|x| x.texto())
        .unwrap_or("")
        .to_string();
    let funil_v = v.get("funil").ok_or("falta o objeto \"funil\" com as contagens informadas")?;
    let mut funil = [0u64; 5];
    for (i, etapa) in ETAPAS_FUNIL.iter().enumerate() {
        let n = numero_obrigatorio(funil_v, etapa, "funil")?;
        if n.fract() != 0.0 {
            return Err(format!("funil: \"{etapa}\" precisa ser contagem inteira ({n})"));
        }
        funil[i] = n as u64;
    }
    for j in 1..5 {
        if funil[j] > funil[j - 1] {
            return Err(format!(
                "funil incoerente: {} ({}) maior que {} ({})",
                ETAPAS_FUNIL[j], funil[j], ETAPAS_FUNIL[j - 1], funil[j - 1]
            ));
        }
    }
    let pedidos_v = v
        .get("pedidos")
        .and_then(|x| x.lista())
        .ok_or("falta a lista \"pedidos\"")?;
    let mut pedidos = Vec::new();
    for (i, p) in pedidos_v.iter().enumerate() {
        let onde = format!("pedidos[{i}]");
        let id = texto_obrigatorio(p, "id", &onde)?;
        let onde = format!("pedido {id}");
        let data = texto_obrigatorio(p, "data", &onde)?;
        dias_desde_epoch(&data).map_err(|e| format!("{onde}: {e}"))?;
        let status = texto_obrigatorio(p, "status", &onde)?;
        if !STATUS_PEDIDO.contains(&status.as_str()) {
            return Err(format!(
                "{onde}: status desconhecido \"{status}\" (válidos: {})",
                STATUS_PEDIDO.join(", ")
            ));
        }
        let itens = numero_obrigatorio(p, "itens", &onde)?;
        if itens < 1.0 || itens.fract() != 0.0 {
            return Err(format!("{onde}: \"itens\" precisa ser inteiro ≥ 1 ({itens})"));
        }
        pedidos.push(Pedido {
            id,
            data,
            canal: texto_obrigatorio(p, "canal", &onde)?,
            status,
            itens: itens as u32,
            valor_produtos: numero_obrigatorio(p, "valor_produtos", &onde)?,
            frete: numero_obrigatorio(p, "frete", &onde)?,
            desconto: p.get("desconto").and_then(|x| x.numero()).unwrap_or(0.0),
        });
    }
    let mut trocas = Vec::new();
    if let Some(lista) = v.get("trocas").and_then(|x| x.lista()) {
        for (i, t) in lista.iter().enumerate() {
            let onde = format!("trocas[{i}]");
            let data = texto_obrigatorio(t, "data_solicitacao", &onde)?;
            dias_desde_epoch(&data).map_err(|e| format!("{onde}: {e}"))?;
            let status = texto_obrigatorio(t, "status", &onde)?;
            if !STATUS_TROCA.contains(&status.as_str()) {
                return Err(format!(
                    "{onde}: status de troca desconhecido \"{status}\" (válidos: {})",
                    STATUS_TROCA.join(", ")
                ));
            }
            trocas.push(Troca {
                pedido_id: texto_obrigatorio(t, "pedido_id", &onde)?,
                data_solicitacao: data,
                motivo: texto_obrigatorio(t, "motivo", &onde)?,
                status,
                valor: numero_obrigatorio(t, "valor", &onde)?,
            });
        }
    }
    Ok(Loja { nome, periodo, funil, pedidos, trocas })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub hoje: String,
    pub total_pedidos: usize,
    /// Pedidos que contam para receita/ticket/frete: todos menos cancelados.
    pub pedidos_validos: usize,
    pub por_status: Vec<(String, usize)>,
    pub receita_produtos: f64, // produtos − desconto, sem frete
    pub receita_frete: f64,
    pub receita_total: f64, // produtos − desconto + frete
    pub ticket_medio: f64,  // receita_produtos / pedidos_validos
    pub ticket_com_frete: f64,
    pub frete_medio: f64,
    pub frete_gratis: usize,
    pub frete_gratis_pct: f64,
    pub frete_sobre_ticket_pct: f64,
    pub itens_por_pedido: f64,
    pub desconto_total: f64,
    pub por_canal: Vec<(String, usize, f64)>, // canal, pedidos válidos, receita total
    /// (etapa, contagem, conversão da etapa anterior %; 1ª etapa = 100)
    pub funil: Vec<(String, u64, f64)>,
    pub conversao_geral_pct: f64, // pedidos do funil / visitas
    pub abandono_carrinho_pct: f64,
    pub abandono_checkout_pct: f64,
    pub trocas_total: usize,
    pub trocas_pendentes: usize,
    pub valor_em_trocas: f64,
    /// Trocas solicitadas / pedidos entregues (só entregue pode trocar).
    pub taxa_troca_pct: f64,
    pub trocas_por_motivo: Vec<(String, usize)>,
    pub alertas: Vec<String>,
    pub recomendacoes: Vec<String>,
}

fn pct(parte: f64, todo: f64) -> f64 {
    if todo > 0.0 {
        arred1(100.0 * parte / todo)
    } else {
        0.0
    }
}

pub fn analisar(loja: &Loja, hoje: &str) -> Result<Analise, String> {
    let hoje_dias = dias_desde_epoch(hoje)?;
    let validos: Vec<&Pedido> =
        loja.pedidos.iter().filter(|p| p.status != "cancelado").collect();
    let n = validos.len();
    let receita_produtos = arred2(validos.iter().map(|p| p.liquido()).sum());
    let receita_frete = arred2(validos.iter().map(|p| p.frete).sum());
    let receita_total = arred2(receita_produtos + receita_frete);
    let ticket_medio = if n > 0 { arred2(receita_produtos / n as f64) } else { 0.0 };
    let frete_medio = if n > 0 { arred2(receita_frete / n as f64) } else { 0.0 };
    let frete_gratis = validos.iter().filter(|p| p.frete == 0.0).count();

    let por_status: Vec<(String, usize)> = STATUS_PEDIDO
        .iter()
        .map(|s| (s.to_string(), loja.pedidos.iter().filter(|p| p.status == *s).count()))
        .collect();

    let mut canais: Vec<(String, usize, f64)> = Vec::new();
    for p in &validos {
        match canais.iter_mut().find(|(c, _, _)| *c == p.canal) {
            Some((_, qtd, receita)) => {
                *qtd += 1;
                *receita = arred2(*receita + p.total());
            }
            None => canais.push((p.canal.clone(), 1, p.total())),
        }
    }
    canais.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));

    let funil: Vec<(String, u64, f64)> = ETAPAS_FUNIL
        .iter()
        .enumerate()
        .map(|(i, etapa)| {
            let conversao = if i == 0 {
                100.0
            } else {
                pct(loja.funil[i] as f64, loja.funil[i - 1] as f64)
            };
            (etapa.to_string(), loja.funil[i], conversao)
        })
        .collect();

    let entregues = loja.pedidos.iter().filter(|p| p.status == "entregue").count();
    let mut motivos: Vec<(String, usize)> = Vec::new();
    for t in &loja.trocas {
        match motivos.iter_mut().find(|(m, _)| *m == t.motivo) {
            Some((_, qtd)) => *qtd += 1,
            None => motivos.push((t.motivo.clone(), 1)),
        }
    }
    motivos.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    let mut alertas = Vec::new();
    if loja.funil[4] as usize != n {
        alertas.push(format!(
            "funil informa {} pedidos, mas a lista tem {n} pedidos válidos (sem cancelados) — confira se são o mesmo período/recorte",
            loja.funil[4]
        ));
    }
    for p in &loja.pedidos {
        let idade = hoje_dias - dias_desde_epoch(&p.data)?;
        if p.status == "aguardando_pagamento" && idade > 3 {
            alertas.push(format!(
                "pedido {} aguardando pagamento há {idade} dias ({})",
                p.id, fmt_reais(p.total())
            ));
        }
        if p.status == "enviado" && idade > 7 {
            alertas.push(format!("pedido {} enviado há {idade} dias e ainda não entregue", p.id));
        }
    }
    for t in &loja.trocas {
        let idade = hoje_dias - dias_desde_epoch(&t.data_solicitacao)?;
        if t.pendente() && idade > 5 {
            alertas.push(format!(
                "troca do pedido {} ({}) pendente há {idade} dias",
                t.pedido_id, t.motivo
            ));
        }
    }

    let abandono_carrinho = pct(
        (loja.funil[2] - loja.funil[3]) as f64,
        loja.funil[2] as f64,
    );
    let abandono_checkout = pct(
        (loja.funil[3] - loja.funil[4]) as f64,
        loja.funil[3] as f64,
    );
    let taxa_troca = pct(loja.trocas.len() as f64, entregues as f64);
    let frete_sobre_ticket = pct(frete_medio, ticket_medio);

    let mut recomendacoes = Vec::new();
    if abandono_checkout > 50.0 {
        recomendacoes.push(format!(
            "abandono no checkout de {}%: revise frete/prazo exibidos e formas de pagamento antes de investir em tráfego",
            fmt1(abandono_checkout)
        ));
    }
    if abandono_carrinho > 60.0 {
        recomendacoes.push(format!(
            "abandono de carrinho de {}%: teste lembrete de carrinho e frete grátis acima de um valor próximo ao ticket médio ({})",
            fmt1(abandono_carrinho),
            fmt_reais(ticket_medio)
        ));
    }
    if frete_sobre_ticket > 12.0 {
        recomendacoes.push(format!(
            "frete médio de {} pesa {}% do ticket: avalie subsídio parcial ou retirada no local",
            fmt_reais(frete_medio),
            fmt1(frete_sobre_ticket)
        ));
    }
    if taxa_troca > 8.0 && entregues >= 5 {
        let principal = motivos.first().map(|(m, _)| m.as_str()).unwrap_or("—");
        recomendacoes.push(format!(
            "taxa de troca de {}% sobre entregues (motivo principal: {principal}): revise descrição/medidas e embalagem",
            fmt1(taxa_troca)
        ));
    }
    if recomendacoes.is_empty() {
        recomendacoes.push(
            "nenhum gargalo acima dos limiares (checkout 50%, carrinho 60%, frete 12% do ticket, troca 8%): mantenha o acompanhamento semanal"
                .to_string(),
        );
    }

    Ok(Analise {
        hoje: hoje.to_string(),
        total_pedidos: loja.pedidos.len(),
        pedidos_validos: n,
        por_status,
        receita_produtos,
        receita_frete,
        receita_total,
        ticket_medio,
        ticket_com_frete: if n > 0 { arred2(receita_total / n as f64) } else { 0.0 },
        frete_medio,
        frete_gratis,
        frete_gratis_pct: pct(frete_gratis as f64, n as f64),
        frete_sobre_ticket_pct: frete_sobre_ticket,
        itens_por_pedido: if n > 0 {
            arred2(validos.iter().map(|p| p.itens as f64).sum::<f64>() / n as f64)
        } else {
            0.0
        },
        desconto_total: arred2(validos.iter().map(|p| p.desconto).sum()),
        por_canal: canais,
        funil,
        conversao_geral_pct: pct(loja.funil[4] as f64, loja.funil[0] as f64),
        abandono_carrinho_pct: abandono_carrinho,
        abandono_checkout_pct: abandono_checkout,
        trocas_total: loja.trocas.len(),
        trocas_pendentes: loja.trocas.iter().filter(|t| t.pendente()).count(),
        valor_em_trocas: arred2(loja.trocas.iter().map(|t| t.valor).sum()),
        taxa_troca_pct: taxa_troca,
        trocas_por_motivo: motivos,
        alertas,
        recomendacoes,
    })
}

impl Analise {
    pub fn json(&self, loja: &Loja) -> String {
        let status: Vec<String> = self
            .por_status
            .iter()
            .map(|(s, q)| format!("{{\"status\":{},\"pedidos\":{q}}}", escapar(s)))
            .collect();
        let canais: Vec<String> = self
            .por_canal
            .iter()
            .map(|(c, q, r)| {
                format!(
                    "{{\"canal\":{},\"pedidos\":{q},\"receita_total\":{}}}",
                    escapar(c),
                    num(*r)
                )
            })
            .collect();
        let funil: Vec<String> = self
            .funil
            .iter()
            .map(|(e, q, conv)| {
                format!(
                    "{{\"etapa\":{},\"quantidade\":{q},\"conversao_etapa_pct\":{}}}",
                    escapar(e),
                    num(*conv)
                )
            })
            .collect();
        let motivos: Vec<String> = self
            .trocas_por_motivo
            .iter()
            .map(|(m, q)| format!("{{\"motivo\":{},\"trocas\":{q}}}", escapar(m)))
            .collect();
        let pedidos: Vec<String> = loja.pedidos.iter().map(|p| p.json()).collect();
        let trocas: Vec<String> = loja.trocas.iter().map(|t| t.json()).collect();
        format!(
            "{{\"loja\":{},\"periodo\":{},\"hoje\":{},\"total_pedidos\":{},\
             \"pedidos_validos\":{},\"por_status\":[{}],\"receita_produtos\":{},\
             \"receita_frete\":{},\"receita_total\":{},\"ticket_medio\":{},\
             \"ticket_com_frete\":{},\"frete_medio\":{},\"frete_gratis\":{},\
             \"frete_gratis_pct\":{},\"frete_sobre_ticket_pct\":{},\
             \"itens_por_pedido\":{},\"desconto_total\":{},\"por_canal\":[{}],\
             \"funil\":[{}],\"conversao_geral_pct\":{},\"abandono_carrinho_pct\":{},\
             \"abandono_checkout_pct\":{},\"trocas_total\":{},\"trocas_pendentes\":{},\
             \"valor_em_trocas\":{},\"taxa_troca_pct\":{},\"trocas_por_motivo\":[{}],\
             \"alertas\":{},\"recomendacoes\":{},\"pedidos\":[{}],\"trocas\":[{}]}}",
            escapar(&loja.nome),
            escapar(&loja.periodo),
            escapar(&self.hoje),
            self.total_pedidos,
            self.pedidos_validos,
            status.join(","),
            num(self.receita_produtos),
            num(self.receita_frete),
            num(self.receita_total),
            num(self.ticket_medio),
            num(self.ticket_com_frete),
            num(self.frete_medio),
            self.frete_gratis,
            num(self.frete_gratis_pct),
            num(self.frete_sobre_ticket_pct),
            num(self.itens_por_pedido),
            num(self.desconto_total),
            canais.join(","),
            funil.join(","),
            num(self.conversao_geral_pct),
            num(self.abandono_carrinho_pct),
            num(self.abandono_checkout_pct),
            self.trocas_total,
            self.trocas_pendentes,
            num(self.valor_em_trocas),
            num(self.taxa_troca_pct),
            motivos.join(","),
            lista_textos(&self.alertas),
            lista_textos(&self.recomendacoes),
            pedidos.join(","),
            trocas.join(","),
        )
    }
}
