"""Simulates the output stage and the protection straight from the KiCad netlist,
so what is tested is the circuit as drawn, not a hand-made copy of it.

    kicad-cli sch export netlist -o board.net ../kicad/bioresonator.kicad_sch
    python3 simulate.py board.net

Needs ngspice. The transistor, op-amp and comparator models are simplified, the
load on the electrode jack is skin-like (100 ohm in series with R parallel to
20 nF). Faults start at t = 30 ms. In the "check" runs relay K1 is at rest, so
the stage works into R50 and the jack must stay dead. A simulation does not
replace measurements on resistors.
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
ms=lambda k:f"{(m[k]-.03)*1e3:.2f} ms" if k in m else "no"
P=lambda r,*a:' '.join(pin[r,str(i)] for i in a)
def deck(name,RL,w,ma,fault=None,hz=150,tf=30e-3,tend=60e-3,run=True,pulses=True):
    T=1/hz; wu=w*1e-6; o=['* '+name]
    for r,v in val.items():
        k=re.match('[A-Z]+',r)[0]
        if r in('C1','C3','C5','C4','C6','C2','C7','C8','C9'): continue
        if k=='R' and (r,'1') in pin and r not in('R1','R2','R3','R4','R5','R6','R7'): o.append(f'{r} {P(r,1,2)} {num(v)}')
        if k=='C': o.append(f'{r} {P(r,1,2)} {num(v)}')
        if k=='Q' and r!='Q13': o.append(f"{r} {P(r,3,2,1)} {'QN' if v=='2N5551' else 'QP'}")
        if k=='D' and v=='BAT54S': o+= [f'{r}a {P(r,1,3)} ds',f'{r}b {P(r,3,2)} ds']
        if k=='D' and v.startswith('1N'): o.append(f'{r} {P(r,2,1)} dj')
    a,b,out=[pin['U1',x] for x in('3','2','1')]
    o.append(f'Bop oi 0 I=-1e-3*tanh((v({a})-v({b}))*10)\nRo oi 0 1meg\nCo oi 0 159p\nDc1 oi c5 dx\nVc5 c5 0 4.5\nDc2 0 oi dx\nBout {out} 0 V=min(max(v(oi),0),4.9)')
    for i,(p,n,q) in enumerate((('3','2','1'),('5','6','7'))):
        o.append(f"Bcmp{i} {pin['U4',q]} 0 I=0.5*(1+tanh((v({pin['U4',n]})-v({pin['U4',p]}))*2000))*6m*tanh(v({pin['U4',q]})*10)")
    pre,clr,q,qn=[pin['U5',x] for x in('4','1','5','6')]
    o.append(f"Blat 0 lq I=v({clr})<1.6 ? -10m : (v({pre})<1.6 ? 10m : (v(lq)>0.3 ? 1m : -1m))\nClat lq 0 1n\nCpre {pre} 0 20p\nDq1 lq q1 dx\nVq1 q1 0 0.6\nDq2 0 lq dx\nBq {q} 0 V=v(lq)>0.5?v(_3V3):0\nBqn {qn} 0 V=v(lq)>0.5?0:v(_3V3)")
    dv=ma*1e-3*22*5.02; p0=12e-3
    o.append(f"""V5 _5V 0 5
V3 _3V3 0 PWL(0 0 1m 3.3)
V24 rawin 0 24
VRLY RELAY 0 {3.3 if run else 0}
Rcoil {P('K1',1,16)} 125
Rka {P('K1',4)} {P('K1',8 if run else 6)} 0.1
Rkb {P('K1',13)} {P('K1',9 if run else 11)} 0.1
Cka {P('K1',4)} {P('K1',6 if run else 8)} 2p
Ckb {P('K1',13)} {P('K1',11 if run else 9)} 2p
Bab vab 0 V=v(ELEC_A)-v(ELEC_B)
Bco vco 0 V=v(_5V)-v({pin['K1','16']})
Rja JACK_A 0 100meg
Rjb JACK_B 0 100meg
Rraw rawin {pin['Q8','1']} 10
Craw {pin['Q8','1']} 0 47u IC=24
VTF tf 0 PWL(0 0 {tf} 0 {tf+1e-7} 1)
VP PH_PLUS0 0 PULSE(0 {3.3 if pulses else 0} {p0} 50n 50n {wu} {T})
VN PH_MINUS 0 PULSE(0 {3.3 if pulses else 0} {p0+wu+1e-5} 50n 50n {wu} {T})
{'B' if fault=='stuck' else 'E'}PP PH_PLUS 0 {'V=v(tf)>0.5?3.3:v(PH_PLUS0)' if fault=='stuck' else 'PH_PLUS0 0 1'}
VS I_SET 0 {dv if fault=='stuck' else f'PULSE(0 {dv} {p0-3e-5} 1u 1u {2*wu+6e-5} {T})'}
VA al 0 PULSE(0 3.3 5m 50n 50n 1m 2m)
BA ALIVE 0 V=v(tf)>0.5?{ {'hb0':'0','hb1':'3.3','hbp':'(time>'+str(tf+.06)+'?v(al):0)'}.get(fault,'v(al)')}:v(al)
VI JACK_A sk 0
Rk1 sk sk2 {min(100,max(RL,1))}
Rk2 sk2 JACK_B {max(RL-100,1)}
Ck sk2 JACK_B 20n
.model QN NPN(IS=2.5e-15 BF=120 VAF=100 CJE=20p CJC=6p TF=0.6n TR=200n)
.model QP PNP(IS=2e-14 BF=120 VAF=100 CJE=20p CJC=6p TF=0.6n TR=200n)
.model dx D
.model dj D(IS=4e-9 N=1.9 RS=0.5)
.model ds D(IS=1e-7 N=1.05 RS=2)
.model sw SW(VT=0.5 VH=0.01 RON=1 ROFF=100meg)""")
    if fault in('tail','tail680'): o.append(f"Sf1 {P('Q5',3,1)} tf 0 sw")
    if fault=='tail680': o.append(f"Sf2 {P('R20',1,2)} tf 0 sw")
    if fault=='pnp': o.append(f"Sf3 {P('Q1',3,1)} tf 0 sw")
    if fault in('Q1','Q2','Q3','Q4'): o.append(f"Sg {P(fault,3,1)} tf 0 sw")
    if fault=='R20': o.append(f"Sf2 {P('R20',1,2)} tf 0 sw")
    hv='_24V'
    o.append(f""".options reltol=2e-3 abstol=1e-9 vntol=1e-5 itl4=300 gmin=1e-11 method=gear
.tran 2u {tend} 0 2u
.control
run
meas tran hold find i(VI) at={p0+2*T+wu*.9}
meas tran holdm find i(VI) at={p0+2*T+wu*1.9+1e-5}
meas tran ip find v(I_SENSE) at={(tf//T+3)*T+p0-T+wu*.9}
meas tran im find v(I_SENSE) at={(tf//T+3)*T+p0-T+wu*1.9+1e-5}
meas tran up find v(vab) at={(tf//T+3)*T+p0-T+wu*.9}
meas tran ue find v(vab) at={(tf//T+3)*T+p0-T+8e-6}
meas tran um find v(vab) at={(tf//T+3)*T+p0-T+wu*1.9+1e-5}
meas tran coil find v(vco) at={tf}
meas tran back when v(_24V)=20 td={tf+60e-3 if tend>.1 else 0} rise=1
meas tran t5 when v(_24V)=5 fall=1
meas tran ttrip when v(lq)=0.5 rise=1
meas tran toff when v({hv})=12 fall=1
meas tran glmax max v({pin['U4','6']}) from=15m to={tf}
meas tran ocmax max v({pin['U4','2']}) from=15m to={tf}
wrdata {name}.dat i(VI) v({hv}) v(lq)
.endc
.end""")
    open(name+'.cir','w').write('\n'.join(o))
C=[('k_short',0,100,30),('k_500',500,100,30),('k_1k',1000,100,30),('k_3k',3000,100,30),('k_5mA',500,100,5),('k_300us',1000,300,10),
('k_tail',500,100,30,'tail'),('k_tail680',500,100,30,'tail680'),('k_stuck',500,100,30,'stuck'),('k_hb0',1000,100,30,'hb0'),('k_hb1',1000,100,30,'hb1'),('k_idlehb',1000,100,5,'hbp')]
# the same shorts on the electrodes, then in the self-check, 5 mA
C+=[(f'{p}_{q}',1000,100,5,q) for p in('run','check') for q in(None,'Q1','Q2','Q3','Q4')]
os.chdir(tempfile.mkdtemp())
P_=[]
for c in C: deck(*c,**(dict(run=False) if c[0].startswith('check') else {}),**(dict(pulses=False,tend=130e-3) if c[0]=='k_idlehb' else {})); P_.append((c,subprocess.Popen(['ngspice','-b',c[0]+'.cir'],stdout=open(c[0]+'.log','w'),stderr=subprocess.STDOUT)))
for c,p in P_:
    p.wait(); L=open(c[0]+'.log').read(); m={k:float(v) for k,v in re.findall(r'^(\w+)\s+=\s+(\S+)',L,re.M)}
    q=[];pk=0;qa=0;t0=None;over=0;Q=0
    for l in open(c[0]+'.dat'):
        f=list(map(float,l.split())); t,i=f[0],f[1]
        if t0 is not None:
            if t>15e-3: 
                if abs(i)>.031: over+=t-t0
                pk=max(pk,abs(i)); qa+=abs(i)*(t-t0)
            if t>30e-3 and len(c)>4: q.append(i*(t-t0))
        t0=t
    s=0;Qm=0
    for x in q: s+=x; Qm=max(Qm,abs(s))
    err='ERR' if 'rror on line' in L or 'aborted' in L else ''
    if c[0][0]!='k':
        a,b,u,w=[m.get(k,0) for k in('ip','im','up','um')]; np=sum(1 for n in range(99) if 15e-3<12e-3+n/150<60e-3)
        print(f"{c[0]:11s} regulator +{a/.022:.1f} / -{b/.022:.1f} mA; load voltage {u:+.2f} / {w:+.2f} V; charge at the jack {qa/np*1e9:.1f} nC per pulse; coil {m.get('coil',0):.2f} V; latch {ms('ttrip')}",err); continue
    if c[0]=='k_idlehb': print(f"idle, B5 stopped: 24 V below 12 V after {ms('toff')}, below 5 V after {ms('t5')}; B5 resumed after 60 ms: above 20 V {(m.get("back",9)-.09)*1e3:.1f} ms later; latch {ms("ttrip")}",err); continue
    print(f"{c[0][2:]:8s} hold +{m.get('hold',0)*1e3:.1f} / {m.get('holdm',0)*1e3:.1f} mA; peak {pk*1e3:.0f} mA, over 31 mA for {over*1e6:.2f} us; latch {ms("ttrip")}, 24 V off {ms("toff")}; gate-RC max {m.get('glmax',0):.2f} oc {m.get('ocmax',0):.2f} Qnet {Qm*1e6:.1f} uC",err)
