#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 131 (PIL, determinístico).

Print: dashboard azul profundo, vidro, neon azul, radar de
estratégias como herói e questionário/plano ao lado, com os números
reais da demo. GIF: o radar crescendo do centro até os valores.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")
SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SANS_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"

FUNDO = (3, 11, 36)
AZUL = (59, 130, 246)
AZUL_CLARO = (96, 165, 250)
TEXTO = (232, 240, 255)
SUAVE = (147, 168, 216)
VIDRO = (10, 22, 52)
GRADE = (29, 47, 94)

PERCENTUAIS = [56, 78, 22, 56]
NOMES = ["Planejamento", "Elaboração", "Recuperação ativa", "Monitoramento"]


def fonte(tamanho, negrito=False):
    return ImageFont.truetype(SANS_B if negrito else SANS, tamanho)


def cartao(d, caixa):
    d.rounded_rectangle(caixa, radius=26, fill=VIDRO, outline=(34, 58, 110), width=2)


def pilula(d, x, y, texto, ativa=False):
    f = fonte(16, ativa)
    largura = int(d.textlength(texto, font=f)) + 36
    d.rounded_rectangle([x, y, x + largura, y + 40], radius=20,
                        fill=AZUL if ativa else VIDRO,
                        outline=None if ativa else (44, 72, 132), width=2)
    d.text((x + 18, y + 9), texto, font=f, fill=(255, 255, 255) if ativa else TEXTO)
    return x + largura + 12


def ponto(cx, cy, r, eixo):
    ang = -math.pi / 2 + eixo * math.pi / 2
    return (cx + r * math.cos(ang), cy + r * math.sin(ang))


def cena(fracao=1.0):
    img = Image.new("RGB", (1280, 800), FUNDO)
    d = ImageDraw.Draw(img, "RGBA")
    d.ellipse([-240, -320, 580, 250], fill=(10, 28, 74, 255))
    d.text((48, 40), "ARA 131 · ", font=fonte(34, True), fill=TEXTO)
    d.text((48 + d.textlength("ARA 131 · ", font=fonte(34, True)), 40),
           "Aprender a Aprender", font=fonte(34, True), fill=AZUL_CLARO)
    d.text((48, 88), "Metacognição e estratégias para qualquer assunto.",
           font=fonte(18), fill=SUAVE)
    x = 920
    for texto, ativa in [("radar", True), ("questionário", False), ("plano", False)]:
        x = pilula(d, x, 42, texto, ativa)
    cartao(d, [48, 150, 620, 700])
    d.text((84, 182), "Radar de estratégias", font=fonte(20, True), fill=TEXTO)
    cx, cy, r = 334, 420, 168
    for f in (0.25, 0.5, 0.75, 1.0):
        pts = [ponto(cx, cy, r * f, e) for e in range(4)]
        d.polygon(pts, outline=GRADE, width=2)
    for e in range(4):
        d.line([cx, cy, *ponto(cx, cy, r, e)], fill=GRADE, width=2)
        lx, ly = ponto(cx, cy, r + 34, e)
        ancora = "lm" if e == 1 else ("rm" if e == 3 else "mm")
        d.text((lx, ly), f"{NOMES[e]} · {PERCENTUAIS[e]}%",
               font=fonte(15), fill=(199, 214, 255), anchor=ancora)
    poli = [ponto(cx, cy, r * p / 100 * fracao, e) for e, p in enumerate(PERCENTUAIS)]
    d.polygon(poli, fill=(59, 130, 246, 90), outline=AZUL, width=4)
    for px, py in poli:
        d.ellipse([px - 8, py - 8, px + 8, py + 8], fill=AZUL_CLARO)
    d.text((334, 640), "53%", font=fonte(52, True), fill=AZUL_CLARO, anchor="mm")
    cartao(d, [652, 150, 1232, 470])
    d.text((688, 182), "Com que frequência você faz isso?", font=fonte(19, True), fill=TEXTO)
    perguntas = [
        ("PLANEJAMENTO", "Defino o objetivo antes de estudar", 2),
        ("ELABORAÇÃO", "Explico com minhas palavras", 3),
        ("RECUPERAÇÃO ATIVA", "Fecho o material e lembro de cabeça", 1),
        ("MONITORAMENTO", "Percebo quando não entendi e volto", 2),
    ]
    for i, (dim, texto, sel) in enumerate(perguntas):
        y = 226 + i * 60
        d.text((688, y), dim, font=fonte(12, True), fill=AZUL_CLARO)
        d.text((688, y + 18), texto, font=fonte(16), fill=TEXTO)
        for v in range(4):
            bx = 1000 + v * 52
            ativa = v == sel
            d.rounded_rectangle([bx, y + 6, bx + 42, y + 40], radius=17,
                                fill=AZUL if ativa else VIDRO,
                                outline=None if ativa else (44, 72, 132), width=2)
            d.text((bx + 21, y + 23), str(v), font=fonte(15, ativa),
                   fill=(255, 255, 255) if ativa else TEXTO, anchor="mm")
    cartao(d, [652, 496, 1232, 700])
    d.text((688, 526), "Plano para fortalecer", font=fonte(19, True), fill=TEXTO)
    plano = [
        "Recuperação ativa — feche tudo e escreva o que lembra",
        "Recuperação ativa — revisões em +1, +3, +7 e +14 dias",
        "Planejamento — objetivo da sessão numa frase",
        "Planejamento — blocos de 25 min com meta por bloco",
    ]
    for i, texto in enumerate(plano):
        y = 566 + i * 34
        d.rounded_rectangle([688, y, 1196, y + 28], radius=10, fill=(8, 20, 48))
        d.text((702, y + 6), texto, font=fonte(14), fill=TEXTO)
    return img.convert("RGB")


def main():
    os.makedirs(ASSETS, exist_ok=True)
    cena().save(os.path.join(ASSETS, "print.png"))
    quadros = [cena((i + 1) / 20).resize((640, 400)) for i in range(20)]
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=120, loop=0)
    print("assets gerados: print.png, demo.gif")


if __name__ == "__main__":
    main()
