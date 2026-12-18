#!/usr/bin/env python3
"""Generate print.png and demo.gif for ARA 1879 (PIL, offline)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ACC=tuple(int("#22d3ee"[i:i+2],16) for i in (1,3,5))
BG=(7,11,22); CARD=(18,24,43); TXT=(238,242,255); MUT=(170,182,211)
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
def font(sz,bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p,sz)
    return ImageFont.load_default()
def motif(d,t):
    m="garage"
    if m=="switchback":
        pts=[(70,470),(330,400),(160,330),(520,265),(330,195),(740,140),(1020,105)]
        d.line(pts,fill=ACC,width=16,joint="curve")
        for x,y in pts[1:-1]: d.ellipse([x-14,y-14,x+14,y+14],fill=(255,255,255))
        x=70+t*950; y=470-t*365; d.ellipse([x-20,y-20,x+20,y+20],outline=(255,255,255),width=5)
    elif m=="cliff":
        pts=[(40+ i*14, 430-180*math.sin(i/9)-i*4) for i in range(76)]
        d.line(pts,fill=ACC,width=16,joint="curve")
        for k in range(6):
            x=60+k*180; d.arc([x,470,x+150,540],180,360,fill=ACC,width=5)
        d.rectangle([1010,60,1046,190],fill=(255,255,255)); d.polygon([(1028,80),(1140,40),(1140,130)],fill=(255,255,255))
        x=40+t*1040; y=430-180*math.sin((x-40)/126)- (x-40)/14*4; d.ellipse([x-20,y-20,x+20,y+20],outline=(255,255,255),width=5)
    elif m=="street":
        bands=[("WALK",90,(148,163,184)),("BIKE",90,ACC),("BUS",150,(56,189,248)),("CAR",430,(248,113,113)),("METRO",190,(167,139,250))]
        x=60
        for name,wd,col in bands:
            wdt=wd*(0.75+0.25*t) if name=="CAR" else wd
            d.rounded_rectangle([x,190,x+wdt,520],radius=22,fill=col)
            d.text((x+wdt/2,345),name,font=font(26,True),fill=(11,16,32),anchor="mm"); x+=wdt+16
    elif m=="signals":
        cols=[(248,113,113),(250,204,21),(74,222,128)]
        for r in range(2):
            for c in range(3):
                col=cols[(c+r+(1 if t>0.5 else 0))%3]; x=150+c*170; y=230+r*170
                d.ellipse([x-58,y-58,x+58,y+58],fill=col)
        d.rounded_rectangle([720,220,1120,262],radius=21,fill=(255,255,255))
        d.rounded_rectangle([720,300,720+400*t,342],radius=21,fill=ACC)
        d.rounded_rectangle([720,380,1040,422],radius=21,fill=(255,255,255))
    elif m=="parking":
        for i in range(12):
            x=70+(i%6)*175; y=190+(i//6)*185; free=(i%3!=0) or (t>0.6 and i==6)
            d.rounded_rectangle([x,y,x+150,y+160],radius=20,fill=ACC if free else CARD,outline=(255,255,255),width=2)
            d.text((x+75,y+80),"P",font=font(64,True),fill=(11,16,32) if free else MUT,anchor="mm")
    else: # garage
        d.rounded_rectangle([60,170,1140,560],radius=28,outline=(255,255,255),width=3)
        d.rounded_rectangle([110,220,300,480],radius=24,outline=ACC,width=7)
        d.ellipse([165,270,245,350],outline=ACC,width=9)
        d.line([(300,420),(520,520),(700,380),(850,430)],fill=ACC,width=12,joint="curve")
        d.rounded_rectangle([800,400,1090,500],radius=40,fill=(60,72,105))
        for cx in (870,1010): d.ellipse([cx-34,466,cx+34,534],fill=BG,outline=(255,255,255),width=5)
        d.rounded_rectangle([110,510,110+560*t,538],radius=14,fill=ACC)
def frame(t):
    img=Image.new("RGB",(1200,675),BG); d=ImageDraw.Draw(img,"RGBA")
    d.ellipse([760,-260,1420,300],fill=ACC+(70,))
    d.text((60,46),"ARA 1879",font=font(30,True),fill=ACC)
    d.text((60,88),"EV Home Charging Planner",font=font(52,True),fill=TXT)
    d.text((60,150),"garage charger wall · 127.0.0.1:18790 · EN/PT/ES",font=font(26),fill=MUT)
    motif(d,t)
    d.text((60,610),"Local only · deterministic demo · zero dependencies",font=font(24),fill=MUT)
    return img
def main():
    out=os.path.join(ROOT,"assets"); os.makedirs(out,exist_ok=True)
    frame(0.55).save(os.path.join(out,"print.png"))
    frames=[frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(out,"demo.gif"),save_all=True,append_images=frames[1:],duration=220,loop=0)
    print("assets ok")
if __name__=="__main__": main()
