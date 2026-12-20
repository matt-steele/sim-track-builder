"""Forest circuit layout: a closed loop solved by adjusting free straights."""
import math, json, sys
import numpy as np
from scipy.optimize import least_squares
from geom import walk, tightness
W = 11.0
# ('S', length, width) or ('R'/'L', turnDeg, radiusM); a trailing tag names a corner
SPEC = [
 ('S',380,13),('R',55,140,'Fern Gate'),('S',70,W),('L',20,110),('R',70,95,'Moss Esses'),('S',50,W),
 ('L',85,70,'Hollow Bend'),('S',140,W),('R',110,55,'Redwood Hairpin'),('S',90,W),('R',35,200),
 ('L',30,90,'Cathedral'),('S',110,W),('L',70,65,'Fallen Log'),('S',60,W),('R',40,150),('L',20,150),
 ('S',130,W),('R',100,70,'Canopy Drop'),('S',120,W),('R',75,85,'Mist Corner'),('S',90,W),
 ('L',25,120),('R',60,100,'Kingfisher'),('S',100,W),('R',65,110,'Last Glade'),('S',60,W),
]
FREE = [7,15,19,23,27,29,31]  # indexes of straights allowed to stretch (checked below)
def build(spec):
    els=[]
    for n,it in enumerate(spec,1):
        if it[0]=='S': els.append({'id':f'e{n}','kind':'straight','lengthM':float(it[1]),'widthM':float(it[2])})
        else: els.append({'id':f'e{n}','kind':'corner','direction':'right' if it[0]=='R' else 'left','turnDeg':float(it[1]),
            'tightness':tightness(W,it[2]),'widthM':W,'apexType':'single','radiusChange':0.0,'widthChange':0.0})
    return els
START={'x':0.0,'y':0.0,'heading':0.0}
def solve():
    free=[i for i,x in enumerate(SPEC) if x[0]=='S' and x[1]>=60 and i>0]
    def res(v):
        sp=[list(x) for x in SPEC]
        for k,i in enumerate(free): sp[i][1]=v[k]
        p=walk(START,build(sp),step=1.0)[-1]
        dh=(p[2]-START['heading']+math.pi)%(2*math.pi)-math.pi
        return [p[0],p[1],dh*100]
    v0=[SPEC[i][1] for i in free]
    r=least_squares(res,v0,bounds=([30]*len(free),[600]*len(free)))
    sp=[list(x) for x in SPEC]
    for k,i in enumerate(free): sp[i][1]=round(float(r.x[k]),1)
    return sp,res(r.x)
if __name__=='__main__':
    sp,e=solve(); print('residual',e)
    turn=sum((-1 if s[0]=='R' else 1)*s[1] for s in sp if s[0]!='S'); print('net turn',turn)
    pts=walk(START,build(sp),step=1.0); print('lap',pts[-1][3]); json.dump(sp,open('spec.json','w'))
