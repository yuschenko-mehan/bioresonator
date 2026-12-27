"""Simulates the muscle-signal input (sheet 7) from the KiCad netlist: gain over
frequency, loose electrodes, and how long it needs after stimulation stops.

    python3 simulate_emg.py board.net

Needs ngspice. Amplifiers are ideal apart from soft limits near the supply rails. Each electrode is
10 kohm in parallel with 100 nF; "after stimulation" puts +/-35 V pulses between
the two measuring electrodes for one second, which is harsher than real use.
"""
import os,re,subprocess,sys,tempfile
src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'simulate.py')).read().split('# parts that are not')[0]; exec(src)
PARTS='C30 C31 C32 C33 C34 C36 C37 C38 R70 R71 R72 R73 R74 R76 R77 R78 R79 R80 R81'.split()
def deck(name,body,ana,loose=''):
    o=['* '+name,'V3 _3V3 0 DC 3.3']
    for r in PARTS: o.append(f'{r} {P(r,1,2)} {num(val[r])}')
    for r in('D15','D16'): o+=[f'{r}a {P(r,1,3)} dn',f'{r}b {P(r,3,2)} dn']
    p,n,out,ref=[pin['U8',x] for x in('3','2','6','5')]; g=1+100e3/num(val['R75'])
    o.append(f"Bina ina 0 V=1.65+1.6*tanh((({g})*(v({p})-v({n}))+v({ref})-1.65)/1.6)\nRina ina {out} 10")
    for i,(a,b,y) in enumerate((('3','2','1'),('5','6','7'))):
        a,b,y=[pin['U9',x] for x in(a,b,y)]
        o.append(f"Bo{i} o{i} 0 V=1.65+1.63*tanh((v({a})-v({b}))*1e4)\nRo{i} o{i} p{i} 1k\nCo{i} p{i} 0 265n\nEy{i} {y}x 0 p{i} 0 1\nRy{i} {y}x {y} 50")
    for k,(net,node) in enumerate((('EMG_T','bt'),('EMG_R','br'),('EMG_REF','bb'))): o.append(f"Re{k} {net} {node} {1e12 if net[4:] in loose.split() else 1e4}\nCe{k} {net} {node} {1e-15 if net[4:] in loose.split() else 1e-7}")
    o.append(body+'\n.model dn D(IS=5e-9 N=1.9 RS=1)\n.model dx D\n.options reltol=1e-3 gmin=1e-14 method=gear\n'+ana+'\n.end'); open(name+'.cir','w').write('\n'.join(o))
    return subprocess.run(['ngspice','-b',name+'.cir'],capture_output=True,text=True).stdout
os.chdir(tempfile.mkdtemp())
F=[5,16,20,50,100,200,480,1000,2000]
t=deck('ac','Et bt bb x bb 0.5\nEr br bb x bb -0.5\nVx x bb DC 0 AC 1','.control\nac dec 50 1 10k\n'+'\n'.join(f'meas ac g{f} find vm(EMG_ADC) at={f}' for f in F)+'\n.endc')
G={int(a):float(b) for a,b in re.findall(r'^g(\d+)\s+=\s+(\S+)',t,re.M)}; print('gain, skin to ADC: '+', '.join(f'{f} Hz {G[f]:.0f}' for f in F))
for l in('','T','R','REF','T R'):
    t=deck('dc','Rt bt bb 100\nRr br bb 100','.control\nop\nprint v(EMG_ADC)\n.endc',l); print(f"electrodes off: {l or 'none':5s} output rests at {float(re.search(r'= (\S+)',t.split('mg_adc')[-1])[1]):.2f} V")
t=deck('rec','Vt bt bb PULSE(0 35 10m 1u 1u 300u 20m 50)\nVr br bb PULSE(0 35 10.32m 1u 1u 300u 20m 50)','.control\ntran 20u 4\nwrdata rec.dat v(EMG_ADC)\n.endc')
D=[tuple(map(float,l.split())) for l in open('rec.dat')]; end=D[-1][1]; stop=.99+62e-5
for mv in(200,50,10): last=max(a for a,b in D if abs(b-end)>mv/1e3); print(f'after 50 pulses: within {mv} mV of rest {max(0,last-stop)*1e3:.0f} ms after the last pulse')
