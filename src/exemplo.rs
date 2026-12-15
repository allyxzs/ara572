//! Dados da demo = `exemplo/loja.json` (embutido na compilação): loja
//! fictícia com funil informado, 20 pedidos e 2 trocas, data de
//! referência fixa — demonstração determinística e 100% offline.

use crate::json;
use crate::nucleo::{analisar, loja_do_json, Loja, HOJE_DEMO};

pub const LOJA_JSON: &str = include_str!("../exemplo/loja.json");

pub fn loja_demo() -> Loja {
    loja_do_json(&json::analisar(LOJA_JSON).expect("exemplo/loja.json válido"))
        .expect("loja da demo")
}

/// JSON completo da demo: análise da loja fictícia em HOJE_DEMO.
pub fn demo_json() -> String {
    let loja = loja_demo();
    analisar(&loja, HOJE_DEMO).expect("análise da demo").json(&loja)
}
