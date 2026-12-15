# ARA 572 · E-commerce

![demo](assets/demo.gif)

<img src="assets/logo.svg" alt="logo do ARA 572: caixa de papelão com etiqueta de envio e carimbo FRÁGIL" width="140">

**Sua loja virtual dentro de uma caixa de encomenda** — pedidos e status,
funil de conversão, ticket médio, frete médio e pós-venda/trocas, a partir
dos números que você mesmo informa. 100% local, em Rust só com a biblioteca
padrão (zero crates externas).

> ARA 572 · E-commerce — loja virtual, checkout, frete e pós-venda (família ARA 5xx)

## O que ele faz

Você guarda um arquivo JSON com os números da sua loja — contagens do funil
(visitas → produto → carrinho → checkout → pedidos), a lista de pedidos e as
trocas do pós-venda — e o ARA 572 calcula, sem sair da sua máquina:

- **Pedidos e status**: aguardando pagamento, pago, separando, enviado,
  entregue e cancelado (cancelado fica fora de receita/ticket/frete).
- **Funil de conversão**: conversão de cada etapa, conversão geral
  (visita → pedido) e abandono de carrinho e de checkout.
- **Ticket médio** (produtos líquidos de desconto, sem frete; também com
  frete), **frete médio**, frete grátis (quantidade e %), peso do frete no
  ticket, itens por pedido e receita por canal.
- **Pós-venda**: trocas solicitadas/pendentes, valor em trocas, motivos e
  **taxa de troca** (solicitações ÷ pedidos entregues).
- **Alertas de atraso**: pagamento aguardando há mais de 3 dias, enviado há
  mais de 7 dias, troca pendente há mais de 5 dias.
- **Recomendações por limiares abertos** (abandono de checkout > 50%,
  carrinho > 60%, frete > 12% do ticket, troca > 8%) — regra simples e
  auditável, sem "IA" fingida.

Nada é consultado na rede: sem marketplace "ao vivo", sem cotação de frete
de verdade e sem processamento de pagamento. Se o funil informado não bater
com a lista de pedidos, ele avisa em vez de corrigir em silêncio.

## Exemplo conferido (demo)

A demo usa a loja fictícia **Papel & Fio** (`exemplo/loja.json`: funil
informado, 20 pedidos, 2 trocas, referência fixa em 2026-12-15):

```console
$ ./bin/ara572 loja exemplo/loja.json --hoje 2026-12-15
Papel & Fio (loja fictícia da demo) · 2026-11-28 a 2026-12-15 · referência 2026-12-15
pedidos 20 (19 válidos) · receita R$ 3.257,11 (produtos R$ 3.042,41 + frete R$ 214,70)
ticket médio R$ 160,13 (com frete R$ 171,43) · frete médio R$ 11,30 · frete grátis 6/19 (31,6%) · itens/pedido 1,8
status: aguardando_pagamento 2 · pago 1 · separando 2 · enviado 3 · entregue 11 · cancelado 1 ·
funil: visitas 1240 (100,0%) → visualizacoes_produto 618 (49,8%) → adicoes_carrinho 132 (21,4%) → checkouts_iniciados 44 (33,3%) → pedidos 19 (43,2%) → conversão geral 1,5% · abandono carrinho 66,7% · checkout 56,8%
pós-venda: 2 trocas (1 pendentes, R$ 177,30) · taxa de troca 18,2% sobre entregues
⚠ pedido PF-1008 enviado há 10 dias e ainda não entregue
⚠ pedido PF-1012 aguardando pagamento há 6 dias (R$ 184,32)
⚠ troca do pedido PF-1007 (defeito) pendente há 7 dias
✎ abandono no checkout de 56,8%: revise frete/prazo exibidos e formas de pagamento antes de investir em tráfego
✎ abandono de carrinho de 66,7%: teste lembrete de carrinho e frete grátis acima de um valor próximo ao ticket médio (R$ 160,13)
✎ taxa de troca de 18,2% sobre entregues (motivo principal: defeito): revise descrição/medidas e embalagem
```

![print da caixa de encomenda](assets/print.png)

![gráfico do funil gerado pelo próprio código](assets/grafico.svg)

## Como rodar

Requer Rust (cargo). Nenhuma dependência é baixada.

```console
./bin/ara572 demo                                  # demo determinística (JSON)
./bin/ara572 loja exemplo/loja.json --hoje 2026-12-15
./bin/ara572 grafico                               # gera assets/grafico.svg
./bin/ara572 serve                                 # http://127.0.0.1:5720/
./bin/ara572 --version
make check                                         # testes + gráfico byte a byte
```

A interface web é a própria **caixa de papelão de encomenda**: abas
superiores, fita adesiva, etiqueta de envio com código de barras, carimbo
FRÁGIL e setas "este lado para cima". As seções são adesivos colados na
caixa — **Etiqueta** (resumo, alertas e colar o JSON da sua loja),
**Pedidos** (filtro por status, com carimbos), **Funil** (barras em trena,
com números editáveis e recálculo) e **Pós-venda** (trocas e conferência
antes de fechar a caixa).

## Formato do arquivo da loja

Veja `exemplo/loja.json`. Campos: `loja`, `periodo`,
`funil` (`visitas`, `visualizacoes_produto`, `adicoes_carrinho`,
`checkouts_iniciados`, `pedidos` — contagens informadas, não crescentes),
`pedidos[]` (`id`, `data`, `canal`, `status`, `itens`, `valor_produtos`,
`frete`, `desconto`) e `trocas[]` (`pedido_id`, `data_solicitacao`,
`motivo`, `status`, `valor`). Status de pedido válidos:
`aguardando_pagamento`, `pago`, `separando`, `enviado`, `entregue`,
`cancelado`. Status de troca: `solicitada`, `aprovada`,
`aguardando_retorno`, `concluida`, `recusada`. Valores em reais.

## API local

Servidor apenas em `127.0.0.1:5720`:

- `GET /api/health` → `{"ok":true,"agente":"ara572","porta":5720}`
- `GET /api/demo` → análise completa da loja fictícia (JSON)
- `POST /api/loja` → corpo no formato do `exemplo/loja.json` (aceita também
  `"hoje": "AAAA-MM-DD"`); devolve a análise ou `400` com o erro apontado

## Testes

```console
cargo test   # 10 testes de integração
```

Cobrem pedidos/status, ticket/frete/receita conferidos à mão, funil,
pós-venda e alertas, validação (funil incoerente, status desconhecido,
data inválida), loja vazia sem divisão por zero, formato em reais,
determinismo da demo/gráfico e o servidor (health, página, demo e POST).

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1`, sem rede externa, sem
CDN, sem telemetria e sem contas. Os dados da sua loja ficam nos seus
arquivos, nesta máquina.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
