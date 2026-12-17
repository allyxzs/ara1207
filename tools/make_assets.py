#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (deterministic, fictional demo values)."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
BG, PANEL, ACC, ACC2 = hx("#041614"), hx("#0a2622"), hx("#2dd4bf"), hx("#34d399")
TEXT, MUTED, LINE = (244,247,250), (169,184,196), (70,90,105)
def font(sz, bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        try: return ImageFont.truetype(p, sz)
        except OSError: pass
    return ImageFont.load_default()
TITLE = "ARA 1207 - Customer Service Panel"
CARDS = [('Periods', 'Períodos', 'Períodos'), ('Avg CSAT %', 'CSAT médio %', 'CSAT medio %'), ('Avg SLA %', 'SLA médio %', 'SLA medio %'), ('Avg first-contact %', 'Primeiro contato médio %', 'Primer contacto medio %')]
VALS = ["8","3","62%","1"] if 1207==1205 else ["4","94%","2","10%"] if 1207==1206 else ["3","89%","94%","3"] if 1207==1207 else ["6","5","83%","20"]
def frame(progress=1.0):
    img = Image.new("RGB",(1200,750),BG); d = ImageDraw.Draw(img)
    d.ellipse([880,-260,1420,280], fill=tuple(min(255,int(c*.35)) for c in ACC))
    d.text((48,40), TITLE, font=font(40,True), fill=TEXT)
    d.text((48,96), "Your service numbers and goals, ticking on one wall.", font=font(21), fill=MUTED)
    for i,(lab,_) in enumerate([(c[0],c) for c in CARDS]):
        x=48+i*278
        d.rounded_rectangle([x,150,x+258,268],18,fill=PANEL,outline=LINE)
        d.text((x+20,168), VALS[i], font=font(44,True), fill=ACC)
        d.text((x+20,228), lab[:30], font=font(17), fill=MUTED)
    kind="clocks"
    if kind=="kanban":
        for c in range(4):
            x=48+c*278; d.rounded_rectangle([x,300,x+258,690],16,outline=LINE)
            d.text((x+16,316), ["NEW","IN PROGRESS","WAITING","RESOLVED"][c], font=font(16,True), fill=ACC)
            for r in range(2+c%2):
                y=352+r*96; d.rounded_rectangle([x+14,y,x+244,y+80],12,fill=PANEL)
                d.rectangle([x+14,y,x+22,y+80],fill=ACC if r==0 else ACC2)
                d.text((x+34,y+14), f"T-10{c*2+r+1}", font=font(19,True), fill=TEXT)
                d.text((x+34,y+44), "SLA "+str(int((40+18*r)*progress))+"%", font=font(16), fill=MUTED)
    elif kind=="queues":
        rows=[("Billing",105),("Technical",78),("Sales",60),("Retention",120)]
        for i,(name,v) in enumerate(rows):
            y=330+i*92; d.text((48,y),name,font=font(22,True),fill=TEXT)
            d.rounded_rectangle([260,y,1040,y+34],17,fill=PANEL)
            w=int(780*min(v,100)/100*progress); d.rounded_rectangle([260,y,260+max(w,34),y+34],17,fill=ACC if v<90 else (248,113,113))
            d.text((1060,y),str(v)+"%",font=font(22,True),fill=TEXT)
    elif kind=="clocks":
        for i,(lab,v) in enumerate([("CSAT",100),("SLA",100),("1st contact",100),("Response",100),("Resolution",100)]):
            cx=170+i*220; cy=480; r=88
            d.ellipse([cx-r,cy-r,cx+r,cy+r],outline=PANEL,width=20)
            d.arc([cx-r,cy-r,cx+r,cy+r],-90,-90+360*v/100*progress,fill=ACC,width=20)
            d.text((cx-34,cy-22),str(int(v*progress))+"%",font=font(30,True),fill=TEXT)
            d.text((cx-44,cy+112),lab,font=font(18),fill=MUTED)
    else:
        steps=["Message","Classify","Draft reply","Human review","Send"]
        for i,s in enumerate(steps):
            x=48+i*228; d.rounded_rectangle([x,380,x+196,520],18,fill=PANEL,outline=ACC if i<4 else LINE)
            d.text((x+18,428),s,font=font(21,True),fill=TEXT)
            if i<4: d.text((x+198,432),">",font=font(30,True),fill=ACC)
        d.rounded_rectangle([48,570,1152,690],16,fill=PANEL)
        d.text((72,596),"Draft: Thanks for writing - here is how to fix it...",font=font(21),fill=MUTED)
        d.rectangle([72,640,72+int(900*progress),652],fill=ACC)
    return img
if __name__=="__main__":
    ASSETS.mkdir(exist_ok=True)
    frame(1.0).save(ASSETS/"print.png")
    frames=[frame(p/11) for p in range(12)]
    frames[0].save(ASSETS/"demo.gif",save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("print.png demo.gif ok")
