#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): a caixa de papelão
com etiqueta de envio, desenhada com os números reais da demo."""
import json
import os
import subprocess

from PIL import Image, ImageDraw, ImageFont

W, H = 820, 460
PAREDE, PAPELAO, PAPELAO_ESC, FITA, ETIQUETA, TINTA, VERMELHO, VERDE = (
    (74, 58, 40), (201, 160, 107), (150, 104, 58), (240, 230, 205),
    (255, 253, 244), (61, 44, 24), (179, 64, 46), (46, 111, 94))
ROTULOS = {"visitas": "visitas", "visualizacoes_produto": "viu o produto",
           "adicoes_carrinho": "pôs no carrinho",
           "checkouts_iniciados": "iniciou checkout", "pedidos": "pediu"}


def fonte(tamanho, negrito=False):
    for caminho in ("/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"
                    if negrito else
                    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena(demo, progresso=1.0, carimbo=False):
    """progresso anima as barras do funil; carimbo = selo ENTREGUE."""
    im = Image.new("RGB", (W, H), PAREDE)
    d = ImageDraw.Draw(im, "RGBA")
    for y in range(0, H, 46):  # ripas da parede do depósito
        d.line([0, y, W, y], fill=(67, 51, 31), width=2)
    d.text((W // 2, 30), "ARA 572 — E-COMMERCE", font=fonte(29, True),
           fill=(243, 229, 200), anchor="mm")
    d.text((W // 2, 57), "loja virtual, checkout, frete e pós-venda",
           font=fonte(15), fill=(216, 198, 156), anchor="mm")
    # caixa: abas superiores + corpo
    d.polygon([(90, 78), (410, 78), (410, 112), (90, 112)], fill=(220, 184, 126),
              outline=(125, 85, 48), width=3)
    d.polygon([(410, 78), (730, 78), (730, 112), (410, 112)], fill=(211, 172, 114),
              outline=(125, 85, 48), width=3)
    d.rectangle([90, 112, 730, 408], fill=PAPELAO, outline=(125, 85, 48), width=3)
    d.rectangle([378, 112, 442, 408], fill=FITA + (110,))  # fita adesiva
    d.line([378, 112, 378, 408], fill=(125, 85, 48), width=2)
    d.line([442, 112, 442, 408], fill=(125, 85, 48), width=2)
    # setas + frágil (lado direito da caixa)
    d.text((688, 140), "↑↑", font=fonte(30, True), fill=(109, 74, 38), anchor="mm")
    d.text((688, 170), "ESTE LADO", font=fonte(12, True), fill=(109, 74, 38), anchor="mm")
    d.text((688, 186), "PARA CIMA", font=fonte(12, True), fill=(109, 74, 38), anchor="mm")
    selo = Image.new("RGBA", (150, 44), (0, 0, 0, 0))
    sd = ImageDraw.Draw(selo)
    sd.rectangle([3, 3, 147, 41], outline=VERMELHO + (230,), width=4)
    sd.text((75, 22), "FRÁGIL", font=fonte(24, True), fill=VERMELHO + (230,), anchor="mm")
    im.paste(selo.rotate(-7, expand=True, resample=Image.BICUBIC), (592, 216),
             selo.rotate(-7, expand=True, resample=Image.BICUBIC))
    d = ImageDraw.Draw(im, "RGBA")
    # etiqueta de envio (levemente torta, como colada à mão)
    etiqueta = Image.new("RGBA", (470, 262), (0, 0, 0, 0))
    e = ImageDraw.Draw(etiqueta)
    e.rectangle([2, 2, 468, 260], fill=ETIQUETA, outline=(138, 106, 61), width=3)
    e.text((18, 16), "REMETENTE · LOJA VIRTUAL", font=fonte(12, True), fill=(125, 85, 48))
    e.text((18, 36), demo["loja"], font=fonte(19, True), fill=TINTA)
    e.text((18, 62), f"ticket R$ {demo['ticket_medio']:.2f}".replace(".", ",")
           + f" · frete R$ {demo['frete_medio']:.2f}".replace(".", ",")
           + f" · conv. {str(demo['conversao_geral_pct']).replace('.', ',')}%",
           font=fonte(14), fill=TINTA)
    maior = demo["funil"][0]["quantidade"] or 1
    y = 92
    for i, etapa in enumerate(demo["funil"]):
        e.text((18, y + 8), ROTULOS[etapa["etapa"]], font=fonte(13), fill=TINTA, anchor="lm")
        largura = 190 * (etapa["quantidade"] / maior) ** 0.5 * progresso
        e.rectangle([176, y, 366, y + 16], fill=(248, 239, 219), outline=(201, 181, 134))
        if largura > 3:
            e.rectangle([176, y, 176 + largura, y + 16],
                        fill=VERDE if i == 4 else PAPELAO_ESC)
        e.text((374, y + 8), str(etapa["quantidade"]), font=fonte(14, True),
               fill=TINTA, anchor="lm")
        y += 26
    x = 18  # código de barras da etiqueta
    for i in range(38):
        largura = (2, 5, 1, 3)[i % 4]
        e.rectangle([x, 228, x + largura, 252], fill=(34, 34, 34))
        x += largura + 3
    e.text((330, 240), "5720 5720", font=fonte(14), fill=TINTA, anchor="mm")
    girada = etiqueta.rotate(0.8, expand=True, resample=Image.BICUBIC)
    im.paste(girada, (104, 124), girada)
    d = ImageDraw.Draw(im, "RGBA")
    if carimbo:
        selo2 = Image.new("RGBA", (190, 50), (0, 0, 0, 0))
        sd2 = ImageDraw.Draw(selo2)
        sd2.rectangle([3, 3, 187, 47], outline=VERDE + (235,), width=5)
        sd2.text((95, 25), "ENTREGUE", font=fonte(27, True), fill=VERDE + (235,), anchor="mm")
        girado = selo2.rotate(6, expand=True, resample=Image.BICUBIC)
        im.paste(girado, (500, 330), girado)
        d = ImageDraw.Draw(im, "RGBA")
    d.text((W // 2, 430),
           f"{demo['total_pedidos']} pedidos · {demo['trocas_total']} trocas "
           f"({str(demo['taxa_troca_pct']).replace('.', ',')}%) · "
           f"{len(demo['alertas'])} alertas na caixa",
           font=fonte(16, True), fill=(243, 229, 200), anchor="mm")
    d.text((W // 2, 450), "números informados por você · sem rede · 100% local",
           font=fonte(12), fill=(216, 198, 156), anchor="mm")
    return im


def main():
    raiz = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    saida = subprocess.run([os.path.join(raiz, "bin/ara572"), "demo"],
                           capture_output=True, text=True, check=True)
    demo = json.loads(saida.stdout)
    cena(demo, 1.0, carimbo=True).save(os.path.join(raiz, "assets/print.png"))
    quadros = ([cena(demo, p / 6) for p in range(0, 7)]
               + [cena(demo, 1.0)] * 2
               + [cena(demo, 1.0, carimbo=True)] * 3)
    quadros[0].save(os.path.join(raiz, "assets/demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=420, loop=0)
    print(f"print.png e demo.gif gerados ({len(quadros)} quadros)")


if __name__ == "__main__":
    main()
