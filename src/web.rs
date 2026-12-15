//! UI-objeto do ARA 572: uma caixa de papelão de encomenda — abas
//! superiores, fita adesiva no meio, etiqueta de envio com código de
//! barras, carimbo FRÁGIL e setas "este lado para cima". Servidor HTTP
//! mínimo só com stdlib, apenas em 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::exemplo::demo_json;
use crate::json::{self, escapar};
use crate::nucleo::{analisar, loja_do_json, HOJE_DEMO};

pub const PORTA_PADRAO: u16 = 5720;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 572 — E-commerce · caixa de encomenda</title>
<style>
*{box-sizing:border-box}body{margin:0;min-height:100vh;padding:30px 14px 44px;
font-family:"Courier New",Courier,monospace;color:#3d2c18;
background:repeating-linear-gradient(0deg,#4a3a28 0 46px,#43331f 46px 48px)}
h1{color:#f3e5c8;text-align:center;margin:0;font-size:30px;letter-spacing:2px}
.sub{color:#d8c69c;text-align:center;margin:6px 0 24px}
.caixa{max-width:900px;margin:0 auto;position:relative;
background:linear-gradient(160deg,#cfa76e,#bd9257 60%,#b3864c);
border:3px solid #7d5530;box-shadow:0 22px 46px rgba(0,0,0,.55);
padding:0 26px 28px}
.abas-caixa{display:flex;height:44px;margin:0 -26px}
.aba-topo{flex:1;background:linear-gradient(#dcb87e,#c9a06b);
border-bottom:3px solid #7d5530}
.aba-topo.esq{clip-path:polygon(0 0,100% 0,96% 100%,0 100%)}
.aba-topo.dir{clip-path:polygon(0 0,100% 0,100% 100%,4% 100%);
border-left:3px solid #7d5530}
.fita{position:absolute;top:0;bottom:0;left:50%;width:64px;transform:translateX(-50%);
background:rgba(240,230,205,.42);border-left:2px dashed rgba(125,85,48,.5);
border-right:2px dashed rgba(125,85,48,.5);pointer-events:none}
.setas{position:absolute;top:58px;right:22px;text-align:center;color:#6d4a26;
font-weight:bold;font-size:13px;line-height:1.15}
.setas .flechas{font-size:30px;letter-spacing:6px}
.fragil{position:absolute;top:150px;right:18px;border:4px solid #b3402e;color:#b3402e;
font-weight:bold;font-size:21px;letter-spacing:3px;padding:3px 12px;
transform:rotate(7deg);border-radius:4px;opacity:.88}
.etiqueta{background:#fffdf4;border:2px solid #8a6a3d;box-shadow:4px 5px 0 rgba(0,0,0,.25);
transform:rotate(-.7deg);margin:26px 150px 18px 6px;padding:16px 20px 14px}
.etiqueta .remetente{font-size:12px;letter-spacing:2px;color:#7d5530}
.etiqueta .loja{font-size:22px;font-weight:bold;margin:2px 0}
.etiqueta .destino{font-size:14px}
.codigo-barras{height:42px;margin-top:10px;
background:repeating-linear-gradient(90deg,#222 0 2px,transparent 2px 5px,
#222 5px 9px,transparent 9px 11px,#222 11px 12px,transparent 12px 16px)}
.codigo-num{text-align:center;letter-spacing:6px;font-size:13px}
.etiquetas-nav{display:flex;gap:8px;flex-wrap:wrap;margin:4px 0 0;position:relative;z-index:2}
.adesivo{font:inherit;font-weight:bold;font-size:14px;cursor:pointer;
background:#f3e5c8;color:#6d4a26;border:2px dashed #8a6a3d;border-bottom:none;
padding:8px 16px 10px;transform:rotate(-1deg)}
.adesivo.ativo{background:#fffdf4;color:#3d2c18;transform:rotate(0)}
.painel{background:#fffdf4;border:2px solid #8a6a3d;box-shadow:4px 5px 0 rgba(0,0,0,.22);
padding:22px 26px 20px;position:relative;z-index:1;min-height:360px}
.painel h2{margin:0 0 12px;font-size:19px;letter-spacing:1px;
border-bottom:2px dashed #c9b586;padding-bottom:7px}
.numeros{display:flex;gap:14px;flex-wrap:wrap;margin:10px 0 16px}
.numero{border:2px solid #8a6a3d;background:#f8efdb;padding:10px 14px;min-width:150px;flex:1}
.numero small{display:block;letter-spacing:1px;color:#7d5530;font-size:11px}
.numero b{font-size:23px}
.linha{display:flex;justify-content:space-between;gap:14px;padding:6px 2px;
border-bottom:1px dashed #d8c69c;font-size:15px}
.alerta{color:#b3402e;font-weight:bold}
table{width:100%;border-collapse:collapse;font-size:14px}
td,th{padding:6px 8px;border-bottom:1px dashed #d8c69c;text-align:left}
.carimbo{display:inline-block;border:2px solid #2e6f5e;color:#2e6f5e;font-weight:bold;
padding:0 7px;transform:rotate(-2deg);border-radius:3px;font-size:12px;letter-spacing:1px}
.carimbo.ruim{border-color:#b3402e;color:#b3402e}
.carimbo.meio{border-color:#96683a;color:#96683a}
.filtro{font:inherit;font-size:13px;font-weight:bold;cursor:pointer;margin:0 6px 10px 0;
background:#f3e5c8;border:2px dashed #8a6a3d;padding:5px 12px;color:#6d4a26}
.filtro.ativo{background:#2e6f5e;color:#fff;border-color:#1f4d40}
.funil-linha{display:flex;align-items:center;gap:12px;padding:7px 0;
border-bottom:1px dashed #d8c69c}
.funil-linha .quem{width:170px;font-weight:bold}
.trena{flex:1;height:24px;border:2px solid #8a6a3d;background:
repeating-linear-gradient(90deg,#f8efdb 0 9px,#e8d9b8 9px 10px);position:relative}
.trena i{display:block;height:100%;background:#96683a}
.trena i.final{background:#2e6f5e}
.funil-linha b{width:130px;text-align:right}
.campos{display:flex;gap:10px;flex-wrap:wrap;margin:8px 0}
.campos label{font-size:12px;letter-spacing:1px;color:#7d5530}
.campos input{display:block;font:inherit;font-size:16px;width:128px;padding:6px 8px;
border:2px solid #8a6a3d;background:#fff;margin-top:3px}
button.acao{font:inherit;font-weight:bold;font-size:15px;cursor:pointer;margin-top:8px;
background:#2e6f5e;color:#fff;border:2px solid #1f4d40;padding:8px 18px;border-radius:3px}
textarea{width:100%;height:130px;font:13px/1.45 "Courier New",monospace;padding:9px;
border:2px solid #8a6a3d;background:#fff}
.check{display:block;padding:7px 2px;border-bottom:1px dashed #d8c69c;cursor:pointer}
.check input{margin-right:9px;transform:scale(1.25)}
.rodape{text-align:center;color:#d8c69c;margin-top:22px;font-size:13px}
@media(max-width:640px){.etiqueta{margin-right:6px}.fragil{display:none}}
</style></head><body>
<h1>ARA 572 — E-COMMERCE</h1>
<p class="sub">loja virtual, checkout, frete e pós-venda · a caixa é sua, os números também · 100% local</p>
<div class="caixa">
  <div class="abas-caixa"><div class="aba-topo esq"></div><div class="aba-topo dir"></div></div>
  <div class="fita"></div>
  <div class="setas"><div class="flechas">↑↑</div>ESTE LADO<br>PARA CIMA</div>
  <div class="fragil">FRÁGIL</div>
  <div class="etiqueta" id="etiqueta">colando a etiqueta…</div>
  <div class="etiquetas-nav" id="nav"></div>
  <div class="painel" id="painel">abrindo a caixa…</div>
</div>
<p class="rodape">sem marketplace “ao vivo”, sem cotação de frete fingida: os números são os que você informa, guardados nesta máquina</p>
<script>
let dados=null, aba="Etiqueta", filtroStatus="todos";
const $=id=>document.getElementById(id);
const esc=s=>String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");
const pct=v=>String(v).replace(".",",")+"%";
const reais=v=>"R$ "+Number(v).toFixed(2).replace(".",",");
const ROT={visitas:"visitas",visualizacoes_produto:"viu o produto",
 adicoes_carrinho:"pôs no carrinho",checkouts_iniciados:"iniciou checkout",
 pedidos:"pediu",aguardando_pagamento:"aguardando pagamento",pago:"pago",
 separando:"separando",enviado:"enviado",entregue:"entregue",cancelado:"cancelado",
 solicitada:"solicitada",aprovada:"aprovada",aguardando_retorno:"aguardando retorno",
 concluida:"concluída",recusada:"recusada"};
async function carregar(){
  dados=await (await fetch("/api/demo")).json();
  etiqueta(); nav(); mostrar();
}
function etiqueta(){
  $("etiqueta").innerHTML=`<div class="remetente">REMETENTE · LOJA VIRTUAL</div>
  <div class="loja">${esc(dados.loja)}</div>
  <div class="destino">período ${esc(dados.periodo)} · referência ${dados.hoje}<br>
  conteúdo: ${dados.total_pedidos} pedidos · ticket ${reais(dados.ticket_medio)} ·
  conversão ${pct(dados.conversao_geral_pct)}</div>
  <div class="codigo-barras"></div>
  <div class="codigo-num">5720 5720 5720</div>`;
}
function nav(){
  $("nav").innerHTML=["Etiqueta","Pedidos","Funil","Pós-venda"].map(a=>
   `<button class="adesivo ${a===aba?"ativo":""}" data-aba="${a}">${a}</button>`).join("");
  document.querySelectorAll(".adesivo").forEach(b=>b.onclick=()=>{
    aba=b.dataset.aba; nav(); mostrar();});
}
function mostrar(){
  if(aba==="Etiqueta") painelEtiqueta();
  else if(aba==="Pedidos") painelPedidos();
  else if(aba==="Funil") painelFunil();
  else painelPosVenda();
}
function painelEtiqueta(){
  const d=dados;
  $("painel").innerHTML=`<h2>Resumo da encomenda</h2>
  <div class="numeros">
    <div class="numero"><small>RECEITA TOTAL</small><b>${reais(d.receita_total)}</b></div>
    <div class="numero"><small>TICKET MÉDIO</small><b>${reais(d.ticket_medio)}</b></div>
    <div class="numero"><small>FRETE MÉDIO</small><b>${reais(d.frete_medio)}</b></div>
    <div class="numero"><small>CONVERSÃO GERAL</small><b>${pct(d.conversao_geral_pct)}</b></div>
  </div>
  <div class="linha"><span>pedidos (válidos / total)</span><b>${d.pedidos_validos} / ${d.total_pedidos}</b></div>
  <div class="linha"><span>receita de produtos (líquida de desconto)</span><b>${reais(d.receita_produtos)}</b></div>
  <div class="linha"><span>receita de frete · frete grátis</span>
    <b>${reais(d.receita_frete)} · ${d.frete_gratis} pedidos (${pct(d.frete_gratis_pct)})</b></div>
  <div class="linha"><span>ticket com frete · itens por pedido</span>
    <b>${reais(d.ticket_com_frete)} · ${String(d.itens_por_pedido).replace(".",",")}</b></div>
  <div class="linha"><span>canais (receita)</span><b>${d.por_canal.map(
    c=>esc(c.canal)+" "+reais(c.receita_total)).join(" · ")}</b></div>
  ${d.alertas.map(a=>`<div class="linha"><span class="alerta">⚠ ${esc(a)}</span></div>`).join("")}
  <h2 style="margin-top:18px">Recados do expedidor</h2>
  ${d.recomendacoes.map(r=>`<div class="linha"><span>✎ ${esc(r)}</span></div>`).join("")}
  <h2 style="margin-top:18px">Cole o JSON da sua loja e analise aqui</h2>
  <p>Formato do <b>exemplo/loja.json</b>: funil informado, pedidos e trocas. Nada sai desta máquina.</p>
  <textarea id="json-loja" placeholder='{"loja":"minha loja","funil":{...},"pedidos":[...],"trocas":[...]}'></textarea>
  <button class="acao" id="analisar">Analisar nesta máquina</button>
  <span id="erro-json" class="alerta"></span>`;
  $("analisar").onclick=async()=>{
    const r=await fetch("/api/loja",{method:"POST",
      headers:{"Content-Type":"application/json"},body:$("json-loja").value});
    const corpo=await r.json();
    if(!r.ok){$("erro-json").textContent=" "+(corpo.erro||"JSON inválido");return;}
    dados=corpo; etiqueta(); mostrar();
  };
}
function carimboStatus(s){
  const classe=s==="entregue"?"":(s==="cancelado"||s==="aguardando_pagamento"?"ruim":"meio");
  return `<span class="carimbo ${classe}">${(ROT[s]||s).toUpperCase()}</span>`;
}
function painelPedidos(){
  const d=dados;
  const lista=d.pedidos.filter(p=>filtroStatus==="todos"||p.status===filtroStatus);
  $("painel").innerHTML=`<h2>Pedidos na caixa (${lista.length} de ${d.total_pedidos})</h2>
  <div><button class="filtro ${filtroStatus==="todos"?"ativo":""}" data-s="todos">todos</button>
  ${d.por_status.map(s=>`<button class="filtro ${filtroStatus===s.status?"ativo":""}"
    data-s="${s.status}">${ROT[s.status]} ${s.pedidos}</button>`).join("")}</div>
  <table><tr><th>pedido</th><th>data</th><th>canal</th><th>itens</th>
  <th>produtos</th><th>frete</th><th>total</th><th>status</th></tr>
  ${lista.map(p=>`<tr><td><b>${esc(p.id)}</b></td><td>${p.data}</td><td>${esc(p.canal)}</td>
    <td>${p.itens}</td><td>${reais(p.valor_produtos-p.desconto)}</td>
    <td>${p.frete===0?"grátis":reais(p.frete)}</td><td><b>${reais(p.total)}</b></td>
    <td>${carimboStatus(p.status)}</td></tr>`).join("")}</table>`;
  document.querySelectorAll(".filtro").forEach(b=>b.onclick=()=>{
    filtroStatus=b.dataset.s; painelPedidos();});
}
function painelFunil(){
  const d=dados, maior=d.funil[0].quantidade||1;
  $("painel").innerHTML=`<h2>Funil de conversão (números informados)</h2>
  ${d.funil.map((e,i)=>`<div class="funil-linha"><span class="quem">${ROT[e.etapa]}</span>
    <span class="trena"><i class="${i===d.funil.length-1?"final":""}"
      style="width:${100*Math.sqrt(e.quantidade/maior)}%"></i></span>
    <b>${e.quantidade}${i?" ("+pct(e.conversao_etapa_pct)+")":""}</b></div>`).join("")}
  <div class="linha"><span>conversão geral (visita → pedido)</span><b>${pct(d.conversao_geral_pct)}</b></div>
  <div class="linha"><span>abandono de carrinho</span><b>${pct(d.abandono_carrinho_pct)}</b></div>
  <div class="linha"><span>abandono no checkout</span><b>${pct(d.abandono_checkout_pct)}</b></div>
  <h2 style="margin-top:18px">Ajuste os números do funil e recalcule</h2>
  <div class="campos">${d.funil.map(e=>`<label>${ROT[e.etapa].toUpperCase()}
    <input type="number" min="0" id="funil-${e.etapa}" value="${e.quantidade}"></label>`).join("")}</div>
  <button class="acao" id="recalcular">Recalcular funil</button>
  <span id="erro-funil" class="alerta"></span>`;
  $("recalcular").onclick=async()=>{
    const funil={};
    for(const e of dados.funil) funil[e.etapa]=Number($("funil-"+e.etapa).value);
    const corpo={loja:dados.loja,periodo:dados.periodo,hoje:dados.hoje,funil,
      pedidos:dados.pedidos,trocas:dados.trocas};
    const r=await fetch("/api/loja",{method:"POST",
      headers:{"Content-Type":"application/json"},body:JSON.stringify(corpo)});
    const resposta=await r.json();
    if(!r.ok){$("erro-funil").textContent=" "+(resposta.erro||"funil inválido");return;}
    dados=resposta; etiqueta(); painelFunil();
  };
}
function painelPosVenda(){
  const d=dados;
  $("painel").innerHTML=`<h2>Pós-venda e trocas</h2>
  <div class="numeros">
    <div class="numero"><small>TROCAS SOLICITADAS</small><b>${d.trocas_total}</b></div>
    <div class="numero"><small>PENDENTES</small><b>${d.trocas_pendentes}</b></div>
    <div class="numero"><small>TAXA DE TROCA</small><b>${pct(d.taxa_troca_pct)}</b></div>
    <div class="numero"><small>VALOR EM TROCAS</small><b>${reais(d.valor_em_trocas)}</b></div>
  </div>
  <p>Taxa de troca = solicitações ÷ pedidos entregues (só quem recebeu pode trocar).</p>
  <div class="linha"><span>motivos</span><b>${d.trocas_por_motivo.length?
    d.trocas_por_motivo.map(m=>esc(m.motivo)+" "+m.trocas).join(" · "):"nenhuma troca"}</b></div>
  <table><tr><th>pedido</th><th>solicitada em</th><th>motivo</th><th>valor</th><th>status</th></tr>
  ${d.trocas.map(t=>`<tr><td><b>${esc(t.pedido_id)}</b></td><td>${t.data_solicitacao}</td>
    <td>${esc(t.motivo)}</td><td>${reais(t.valor)}</td>
    <td>${carimboStatus(t.status)}</td></tr>`).join("")}</table>
  <h2 style="margin-top:18px">Conferência antes de fechar a caixa</h2>
  ${["responder trocas pendentes há mais de 5 dias",
     "cobrar pedidos aguardando pagamento há mais de 3 dias",
     "rastrear enviados há mais de 7 dias",
     "revisar abandono de carrinho/checkout da semana"].map(i=>
    `<label class="check"><input type="checkbox">${i}</label>`).join("")}`;
}
carregar();
</script></body></html>
"##;

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = match codigo {
        200 => "200 OK",
        404 => "404 Not Found",
        _ => "400 Bad Request",
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn tratar(mut stream: std::net::TcpStream, porta: u16) {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 8192];
    let mut corpo_inicio = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&pedaco[..n]);
                if corpo_inicio.is_none() {
                    if let Some(pos) = buf.windows(4).position(|j| j == b"\r\n\r\n") {
                        corpo_inicio = Some(pos + 4);
                        let cabecalhos = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for linha in cabecalhos.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(inicio) = corpo_inicio {
                    if buf.len() >= inicio + tamanho_corpo {
                        break;
                    }
                }
                if buf.len() > 2_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buf);
    let mut partes = texto.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
    let corpo = corpo_inicio.map(|i| &texto[i..]).unwrap_or("");

    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara572\",\"porta\":{porta}}}"),
        ),
        ("GET", "/api/demo") => {
            responder(&mut stream, 200, "application/json; charset=utf-8", &demo_json())
        }
        ("POST", "/api/loja") => {
            let resultado = json::analisar(corpo).and_then(|v| {
                let hoje = v
                    .get("hoje")
                    .and_then(|h| h.texto())
                    .unwrap_or(HOJE_DEMO)
                    .to_string();
                loja_do_json(&v).and_then(|loja| analisar(&loja, &hoje).map(|a| a.json(&loja)))
            });
            match resultado {
                Ok(json_saida) => {
                    responder(&mut stream, 200, "application/json; charset=utf-8", &json_saida)
                }
                Err(e) => responder(
                    &mut stream,
                    400,
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", escapar(&e)),
                ),
            }
        }
        _ => responder(
            &mut stream,
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 572 E-commerce em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for conexao in ouvinte.incoming() {
        match conexao {
            Ok(stream) => {
                std::thread::spawn(move || tratar(stream, porta));
            }
            Err(_) => break,
        }
    }
    Ok(())
}
