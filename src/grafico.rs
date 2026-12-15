//! Gráfico SVG do funil de conversão da demo (etiqueta de envio sobre
//! papelão), gerado pelo próprio código — determinístico byte a byte.

use crate::exemplo::loja_demo;
use crate::nucleo::{analisar, fmt1, HOJE_DEMO};

const ROTULOS: [&str; 5] = ["visitas", "produto", "carrinho", "checkout", "pedidos"];

pub fn grafico_svg() -> String {
    let loja = loja_demo();
    let a = analisar(&loja, HOJE_DEMO).expect("análise da demo");
    let maior = a.funil.iter().map(|(_, q, _)| *q).max().unwrap_or(1).max(1);
    let cores = ["#b98a52", "#a87a44", "#96683a", "#7d5530", "#2e6f5e"];
    let mut svg = String::new();
    svg.push_str(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"380\" \
         viewBox=\"0 0 820 380\">\n",
    );
    // papelão + fita adesiva + etiqueta
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#c9a06b\"/>\n");
    svg.push_str("<rect x=\"382\" y=\"0\" width=\"56\" height=\"380\" fill=\"#e8dcc0\" opacity=\"0.55\"/>\n");
    svg.push_str("<rect x=\"70\" y=\"36\" width=\"680\" height=\"308\" fill=\"#fffdf4\" stroke=\"#7d5530\" stroke-width=\"2\"/>\n");
    svg.push_str(
        "<text x=\"410\" y=\"72\" text-anchor=\"middle\" font-family=\"Courier New,monospace\" \
         font-size=\"21\" font-weight=\"bold\" fill=\"#3d2c18\">ARA 572 E-commerce — funil de conversão</text>\n",
    );
    svg.push_str(&format!(
        "<text x=\"410\" y=\"94\" text-anchor=\"middle\" font-family=\"Courier New,monospace\" \
         font-size=\"13\" fill=\"#7d5530\">{} · conversão geral {}% · ticket médio R$ {} · \
         gerado pelo próprio código</text>\n",
        loja.nome,
        fmt1(a.conversao_geral_pct),
        fmt1(a.ticket_medio),
    ));
    for (i, ((_, qtd, conversao), cor)) in a.funil.iter().zip(cores).enumerate() {
        let y = 116 + i * 42;
        // escala log-ish suave: raiz quadrada para as etapas finais aparecerem
        let largura = 470.0 * (*qtd as f64 / maior as f64).sqrt();
        svg.push_str(&format!(
            "<text x=\"196\" y=\"{}\" text-anchor=\"end\" font-family=\"Courier New,monospace\" \
             font-size=\"15\" fill=\"#3d2c18\">{}</text>\n",
            y + 19,
            ROTULOS[i]
        ));
        svg.push_str(&format!(
            "<rect x=\"206\" y=\"{y}\" width=\"{largura:.1}\" height=\"26\" fill=\"{cor}\"/>\n"
        ));
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"Courier New,monospace\" font-size=\"15\" \
             font-weight=\"bold\" fill=\"#3d2c18\">{qtd}{}</text>\n",
            214.0 + largura,
            y + 19,
            if i == 0 { String::new() } else { format!(" ({}%)", fmt1(*conversao)) }
        ));
    }
    // código de barras decorativo da etiqueta (determinístico)
    let mut x = 92;
    for i in 0..30 {
        let w = [2, 4, 1, 3][i % 4];
        svg.push_str(&format!(
            "<rect x=\"{x}\" y=\"314\" width=\"{w}\" height=\"20\" fill=\"#3d2c18\"/>\n"
        ));
        x += w + 3;
    }
    svg.push_str(
        "<text x=\"480\" y=\"328\" text-anchor=\"middle\" font-family=\"Courier New,monospace\" \
         font-size=\"12\" fill=\"#7d5530\">largura em raiz quadrada da contagem · % = conversão da etapa anterior</text>\n",
    );
    svg.push_str("</svg>\n");
    svg
}
