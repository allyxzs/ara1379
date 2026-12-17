#!/usr/bin/env python3
"""Generate print.png and demo.gif with PIL (offline, deterministic)."""
from PIL import Image, ImageDraw
import os
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","assets")
ACCENT="#ff7a59"; BG="#1a0f0d"
def frame(step):
    im=Image.new("RGB",(1200,750),BG); d=ImageDraw.Draw(im,"RGBA")
    d.rounded_rectangle([50,50,1150,700],36,fill=(255,255,255,18),outline=(255,255,255,70),width=2)
    d.ellipse([90,90,210+step*8,210+step*8],outline=ACCENT,width=10)
    d.text((250,110),"ARA 1379",fill=ACCENT); d.text((250,150),"Folklore Atelier",fill="white")
    d.text((250,185),"Around the bonfire, every tale becomes a project.",fill=(255,255,255,200))
    for i,(label,score) in enumerate([('Festa do Boi de Papel', 100), ('Saci de Barro', 73), ('Curupira Sonoro', 44)]):
        y=300+i*110; d.rounded_rectangle([90,y,1110,y+82],22,fill=(255,255,255,14))
        d.text((120,y+14),label,fill="white"); d.rounded_rectangle([120,y+44,120+int(score*7*(0.4+0.15*step)),y+64],10,fill=ACCENT)
        d.text((1020,y+18),str(score),fill=ACCENT)
    d.rounded_rectangle([90,640,330,685],22,fill=ACCENT); d.text((125,652),"EN / PT / ES",fill="black")
    return im
os.makedirs(ROOT,exist_ok=True)
frame(4).save(os.path.join(ROOT,"print.png"))
frames=[frame(i) for i in range(5)]
frames[0].save(os.path.join(ROOT,"demo.gif"),save_all=True,append_images=frames[1:],duration=350,loop=0)
print("assets ok")
