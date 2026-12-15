import random, math
from pathlib import Path
r=random.Random(73)
w,h=1920,720
s=['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1920 720"><defs><linearGradient id="sky" x2="0" y2="1"><stop stop-color="#050919"/><stop offset=".62" stop-color="#211942"/><stop offset="1" stop-color="#79446d"/></linearGradient><radialGradient id="planet" cx=".68" cy=".33" r=".69"><stop offset=".0" stop-color="#453067"/><stop offset=".55" stop-color="#17203d"/><stop offset=".84" stop-color="#0a1028"/><stop offset=".97" stop-color="#6c51a7"/><stop offset="1" stop-color="#c6a9ff"/></radialGradient><radialGradient id="glow"><stop stop-color="#9c5cd4" stop-opacity=".34"/><stop offset="1" stop-color="#9c5cd4" stop-opacity="0"/></radialGradient><filter id="soft"><feGaussianBlur stdDeviation="17"/></filter><clipPath id="pc"><circle cx="1450" cy="95" r="355"/></clipPath></defs><rect width="1920" height="720" fill="url(#sky)"/><ellipse cx="1470" cy="275" rx="560" ry="290" fill="url(#glow)"/>']
for i in range(330):
 x,y=r.uniform(0,w),r.uniform(0,480); rr=r.choices([.65,1,1.5,2.1],[50,35,12,3])[0];s.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{rr}" fill="#ded8ff" opacity="{r.uniform(.12,.65):.2f}"/>')
s.append('<circle cx="1450" cy="95" r="360" fill="none" stroke="#ad7afa" stroke-width="18" opacity=".3" filter="url(#soft)"/><circle cx="1450" cy="95" r="355" fill="url(#planet)"/>')
for i in range(75):
 y=r.uniform(-230,430);x=r.uniform(1080,1800);s.append(f'<path d="M{x-150:.0f} {y:.0f} Q{x:.0f} {y-55:.0f} {x+180:.0f} {y+10:.0f}" stroke="#9279c0" stroke-opacity="{r.uniform(.015,.07):.3f}" stroke-width="{r.uniform(2,12):.1f}" fill="none" clip-path="url(#pc)"/>')
s.append('<path d="M1179 -135 A355 355 0 0 1 1739 300" fill="none" stroke="#c5a5ff" stroke-opacity=".65" stroke-width="3"/><ellipse cx="1020" cy="410" rx="720" ry="65" fill="#db8dd6" opacity=".17" filter="url(#soft)"/>')
for layer,(base,amp,color,highlight) in enumerate([(480,180,'#25233d','#665378'),(550,210,'#171c32','#4b4265'),(625,170,'#101728','#302f49'),(710,180,'#090f1c','#22293f')]):
 xs=list(range(-30,1980,22)); points=[]
 for x in xs:
  wave=(.40*abs(math.sin(x/192+layer*2.5))+.35*abs(math.sin(x/79+layer*1.1))+.15*abs(math.sin(x/34+1.9)))
  y=base-amp*wave+r.uniform(-17,17);points.append((x,y))
 p=' '.join(f'{x},{y:.1f}' for x,y in points);s.append(f'<polygon points="{p} 1980,720 -30,720" fill="{color}"/>')
 for j,(x,y) in enumerate(points[1:-1],1):
  if y<points[j-1][1] and y<points[j+1][1]:
   destx=x+r.uniform(-75,95);desty=base+r.uniform(12,65)
   s.append(f'<path d="M{x} {y:.1f} L{destx:.1f} {desty:.1f} L{x+r.uniform(-25,40):.1f} {y+r.uniform(22,50):.1f} Z" fill="{highlight}" opacity=".45"/>')
s.append('</svg>');Path('public/assets/landscape.svg').write_text(''.join(s))
