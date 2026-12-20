import math, json
def radius(w,t):
    A=[(5.0,10.0),(2.5,5.0),(0.5,1.0)]
    if t<0:
        f=A[0][0]*w+A[0][1]; m=A[1][0]*w+A[1][1]
        return min(f+(m-f)*t/0.5,2000)
    if t<=0.5: a,b,k=A[0],A[1],t/0.5
    else: a,b,k=A[1],A[2],(t-0.5)/0.5
    return (a[0]+(b[0]-a[0])*k)*w+a[1]+(b[1]-a[1])*k
def tightness(w,r):
    f=5*w+10; m=2.5*w+5; h=0.5*w+1
    if r>=m: return 0.5*(f-r)/(f-m)
    return min(1.0,0.5+0.5*(m-r)/(m-h))
def walk(start,els,step=1.0,sign=+1):
    """sign: +1 means 'right' decreases heading (math convention)."""
    x,y,h=start['x'],start['y'],start['heading']
    pts=[(x,y,h,0.0,None)]; s=0
    for e in els:
        if e['kind']=='straight':
            L=e['lengthM']; n=max(1,int(L/step))
            for i in range(n):
                x+=math.cos(h)*L/n; y+=math.sin(h)*L/n; s+=L/n
                pts.append((x,y,h,s,e['id']))
        else:
            R=radius(e['widthM'],e['tightness']); th=math.radians(e['turnDeg'])
            d=(-1 if e['direction']=='right' else 1)*sign
            n=max(2,int(R*th/step))
            for i in range(n):
                dh=d*th/n; hm=h+dh/2
                x+=math.cos(hm)*R*th/n; y+=math.sin(hm)*R*th/n; h+=dh; s+=R*th/n
                pts.append((x,y,h,s,e['id']))
    return pts
if __name__=='__main__':
    d=json.load(open('/mnt/project-files/blender-polish/fixtures/stbtrack/aurelia_cape.stbtrack'))['scenario']['track']
    for sg in (1,-1):
        p=walk(d['start'],d['elements'],sign=sg); print(sg,p[-1][:4],d['start'])
