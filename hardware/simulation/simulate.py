"""Simulates the output stage and the protection straight from the KiCad netlist,
so what is tested is the circuit as drawn, not a hand-made copy of it.

    kicad-cli sch export netlist -o board.net ../kicad/bioresonator.kicad_sch
    python3 simulate.py board.net

Needs ngspice. Transistor, op-amp, comparator and logic models are simplified
and the 70 V converter is replaced by a source that can give about 0.8 W. The load
on the electrode jack is skin-like (100 ohm in series with R parallel to 100 nF).
Faults start at t = 30 ms. In the "check" runs relay K1 is at rest, so the stage
works into R50 and the jack must stay dead. A simulation does not replace
measurements on resistors.
"""
import os,re,subprocess,sys,tempfile
def sx(s):
    st=[[]]
    for m in re.finditer(r'"(?:[^"\\]|\\.)*"|[()]|[^\s()]+',s):
        t=m.group()
        if t=='(':st.append([])
        elif t==')': a=st.pop();st[-1].append(a)
        else: st[-1].append(t.strip('"'))
    return st[0][0]
g=lambda x,k:[q for q in x if isinstance(q,list) and q[0]==k]
N=sx(open(sys.argv[1]).read()); val={g(c,'ref')[0][1]:g(c,'value')[0][1] for c in g(g(N,'components')[0],'comp')}
pin={}
for n in g(g(N,'nets')[0],'net'):
    nm=re.sub(r'\W','_',g(n,'name')[0][1]); nm={'GND':'0'}.get(nm,nm)
    for d in g(n,'node'): pin[g(d,'ref')[0][1],g(d,'pin')[0][1]]=nm
def num(v):
    m=re.match(r'([\d,]+)\s*(МОм|М|к|мкФ|нФ|пФ|Ом)?',v); return float(m[1].replace(',','.'))*{'М':1e6,'к':1e3,'мкФ':1e-6,'нФ':1e-9,'пФ':1e-12,'Ом':1,None:1}[m[2]]
P=lambda r,*a:' '.join(pin[r,str(i)] for i in a)
# parts that are not in the pulse path: supplies, converter, EMG input
SKIP=set('C1 C2 C3 C4 C5 C6 C7 C8 C9 C23 C27 C28 C30 C31 C32 C33 C34 C36 C37 C38 R1 R2 R3 R4 R5 R6 R7 R54 R55 R57 R58 R68 R70 R71 R72 R73 R74 R75 R76 R77 R78 R79 R80 R81 D11 D15 D16 Q13 Q16'.split())
KW=dict(RL=500,w=300,ma=100,fault=None,hz=50,high=True,run=True,pulses=True,tend=75e-3,tf=30e-3)
def deck(name,**kw):
    k=KW|kw; RL,w,ma,fault,hz,high,run,pulses,tend=[k[x] for x in('RL','w','ma','fault','hz','high','run','pulses','tend')]; TF=k['tf']
    T=1/hz; wu=w*1e-6; o=['* '+name]; sense=num(val['R25'])+(0 if high else num(val['R63']))
    for r,v in val.items():
        t=re.match('[A-Z]+',r)[0]
        if r in SKIP or (r,'1') not in pin: continue
        if t=='R': o.append(f'{r} {P(r,1,2)} {num(v)}')
        if t=='C': o.append(f'{r} {P(r,1,2)} {num(v)}')
        if t=='Q': o.append(f"{r} {P(r,3,2,1)} QN" if v=='2N5551' else f"{r.replace('Q','MQ')} {P(r,2,1,3,3)} {'MN' if v=='IRL520N' else 'MP'}\nCgs{r} {P(r,1,3)} {300 if v=='IRL520N' else 250}p\nCgd{r} {P(r,2,1)} 70p\nDb{r} {P(r,3,2) if v=='IRL520N' else P(r,2,3)} db")
        if v in('BAT54S','BAV99'): o+=[f'{r}a {P(r,1,3)} ds',f'{r}b {P(r,3,2)} ds']
        elif t=='D': o.append(f"{r} {P(r,2,1)} {'dj' if v[:3]=='1N4' else 'dz' if v[:3]=='BZT' else 'ds'}")
    for i,(p,n,q) in enumerate((('3','2','1'),('5','6','7'))):
        a,b,out=[pin['U1',x] for x in(p,n,q)]
        o.append(f'Bop{i} oi{i} 0 I=-1e-3*tanh((v({a})-v({b}))*10)\nRo{i} oi{i} 0 1meg\nCo{i} oi{i} 0 159p\nDc1{i} oi{i} c5{i} dx\nVc5{i} c5{i} 0 4.5\nDc2{i} 0 oi{i} dx\nBout{i} {out} 0 V=min(max(v(oi{i}),0),4.9)')
    for i,(p,n,q) in enumerate((('5','4','2'),('7','6','1'),('11','10','13'),('9','8','14'))):
        o.append(f"Bcmp{i} {pin['U4',q]} 0 I=0.5*(1+tanh((v({pin['U4',n]})-v({pin['U4',p]}))*2000))*6m*tanh(v({pin['U4',q]})*10)")
    pre,clr,q,qn=[pin['U5',x] for x in('4','1','5','6')]
    o.append(f"Blat 0 lq I=v({clr})<1.6 ? -10m : (v({pre})<1.6 ? 10m : (v(lq)>0.3 ? 1m : -1m))\nClat lq 0 1n\nCpre {pre} 0 20p\nDq1 lq q1 dx\nVq1 q1 0 0.6\nDq2 0 lq dx\nBq {q} 0 V=v(lq)>0.5?v(_3V3):0\nBqn {qn} 0 V=v(lq)>0.5?0:v(_3V3)")
    for i,(a,b,y) in enumerate((('1','2','3'),('4','5','6'))):
        f='v(tf)>0.5 ? 5 : ' if fault=='gate' and i==0 else ''
        o.append(f"Bg{i} g{i} 0 V={f}(v({pin['U7',a]})>1.5 && v({pin['U7',b]})>1.5 ? 5 : 0)\nRg{i} g{i} {pin['U7',y]} 30\nCg{i} {pin['U7',y]} 0 20p")
    dv=ma*1e-3*sense*5.02; p0=12e-3
    hv=pin['Q8','3']; out=pin['Q8','2']
    o.append(f"""V5 _5V 0 5
V3 _3V3 0 PWL(0 0 1m 3.3)
Bhv 0 {hv} I={'(v(tf)>0.5 && v(lq)<0.5 ? 1/max(v('+hv+'),10) : 0)' if fault=='fb' else f'min(0.8/max(v({hv}),10),max(0,(71.2-v({hv}))*0.1))'}
.ic v({hv})=71
VRLY RELAY 0 {3.3 if run else 0}
Rcoil {P('K1',1,16)} 125
Rka {P('K1',4)} {P('K1',8 if run else 6)} 0.1
Rkb {P('K1',13)} {P('K1',9 if run else 11)} 0.1
Cka {P('K1',4)} {P('K1',6 if run else 8)} 2p
Ckb {P('K1',13)} {P('K1',11 if run else 9)} 2p
{'Srange '+pin['SW4','2']+' 0 tf 0 swr' if fault=='sw4' else f'''Rrange {pin['SW4','2']} 0 {0.05 if high else 1e9}'''}
Bab vab 0 V=v(ELEC_A)-v(ELEC_B)
Rja JACK_A 0 100meg
Rjc {P('R50',1)} 0 100meg
Rjb JACK_B 0 100meg
VTF tf 0 PWL(0 0 {TF} 0 {TF+1e-7} 1)
VP PH_PLUS0 0 PULSE(0 {3.3 if pulses else 0} {p0} 50n 50n {wu} {T})
VN PH_MINUS 0 PULSE(0 {3.3 if pulses else 0} {p0+wu+2e-5} 50n 50n {wu} {T})
BPP PH_PLUS 0 V={'v(tf)>0.5?3.3:v(PH_PLUS0)' if fault=='stuck' else 'v(PH_PLUS0)'}
BSS I_SET 0 V={'v(tf)>0.5?3.3:v(set0)' if fault=='dac' else f'v(tf)>0.5?{dv}:v(set0)' if fault in('stuck','gate') else 'v(set0)'}
VS set0 0 PULSE(0 {dv} {p0-5e-5} 1u 1u {2*wu+1.2e-4} {T})
VA al 0 PULSE(0 3.3 5m 50n 50n 1m 2m)
BA ALIVE 0 V=v(tf)>0.5?{ {'hb0':'0','hb1':'3.3'}.get(fault,'v(al)')}:v(al)
VI JACK_A sk 0
Rk1 sk sk2 {min(100,max(RL,1))}
Rk2 sk2 JACK_B {max(RL-100,1)}
Ck sk2 JACK_B 100n
.model QN NPN(IS=2.5e-15 BF=120 VAF=100 CJE=20p CJC=6p TF=0.6n TR=200n)
.model MN NMOS(LEVEL=1 VTO=1.6 KP=8 RD=0.1 RS=0.05 LAMBDA=0.005 IS=1e-30)
.model MP PMOS(LEVEL=1 VTO=-3.2 KP=2 RD=0.3 RS=0.1 LAMBDA=0.005 IS=1e-30)
.model db D(IS=1e-12 CJO=250p BV=110)
.model dx D
.model dj D(IS=4e-9 N=1.9 RS=0.5)
.model ds D(IS=1e-7 N=1.05 RS=2)
.model dz D(IS=1e-12 BV=15 IBV=1m RS=5)
.model swr SW(VT=0.5 VH=0.01 RON=0.05 ROFF=1e9)
.model sw SW(VT=0.5 VH=0.01 RON=0.5 ROFF=100meg)""")
    short={'tail':['Q5'],'tail82':['Q5','R20']}.get(fault,[fault] if fault in('Q1','Q2','Q3','Q4','Q8','Q11','R20') else [])
    for i,x in enumerate(short): o.append(f"Sf{i} {P(x,1,2) if x[0]=='R' else P(x,2,3)} tf 0 sw")
    n=int((TF-p0)//T)+1; t1=p0+n*T; before=p0+(n-1)*T
    if t1<TF: t1+=T
    o.append(f""".options reltol=2e-3 abstol=1e-9 vntol=1e-5 itl4=300 gmin=1e-11 method=gear
.tran 2u {tend} 0 2u
.control
run
meas tran hold find i(VI) at={before+wu*.9}
meas tran holdm find i(VI) at={before+wu*1.9+2e-5}
meas tran ip find v(I_SENSE) at={t1+wu*.9}
meas tran im find v(I_SENSE) at={t1+wu*1.9+2e-5}
meas tran up find v(vab) at={t1+wu*.9}
meas tran um find v(vab) at={t1+wu*1.9+2e-5}
meas tran after find i(VI) at={TF+1e-4}
meas tran ttrip when v(lq)=0.5 rise=1
meas tran toff when v({out})=20 fall=1
meas tran thmax max v({pin['U4','6']}) from=11m to={TF}
meas tran ocmax max v({pin['U4','4']}) from=11m to={TF}
meas tran hvmax max v({hv}) from=11m to={tend}
meas tran hvmin min v({hv}) from=11m to={TF}
wrdata {name}.dat i(VI) v({out}) v(lq) v(I_SENSE)
.endc
.end""")
    open(name+'.cir','w').write('\n'.join(o)); return sense
C=[(f'load{r}',dict(RL=r)) for r in(0,500,1000,2000)]+[('w400',dict(w=400)),('hz100',dict(hz=100)),('low30',dict(high=False,ma=30,RL=1000)),('low5',dict(high=False,ma=5,RL=1000))]
F=[(f'f_{f}',dict(fault=f)) for f in('tail','tail82','stuck','gate','dac','hb0','hb1','R20','Q11','fb')]+[('f_tail_low',dict(fault='tail',high=False,ma=5,RL=1000)),('f_dac_low',dict(fault='dac',high=False,ma=5,RL=1000)),('f_tail_mid',dict(fault='tail',tf=32.1e-3)),('f_tail82_mid',dict(fault='tail82',tf=32.1e-3)),('f_short_low',dict(fault='tail82',high=False,ma=5,RL=0)),('f_sw4_mid',dict(fault='sw4',high=False,ma=30,tf=32.1e-3))]
F[9][1].update(pulses=False,tend=200e-3)
K=[(f'{p}_{q}',dict(ma=5,RL=1000,fault=q,run=p=='run',high=h=='H')) for p in('run','check') for h in 'H' for q in(None,'Q1','Q2','Q3','Q4','Q8')]
only=sys.argv[2:]
def main():
    os.chdir(os.environ.get('SIMDIR') or tempfile.mkdtemp())
    L=[c for c in C+F+K if not only or c[0] in only]
    while L:
        batch,L=L[:os.cpu_count() or 4],L[os.cpu_count() or 4:]; R=[]
        for n,kw in batch: s=deck(n,**kw); R.append((n,kw,s,subprocess.Popen(['ngspice','-b',n+'.cir'],stdout=open(n+'.log','w'),stderr=subprocess.STDOUT)))
        for n,kw,s,p in R: p.wait(); report(n,KW|kw,s)
def report(n,k,s):
    TF=k['tf']
    L=open(n+'.log').read(); m={a:float(v) for a,v in re.findall(r'^(\w+)\s+=\s+(\S+)',L,re.M)}
    ms=lambda x:f"{(m[x]-TF)*1e3:.2f} ms" if x in m else "no"
    pk=qp=cum=0; run=0; t0=None; e=0; over=0
    for l in open(n+'.dat'):
        f=list(map(float,l.split())); t,i=f[0],f[1]
        if t0 is not None and t>(TF if k['fault'] else 11e-3):
            d=t-t0; pk=max(pk,abs(i)); cum+=i*d; qp=max(qp,abs(cum)); over+=d*(abs(i)>.12); e+=i*i*k['RL']*d
        t0=t
    bad='  SIMULATION ERROR' if 'rror on line' in L or 'aborted' in L else ''
    if n[:2]=='f_': print(f"{n[2:]:10s} worst after the fault: peak {pk*1e3:.0f} mA, over 120 mA for {over*1e6:.0f} us, unbalanced charge {qp*1e6:.1f} uC; latch {ms('ttrip')}, output rail below 20 V {ms('toff')};{' current 0.1 ms later %.0f mA;'%(m['after']*1e3) if k['fault']=='sw4' else ''} HV max {m.get('hvmax',0):.0f} V{bad}")
    elif k['run'] and n[:4]!='run_': print(f"{n:9s} {'100' if k['high'] else ' 30'} mA range, set {k['ma']} mA, {k['w']} us, {k['hz']} Hz, {k['RL']} ohm: +{m['hold']*1e3:.1f} / {m['holdm']*1e3:.1f} mA; peak {pk*1e3:.0f} mA; charge {abs(m['hold'])*k['w']:.1f} uC; HV sags to {m['hvmin']:.0f} V; margins: current {m['ocmax']:.2f} of 0.67 V, time {m['thmax']:.2f} of 1.99 V; latch {ms('ttrip')}{bad}")
    else: print(f"{n:11s} regulator +{m['ip']/s*1e3:.1f} / -{m['im']/s*1e3:.1f} mA; load voltage {m['up']:+.2f} / {m['um']:+.2f} V; jack peak {pk*1e3:.2f} mA; latch {ms('ttrip')}{bad}")
main()
