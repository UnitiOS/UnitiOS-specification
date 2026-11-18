from fractions import Fraction as F
from decimal import Decimal as D, getcontext
import math
getcontext().prec=80
def floor_mult(x,to): return (x//to)*to
def dec(x): return D(x.numerator)/D(x.denominator)
def fr(d): return F(d)
# high precision functions via Decimal series
def d_exp(x):
    x=D(x); s=D(1); t=D(1); n=1
    while True:
        t=t*x/n; s+=t; n+=1
        if abs(t)<D(10)**-70: return s
def d_sin(x):
    x=D(x); s=x; t=x; n=1
    while True:
        t=-t*x*x/((2*n)*(2*n+1)); s+=t; n+=1
        if abs(t)<D(10)**-70: return s
def d_cos(x):
    x=D(x); s=D(1); t=D(1); n=1
    while True:
        t=-t*x*x/((2*n-1)*(2*n)); s+=t; n+=1
        if abs(t)<D(10)**-70: return s
def d_atan(x):
    x=D(x)
    # reduce: atan(x)=2 atan(x/(1+sqrt(1+x^2)))
    k=0
    while abs(x)>D('0.1'):
        x=x/(1+(1+x*x).sqrt()); k+=1
    s=x; t=x; n=1
    while True:
        t=-t*x*x; term=t/(2*n+1); s+=term; n+=1
        if abs(term)<D(10)**-70: break
    return s*(2**k)
def d_pi():
    return 4*d_atan(D(1))
def d_ln(x):
    x=D(x); return x.ln()
def ffn(fn,x,to):
    v=fn(dec(x)) if x is not None else fn()
    return floor_mult(F(v),to)
to=F(1,10**10)
PI=floor_mult(F(d_pi()),to)
print('pi',PI, float(PI))
def rad(deg): return deg*PI/180
lat1,lon1=F('-6.2'),F('106.8')
lat2,lon2=F('-7.25'),F('112.75')
s1=ffn(d_sin,(rad(lat2)-rad(lat1))/2,to)
s2=ffn(d_sin,(rad(lon2)-rad(lon1))/2,to)
c1=ffn(d_cos,rad(lat1),to); c2=ffn(d_cos,rad(lat2),to)
h=s1**2+c1*c2*s2**2
print('h',float(h))
def root(x,n,to):
    v=dec(x).sqrt() if n==2 else None
    return floor_mult(F(v),to)
r1=root(h,2,to); r2=root(1-h,2,to)
a=ffn(d_atan,r1/r2,to)
dist=2*6371*a
print('dist km', float(dist), dist)
print('floor .1', floor_mult(dist,F(1,10)))
# float check
import math
R=math.radians
hh=math.sin((R(lat2)-R(lat1))/2)**2+math.cos(R(lat1))*math.cos(R(lat2))*math.sin((R(lon2)-R(lon1))/2)**2
print('float',2*6371*math.atan2(math.sqrt(hh),math.sqrt(1-hh)))
# growth
e=floor_mult(F(d_exp(D('0.5'))),F(1,10**7))
print('exp0.5',e,float(e), floor_mult(10000000*e,1))
# side
print('sqrt2', floor_mult(F(D(2).sqrt()),F(1,100)))
# loan
P=F(10000000);pay=F(900000);m=12
def pv(r): return pay*(1-(1+r)**(-m))/r
low,high=F(0),F(1);steps=0
while not (high-low<F(1,10**6)):
    mid=(low+high)/2
    if pv(mid)>P: low=mid
    else: high=mid
    steps+=1
print('steps',steps,'low',float(low),floor_mult(low,F(1,10**6)))
