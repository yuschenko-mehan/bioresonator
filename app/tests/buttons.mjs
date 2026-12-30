// Presses every button of the built app in Chrome and checks what it does.
// Run from the repository root after build-app.sh, with Playwright installed:
//   node app/tests/buttons.mjs dist
// The Bluetooth part talks to a stand-in for the device, not to a real one.
import { chromium } from 'playwright';
import http from 'http'; import fs from 'fs';
const root=process.argv[2];
const types={html:'text/html',js:'text/javascript',css:'text/css',wasm:'application/wasm',woff2:'font/woff2'};
const srv=http.createServer((q,r)=>{const p=root+(q.url==='/'?'/index.html':q.url.split('?')[0]);if(!fs.existsSync(p)){r.writeHead(404);return r.end()}r.writeHead(200,{'content-type':types[p.split('.').pop()]||'text/plain'});r.end(fs.readFileSync(p))}).listen(8123);
const b=await chromium.launch({executablePath:process.env.CHROME,args:['--no-sandbox']});
const log=[];
async function page(w,h,scheme){const c=await b.newContext({viewport:{width:w,height:h},colorScheme:scheme});const p=await c.newPage();p.on('console',m=>log.push(m.text()));p.on('pageerror',e=>log.push('ERR '+e.message));await p.goto('http://localhost:8123/');await p.waitForSelector('.device canvas',{timeout:15000});await p.waitForTimeout(700);return p}
const over=p=>p.evaluate(()=>document.documentElement.scrollWidth-innerWidth);

// Records every distinct button seen, and which of them were clicked.
const seen=new Map(), hit=new Set(); let pass=0; const bad=[];
const KEY=e=>{const v=document.querySelector('main').dataset.view;const n=(e.getAttribute('aria-label')||e.innerText).trim().replace(/\s+/g,' ');const top=e.closest('header')?'шапка':e.closest('nav')?'меню':e.closest('.gate')?'застереження':e.closest('.notice')?'повідомлення':v;const slot=e.closest('.slots div');return top+' / '+(slot?slot.querySelector('span').innerText+' ':'')+n};
// The same buttons in English are not new ones.
async function scan(p){if(await p.getAttribute('html','lang')==='en')return;for(const k of await p.evaluate(K=>{const f=eval(K);return [...document.querySelectorAll('button')].map(f)},'('+KEY+')'))seen.set(k,1)}
const make=async(o={})=>{const c=await b.newContext({viewport:{width:390,height:844},permissions:['clipboard-read','clipboard-write']});const p=await c.newPage();p.setDefaultTimeout(4000);
 p.on('console',m=>log.push(m.text()));p.on('pageerror',e=>log.push('ERR '+e.message));
 // Every fold is opened as it appears, so that every button can be reached. phone.mjs keeps them shut.
 await p.addInitScript(()=>new MutationObserver(()=>document.querySelectorAll('details:not([open])').forEach(d=>d.open=true)).observe(document,{childList:true,subtree:true}));
 if(o.ble||o.clock)await p.clock.install();if(o.ble)await p.addInitScript(()=>{window.sentBle=[];window.raw=[];window.say=s=>setTimeout(()=>window.bleText(s+'\n'),1);window.reply={hello:'CODE:0000abcd',signed:null};window.AndroidBle={connect(){setTimeout(()=>window.bleState('connected'),50)},write(t){window.raw.push(t.trim());if(t.startsWith('HELLO:'))return window.reply.hello&&window.say(window.reply.hello);const m=t.trim().match(/^(.*)#(\d+)#([0-9a-f]{8})$/);window.sentBle.push(m?m[1]:'UNSIGNED '+t.trim());if(window.reply.signed)window.say(window.reply.signed)},disconnect(){setTimeout(()=>window.bleState('closed'),50)}}});
 await p.goto('http://localhost:8123/');await p.waitForSelector('.device canvas',{timeout:15000});await p.waitForTimeout(300);return p};
const click=async(p,loc)=>{const l=typeof loc==='string'?p.locator(loc).first():loc;await scan(p);hit.add(await l.evaluate((e,K)=>eval(K)(e),'('+KEY+')'));await l.click();await (p.fake?p.clock.runFor(250):p.waitForTimeout(250));await scan(p)};
const B=(p,t)=>p.getByRole('button',{name:t,exact:true}).first();
const ok=(n,c,x)=>{if(c)pass++;else{bad.push(n+' => '+x);}};
const eq=(n,a,e)=>ok(n,a===e,JSON.stringify(a)+' expected '+JSON.stringify(e));
const T=async(n,f)=>{try{await f()}catch(e){bad.push(n+' CRASH '+e.message.split('\n').slice(0,3).join(' ')+(e.stack.match(/mjs:\d+:\d+/g)||[]).join(' '))}};
const INSIDE={'Повільне дихання':'Ще','Щоденник':'Ще','Імпульси':'Ще','Diary':'More','Pulses':'More'};
const nav=async(p,t)=>{const by=INSIDE[t];await click(p,p.locator('nav').getByRole('button',{name:by||t,exact:true}));if(by)await click(p,p.locator('.doors button').filter({hasText:t}));};
const busy=async p=>{await nav(p,'Прилад');await click(p,p.locator('.go'));await click(p,B(p,'Дозволити старт'));await p.waitForTimeout(2200);};
const st=p=>p.innerText('.state strong'), amp=p=>p.innerText('.amp b'), pressed=l=>l.getAttribute('aria-pressed');
const clip=p=>p.evaluate(()=>navigator.clipboard.readText());
const hash=p=>p.evaluate(()=>document.querySelector('.device canvas').toDataURL());
const M=(p,c)=>p.locator('.modes button').filter({has:p.locator('b',{hasText:c})});
const ALL=['S1','M3','P1','M1','M2','E1','E2','E3','E4','E5'], SLOTS=['S1','M1','M2'];
const R=[];
const nameOf=p=>p.innerText('.state strong');
async function control(){
 const p=await make();
 await T('start',async()=>{
  await click(p,B(p,'Eng'));eq('Eng',await p.getAttribute('html','lang'),'en');
  for(const [n,v] of [['Device','control'],['Muscles','muscles'],['Points','points'],['Pulses','base'],['Diary','lab'],['More','more'],['Home','start']]){await nav(p,n);eq('nav '+n,await p.getAttribute('main','data-view'),v);}
  await p.reload();await p.waitForSelector('.device canvas');
  await click(p,B(p,'Bioresonator'));for(const n of ['Menu','Back','Turn the knob left','Turn the knob right','Press the knob'])await click(p,B(p,n));
  await click(p,B(p,'Connect a device'));await click(p,p.locator('.notice button'));await p.reload();await p.waitForSelector('.device canvas');eq('language kept after reload',await p.getAttribute('html','lang'),'en');
  await click(p,B(p,'Укр'));eq('Укр',await p.getAttribute('html','lang'),'uk');
  await click(p,B(p,"Під'єднати прилад"));ok('start connect no BLE',await p.locator('.notice').count()===1,'no notice');
  await click(p,p.locator('.notice button'));eq('notice close',await p.locator('.notice').count(),0);
  for(const n of ['Меню','Назад','Натиснути ручку','Повернути ручку ліворуч','Повернути ручку праворуч'])await scan(p);
  for(const v of ['points','muscles','control'].entries()){await click(p,p.locator('.doors button').nth(v[0]));eq('door '+v[1],await p.getAttribute('main','data-view'),v[1]);if(v[0]<2)await click(p,p.locator('header .name'));}
  await click(p,p.locator('header .name'));
  for(const [n,v] of [['Струм сам повертається','control'],['Усі точки з поясненням','points'],['Повільне дихання','breath']]){
   await click(p,p.getByRole('button',{name:n}).first());eq('new '+n,await p.getAttribute('main','data-view'),v);
   if(v==='control')ok('current is returning',(await p.innerText('.amp p')).includes('ваш рівень'),await p.innerText('.amp p'));
   await click(p,p.locator('header .name'));}
  await nav(p,'Головна');ok('home from the menu',await p.locator('.hero').count()===1,'no hero');await nav(p,'Прилад');await click(p,p.locator('header .name'));ok('logo home',await p.locator('.hero').count()===1,'no hero');
  // the device buttons on the start page: opening demo is running
  await click(p,B(p,'до 100 мА'));await click(p,B(p,'до 30 мА'));await p.reload();await p.waitForSelector('.device canvas');await p.waitForTimeout(300);
  let h=await hash(p);await click(p,B(p,'Повернути ручку праворуч'));await p.waitForTimeout(300);ok('start knob right changes screen',h!==await hash(p),'same');
  h=await hash(p);await click(p,B(p,'Повернути ручку ліворуч'));ok('start knob left',h!==await hash(p),'same');
  await click(p,B(p,'Натиснути ручку'));await click(p,B(p,'Меню'));await click(p,B(p,'Назад'));
 });
 await T('control',async()=>{
  await nav(p,'Прилад');eq('leaving the start page stops the show',await st(p),'Готовий');
  await click(p,B(p,"Під'єднати прилад"));eq('control connect notice',await p.locator('.notice').count(),1);await click(p,p.locator('.notice button'));
  const snd=B(p,'Звук імпульсів');await click(p,snd);eq('sound on',await pressed(snd),'true');await click(p,snd);eq('sound off',await pressed(snd),'false');
  for(const m of ALL){const l=M(p,m);await click(p,l);eq('mode '+m,await pressed(l),'true');}
  await click(p,p.locator('.modes button').nth(0));
  // profiles: save S1 to 1, M1 to 2, M2 to 3, then load each
  for(let i=0;i<3;i++){await click(p,M(p,SLOTS[i]));await click(p,p.locator('.slots div').nth(i).locator('button').nth(1));}
  for(let i=0;i<3;i++){await click(p,p.locator('.slots div').nth(i).locator('button').nth(0));eq('profile '+(i+1),await pressed(M(p,SLOTS[i])),'true');}
  for(const v of ['без клацання','лише тривога','усе']){await click(p,p.locator('.volume').getByRole('button',{name:v}));eq('volume '+v,await pressed(p.locator('.volume').getByRole('button',{name:v})),'true');}
  await click(p,p.locator('.modes button').nth(0));
  await click(p,p.locator('.go'));eq('start asks',await st(p),'Підтвердіть');
  await click(p,p.locator('.stop'));eq('stop in confirm',await st(p),'Готовий');
  await click(p,p.locator('.go'));await click(p,B(p,'Назад'));eq('Back refuses start',await st(p),'Готовий');
  await click(p,p.locator('.go'));await click(p,B(p,'Меню'));eq('Menu refuses start',await st(p),'Готовий');
  await click(p,p.locator('.go'));await click(p,B(p,'Дозволити старт'));await p.waitForTimeout(2300);eq('running',await st(p),'Працює');eq('starts at 0',await amp(p),'0,0');
  ok('minus disabled at 0',await B(p,'Зменшити струм').isDisabled(),'enabled');
  // spots
  const rec=B(p,'Записати замір');for(let i=0;i<12&&await rec.isDisabled();i++)await p.waitForTimeout(400);
  await click(p,rec);await click(p,rec);eq('spots',await p.locator('.spots li').count(),2);await click(p,B(p,'Очистити'));eq('spots cleared',await p.locator('.spots li').count(),0);
  await click(p,B(p,'Збільшити струм'));await p.waitForTimeout(500);eq('plus',await amp(p),'0,5');
  await click(p,B(p,'Збільшити струм'));await p.waitForTimeout(500);eq('plus2',await amp(p),'1,0');
  await click(p,B(p,'Зменшити струм'));await p.waitForTimeout(500);eq('minus',await amp(p),'0,5');
  await click(p,B(p,'Повернути ручку праворуч'));await p.waitForTimeout(500);eq('knob +',await amp(p),'1,0');
  await click(p,B(p,'Повернути ручку ліворуч'));await p.waitForTimeout(500);eq('knob -',await amp(p),'0,5');
  ok('modes locked while running',await p.locator('.modes button').first().isDisabled(),'enabled');
  await click(p,B(p,'Копіювати CSV'));ok('csv',(await clip(p)).split('\n').length>2,await clip(p));
  await click(p,p.locator('.stop'));eq('stop',await st(p),'Готовий');
 });
 await T('knob start stop',async()=>{
  for(const [n,l] of [['Назад','Back'],['Меню','Menu'],['Натиснути ручку','Knob']]){
   await click(p,B(p,'Натиснути ручку'));await p.waitForTimeout(2300);eq('knob starts before '+l,await st(p),'Працює');
   await click(p,B(p,n));eq(l+' stops',await st(p),'Готовий');}
 });
 await T('hands',async()=>{
  const run=async()=>{await click(p,B(p,'Натиснути ручку'));await p.waitForTimeout(2300)};
  await run();await click(p,B(p,'Відірвати електрод'));await p.waitForTimeout(500);eq('lift',await st(p),'Шукаю контакт');
  await click(p,B(p,'Притиснути'));await p.waitForTimeout(1800);eq('press back',await st(p),'Працює');eq('current zero after contact loss',await amp(p),'0,0');
  const sh=B(p,'Замкнути електроди');await click(p,sh);await p.waitForTimeout(800);ok('short not running',await st(p)!=='Працює',await st(p));await click(p,sh);eq('short off',await pressed(sh),'false');
  await p.waitForTimeout(1800);if(await st(p)!=='Працює')await run();
  const u=B(p,'Увімкнути USB');await click(p,u);await p.waitForTimeout(400);eq('usb blocks',await st(p),'Готовий');
  await click(p,B(p,'Натиснути ручку'));await p.waitForTimeout(500);eq('usb start refused',await st(p),'Готовий');
  await click(p,p.locator('.hands button[aria-pressed=true], .col button[aria-pressed=true]').filter({hasText:'USB'}).first());
  await run();eq('after usb',await st(p),'Працює');await click(p,B(p,'Збільшити струм'));
  const br=B(p,'Зламати транзистор');await click(p,br);await p.waitForTimeout(1000);eq('broken',await st(p),'Аварія');
  ok('start disabled in fault',await p.locator('.go').isDisabled(),'enabled');
  await click(p,p.locator('.col button[aria-pressed=true]').filter({hasText:'ранзистор'}).first());
  await click(p,B(p,'Назад'));eq('Back clears fault',await st(p),'Готовий');
  // faults that only the self-check before a session can see
  for(const n of ['Замкнути ключ','Зіпсувати аварійне вимкнення']){const l=B(p,n);await click(p,l);await click(p,B(p,'Натиснути ручку'));await p.waitForTimeout(2500);eq(n+' is found',await st(p),'Аварія');await click(p,l);await click(p,B(p,'Назад'));eq(n+' cleared',await st(p),'Готовий');}
  for(const n of ['Суха','Звичайна','Волога','Повільно висихає','Повільно висихає'])await click(p,B(p,n));
  await run();const was=await amp(p);await click(p,B(p,'Спробувати підняти струм до 9 мА'));ok('stranger refused',(await p.innerText('.hands')).includes('ERROR:LOCKED'),'no answer');eq('stranger changes nothing',await amp(p),was);await click(p,p.locator('.stop'));
  // the size of the electrodes limits the current; the mock body reads 1 kOhm
  const limit=()=>p.innerText('.amp small');const big=await limit();for(const n of ['круглі 1 см','круглі 2 см','круглі 3,2 см','4 x 4 см','5 x 9 см','5 x 5 см']){await click(p,B(p,n));eq('size '+n,await pressed(B(p,n)),'true');if(n==='круглі 1 см')ok('small electrodes lower the limit',await limit()!==big,big);}
  const inn=B(p,'Струм лише всередині приладу');await click(p,inn);eq('mock on',await pressed(inn),'true');await run();eq('mock runs',await st(p),'Працює');ok('mock reads its resistor',/Опір\s+0,5/.test(await p.innerText('.facts')),await p.innerText('.facts'));await click(p,p.locator('.stop'));await click(p,inn);eq('mock off',await pressed(inn),'false');
 });
 await T('device menu',async()=>{
  // Menu -> seven rows; edit each with knob; Back leaves editing, Back leaves menu
  const lab=async i=>(await p.locator('.desk label output').nth(i).innerText());
  const all=async()=>(await p.locator('.desk label').allInnerTexts()).join('|').replace(/\s+/g,' ');
  const before=await all();
  await click(p,B(p,'Меню'));for(let r=0;r<7;r++){const h=await hash(p);const a=await all()+await p.getAttribute('html','lang');
   await click(p,B(p,'Натиснути ручку'));await click(p,B(p,'Повернути ручку праворуч'));ok('menu row '+r+' edits screen',h!==await hash(p),'same');
   R.push('row '+r+': '+a+' -> '+await all());await click(p,B(p,'Назад'));if(r<6)await click(p,B(p,'Повернути ручку праворуч'));}
  await click(p,B(p,'Назад'));eq('menu closed, still idle',await p.locator('.go').count(),1);
  ok('menu changed settings in app',before!==await all(),before);
  let m0=await pressed(p.locator('.modes button').nth(0));await click(p,B(p,'Повернути ручку праворуч'));eq('knob changes mode',await pressed(p.locator('.modes button').nth(1)),'true');
  await click(p,B(p,'Назад'));const h=await hash(p);await click(p,B(p,'Натиснути ручку'));ok('safety accepted',h!==await hash(p),'same');
 });
 await scan(p);await p.close();}
async function points(){
 const p=await make();await T('points',async()=>{
  await busy(p);await nav(p,'Точки');await click(p,B(p,'Показати всі точки на тілі'));await click(p,B(p,'Зупинити сеанс'));ok('stop from points',!(await B(p,'Передати на прилад').isDisabled()),'disabled');
  await click(p,B(p,'P1: голка без проколу'));await click(p,B(p,'Передати на прилад'));await click(p,B(p,'До приладу'));eq('point sends P1',await pressed(M(p,'P1')),'true');await nav(p,'Точки');
  const codes=p.locator('.codes button'),title=()=>p.innerText('.card h2'),body=()=>p.evaluate(()=>document.querySelector('.viewer canvas').toDataURL());
  // complaints: places are offered, and nothing is sent before every condition is ticked
  const needs=p.locator('.needs .list button'),back=()=>click(p,B(p,'← Що турбує?'));eq('complaints',await needs.count(),10);
  for(let i=0;i<10;i++){const l=needs.nth(i),name=await l.innerText();await click(p,l);eq('complaint '+name,await p.innerText('.map h1'),name);
   const send=p.locator('.row .main'),ticks=p.locator('.checks input'),places=p.locator('.aims button');
   eq(name+' has no list of codes',await codes.count(),0);ok(name+' source',await p.locator('.map a').count()>0,'none');ok(name+' doctor',await p.locator('.checks .stopped').count()===1,'none');ok(name+' starts unticked',await p.locator('.checks input:checked').count()===0&&await send.isDisabled(),'can send');
   const n=await ticks.count();for(let k=0;k<n;k++){ok(name+' locked before tick '+k,await send.isDisabled(),'can send');await ticks.nth(k).check();}
   for(let k=0;k<await places.count();k++){const c=await places.nth(k).locator('b').innerText();await click(p,places.nth(k));ok(name+' '+c,(await title()).startsWith(c+' ')&&await send.isEnabled(),await title());}
   const [,w,hz,mi]=(await p.innerText('.nums')).match(/(\d+) мкс, (\d+) Гц, (\d+) хв/);await click(p,send);await click(p,B(p,'До приладу'));
   const s=(await p.locator('.desk label').allInnerTexts()).join(' ').replace(/\s+/g,' ');ok(name+' sent',s.includes(w+' мкс')&&s.includes(hz+' Гц')&&s.includes(mi+' хв'),s);await nav(p,'Точки');}
  await click(p,B(p,'Поліневропатія ніг'));for(const t of await p.locator('.checks input').all())await t.check();await p.locator('.checks input').first().uncheck();ok('untick locks',await p.locator('.row .main').isDisabled(),'can send');
  await back();eq('back to the list',await needs.count(),10);await click(p,B(p,'Показати всі точки на тілі'));eq('the map has no conditions',await p.locator('.checks .stopped').count(),0);ok('free again',await p.locator('.row .main').isEnabled(),'locked');
  // every filter, and how many points it leaves
  const choose=async n=>{const o=p.locator('.filter option').filter({hasText:n});await p.locator('.filter').selectOption(await o.getAttribute('value'));await p.waitForTimeout(150);};
  const mer=p.locator('.meridian'),total=async()=>{let s=0;for(let i=0;i<14;i++){await mer.selectOption(String(i));await p.waitForTimeout(30);s+=await codes.count();}await mer.selectOption('');await p.waitForTimeout(100);return s};
  for(const [n,k] of [['Де можна струмом',137],['Не можна',224],['Усі точки',361]]){await choose(n);eq('meridians of '+n,await total(),k);eq(n+' has no wall of codes',await codes.count(),0);}
  for(const [n,k] of [['З дослідженнями',18],['Точки джерела ці',12],['Енергетичні центри',10]]){await choose(n);eq('filter '+n,await codes.count(),k);}await choose('Усі точки');
  // the body: both sexes, four sides, zoom, dragging, tapping
  for(const n of ['Жінка','Чоловік','Ззаду','Спереду']){const h=await body();await click(p,B(p,n));ok('view '+n,h!==await body(),'same picture');}
  await click(p,B(p,'Наблизити'));await click(p,B(p,'Наблизити'));await click(p,B(p,'Віддалити'));ok('zoomed',await p.locator('.viewer canvas.near').count()===1,'not near');
  await click(p,B(p,'Усе тіло'));ok('whole body',await B(p,'Віддалити').isDisabled(),'still near');
  const cv=p.locator('.viewer canvas');await cv.scrollIntoViewIfNeeded();let r=await cv.boundingBox(),h=await body();
  await p.mouse.move(r.x+r.width/2,r.y+r.height/2);await p.mouse.down();await p.mouse.move(r.x+r.width/2+90,r.y+r.height/2,{steps:4});await p.mouse.up();ok('drag turns',h!==await body(),'same picture');
  await click(p,B(p,'Спереду'));r=await cv.boundingBox();const was=await title();await p.mouse.click(r.x+r.width/2,r.y+r.height*.5-r.width/640*.54*165);await p.waitForTimeout(100);ok('tap comes closer',await B(p,'Віддалити').isEnabled(),'still far');const now=await title();ok('tap on the navel',now!==was&&/^(CV|KI)/.test(now),now);
  // search and meridian
  const find=p.locator('.seek input');await find.fill('хегу');eq('search by name',await codes.allInnerTexts().then(x=>x.join()),'LI4');await find.fill('zzz');ok('nothing found',(await p.innerText('.codes')).includes('Такої точки немає'),'no message');await find.fill('');
  // all 361 buttons: the card names the point, and only allowed points can be sent
  const all=[];for(let i=0;i<14;i++){await mer.selectOption(String(i));await p.waitForTimeout(100);await scan(p);all.push(...await p.evaluate(async K=>{const key=eval(K),out=[],wait=()=>new Promise(r=>setTimeout(r));for(const b of [...document.querySelectorAll('.codes button')]){b.click();await wait();await wait();const t=x=>(document.querySelector(x)||{}).innerText||'';out.push({key:key(b),code:b.innerText,on:b.getAttribute('aria-pressed'),title:t('.card h2'),shut:b.classList.contains('shut'),refused:t('.map .stopped[role=status]').length>20,send:[...document.querySelectorAll('.row .main')].length});}return out},'('+KEY+')'));}await mer.selectOption('');eq('every point pressed',new Set(all.map(a=>a.code)).size,361);
  for(const a of all){hit.add(a.key);ok('point '+a.code,a.on==='true'&&a.title.startsWith(a.code+' ')&&a.refused===!a.send&&!(a.shut&&a.send),JSON.stringify(a));}
  eq('points allowed',all.filter(a=>a.send).length,137);
  await choose('Енергетичні центри');for(let i=0;i<10;i++){await click(p,codes.nth(i));ok('centre '+i,(await p.innerText('.card')).includes('не виміряли')&&await p.locator('.map .main').count()===0,'claims or sends');}
  await choose('Де можна струмом');await p.locator('.seek input').fill('ST36');await click(p,codes.first());for(const n of ['круглі 1 см','круглі 2 см','круглі 3,2 см','4 x 4 см','5 x 9 см','5 x 5 см']){await click(p,B(p,n));eq('size at the point '+n,await pressed(B(p,n)),'true');}await p.locator('.seek input').fill('');
  // points with trials: what is written is what reaches the device
  await choose('З дослідженнями');
  for(let i=0;i<18;i++){const l=codes.nth(i),code=await l.innerText();await click(p,l);
   if(await pressed(B(p,'S1: рівний ритм'))!=='true')await click(p,B(p,'S1: рівний ритм'));const nums=await p.innerText('.nums');await click(p,B(p,'Передати на прилад'));await click(p,B(p,'До приладу'));
   const s=(await p.locator('.desk label').allInnerTexts()).join(' ').replace(/\s+/g,' ');const [,w,hz,mi]=nums.match(/(\d+) мкс, (\d+) Гц, (\d+) хв/);
   ok('sent '+code,s.includes(w+' мкс')&&s.includes(hz+' Гц')&&s.includes(mi+' хв'),nums+' vs '+s);await nav(p,'Точки');await click(p,B(p,'Показати всі точки на тілі'));await choose('З дослідженнями');}
  await click(p,B(p,'BL23'));await click(p,B(p,'Вести щоденник'));ok('to lab',(await p.innerText('.found h2')).startsWith('Поперек'),'zone');
 });await scan(p);await p.close();}
async function base(){
 const p=await make();await T('base',async()=>{
  await busy(p);await nav(p,'Імпульси');await click(p,B(p,'Зупинити сеанс'));
  for(const m of ALL){await click(p,B(p,m));eq('gen '+m,await pressed(B(p,m)),'true');}
  await click(p,B(p,'S1'));await click(p,B(p,'Копіювати форму, CSV'));ok('wave csv',(await clip(p)).startsWith('time_us'),'none');
  await click(p,B(p,'Передати на прилад'));await click(p,B(p,'До приладу'));eq('base->control',await p.locator('.desk').count(),1);await nav(p,'Імпульси');
  await click(p,B(p,'Прилад може відтворити'));eq('filter',await p.locator('.studies li:visible').count(),5);
  const k=p.getByRole('button',{name:'Взяти в генератор'});const n=await k.count();eq('take buttons',n,5);
  for(let i=0;i<n;i++){await click(p,k.nth(i));ok('take '+i,/\d/.test(await p.innerText('.gen output >> nth=0')),'none');}
  await click(p,B(p,'Усі'));eq('all',await p.locator('.studies li:visible').count(),10);
  // another device's recording: an example, a file, and rubbish
  await click(p,B(p,'Показати на прикладі'));ok('example read',(await p.innerText('.read')).startsWith('200 мкс, 100 Гц'),await p.innerText('.read'));
  await click(p,B(p,'Передати імітацію на прилад'));await click(p,p.locator('.record').getByRole('button',{name:'До приладу'}));
  const s=(await p.locator('.desk label').allInnerTexts()).join(' ').replace(/\s+/g,' ');ok('imitation sent',s.includes('200 мкс')&&s.includes('100 Гц'),s);await busy(p);await nav(p,'Імпульси');
  await p.setInputFiles('.file input',{name:'a.csv',mimeType:'text/csv',buffer:Buffer.from('time_us,current_ma\n'+Array.from({length:60},(_,i)=>(i*10)+','+(i<20?5:i>=21&&i<41?-5:0)).join('\n'))});await p.waitForTimeout(300);ok('file read',(await p.innerText('.read')).startsWith('200 мкс, до 5,0'),await p.innerText('.read'));
  ok('imitation waits',await B(p,'Передати імітацію на прилад').isDisabled(),'enabled');await click(p,p.locator('.record').getByRole('button',{name:'Зупинити сеанс'}));await p.locator('#csv').fill('щось не те');ok('rubbish refused',await p.locator('.record .stopped').count()===1,'accepted');
 });await scan(p);await p.close();}
async function lab(){
 const p=await make();await T('lab',async()=>{
  await busy(p);await nav(p,'Щоденник');await click(p,B(p,'Порівняння режимів'));
  const picks=p.locator('.setup .pick button');const n=await picks.count();for(let i=0;i<n;i++){await click(p,picks.nth(i));eq('lab pick '+(await picks.nth(i).innerText()),await pressed(picks.nth(i)),'true');}
  const z=p.locator('.lab .zone');for(let i=0;i<await z.count();i++){await z.nth(i).click();eq('zone '+i,await p.locator('.lab .zone.on').count()>0,true);}
  await click(p,B(p,'S1'));
  ok('trial locked while running',await B(p,'Почати дослід').isDisabled(),'enabled');
  await click(p,B(p,'Зупинити сеанс'));
  await click(p,B(p,'Почати дослід'));eq('trial goes to controls',await p.locator('.trial').count(),1);
  await nav(p,'Щоденник');await click(p,B(p,'До приладу'));await nav(p,'Щоденник');await click(p,B(p,'Скасувати дослід'));eq('cancelled',await B(p,'Почати дослід').count(),1);
  await click(p,B(p,'Без струму'));await click(p,B(p,'Почати дослід'));await click(p,p.locator('.go'));await click(p,B(p,'Натиснути ручку'));await p.waitForTimeout(2500);await click(p,p.locator('.stop'));await p.waitForTimeout(500);
  eq('short trial cannot be saved',await B(p,'Записати').count(),0);await click(p,B(p,'Не записувати'));eq('discarded',await B(p,'Почати дослід').count(),1);
 });await scan(p);await p.close();}
async function notes(){
 const p=await make();await T('notes',async()=>{
  await nav(p,'Щоденник');await click(p,B(p,'Мої точки'));eq('empty',await p.locator('.notes li').count(),0);ok('no empty note',await B(p,'Зберегти замітку').isDisabled(),'enabled');
  const cv=p.locator('.viewer canvas');await cv.scrollIntoViewIfNeeded();const r=await cv.boundingBox();await p.mouse.click(r.x+r.width*.44,r.y+r.height*.62);await p.waitForTimeout(300);const name=await p.innerText('.place');ok('own place',name.startsWith('Своє місце, праворуч, поруч з'),name);
  for(const t of ['перша\nдва рядки','друга']){await p.locator('#note').fill(t);await click(p,B(p,'Зберегти замітку'));}eq('kept',await p.locator('.notes .where').count(),2);
  await click(p,B(p,'Жінка'));await click(p,B(p,'Чоловік'));eq('same place on both models',await p.innerText('.place'),name);
  await click(p,B(p,'Показати стандартні точки'));await click(p,B(p,'Показати стандартні точки'));for(const n of ['Наблизити','Віддалити','Ззаду','Спереду','Усе тіло'])await click(p,B(p,n));
  await click(p,p.locator('.notes .where').first());await click(p,B(p,'Копіювати всі'));ok('copied',(await clip(p)).includes('перша'),await clip(p));
  await click(p,B(p,'Видалити'));eq('deleted',await p.locator('.notes .where').count(),1);await click(p,B(p,'Повернути видалене'));eq('undone',await p.locator('.notes .where').count(),2);
  // the same notes from the card of a standard point
  await nav(p,'Точки');await click(p,B(p,'Показати всі точки на тілі'));await p.locator('.seek input').fill('ST36');await click(p,p.locator('.codes button').first());await p.locator('#note').fill('під коліном');await click(p,B(p,'Зберегти замітку'));
  ok('role shown',(await p.innerText('.role')).startsWith('Біль у шлунку'),await p.innerText('.role'));
  await p.reload();await p.waitForSelector('.device canvas');await nav(p,'Щоденник');await click(p,B(p,'Мої точки'));eq('notes survive reload',await p.locator('.notes .where').count(),3);ok('from the card',(await p.innerText('.notes .where >> nth=0')).startsWith('ST36'),'no');for(const w of await p.locator('.notes .where').all())await click(p,w);
 });await scan(p);await p.close();}
async function muscles(){
 const p=await make();await T('muscles',async()=>{
  await busy(p);await nav(p,"М'язи");ok('locked while running',await B(p,'Вибрати E1').isDisabled(),'enabled');await click(p,B(p,'Зупинити сеанс'));
  eq('programs',await p.locator('.programs li').count(),7);
  for(const m of ALL.filter(m=>!['S1','M3','P1'].includes(m))){await click(p,B(p,'Вибрати '+m));eq('choose '+m,await pressed(M(p,m)),'true');await nav(p,"М'язи");}
  const k=p.locator('.sounds button');eq('sounds',await k.count(),10);for(let i=0;i<10;i++)await click(p,k.nth(i));
  // Strength: a raise is refused while the muscle rests
  await click(p,B(p,'Вибрати E3'));await click(p,B(p,'Натиснути ручку'));await p.waitForTimeout(2300);
  await click(p,B(p,'Збільшити струм'));await p.waitForTimeout(500);eq('E3 raises',await amp(p),'0,5');
  await p.waitForTimeout(10500);await click(p,B(p,'Збільшити струм'));ok('E3 rest refuses',(await p.innerText('.notice')).includes('відпочиває'),'no notice');eq('E3 same current',await amp(p),'0,5');
  await click(p,p.locator('.notice button'));await click(p,p.locator('.stop'));
 });await scan(p);await p.close();}
async function ble(){
 const p=await make({ble:1});await T('ble',async()=>{
  await nav(p,'Прилад');await click(p,B(p,"Під'єднати прилад"));eq('gate',await p.locator('.gate').count(),1);
  await click(p,B(p,'Скасувати'));eq('gate cancel',await p.locator('.gate').count(),0);
  await click(p,B(p,"Під'єднати прилад"));await click(p,B(p,"Нічого з цього, під'єднати"));await p.waitForTimeout(400);
  // the code: asked for, refused, asked for again, accepted
  const run=()=>p.clock.runFor(400),field=p.locator('#code'),msg=()=>p.innerText('.gate [role=status]'),set=o=>p.evaluate(o=>Object.assign(window.reply,o),o);await run();
  eq('code asked',await field.count(),1);ok('no code, no answer',await B(p,'Підтвердити').isDisabled(),'enabled');eq('nothing sent before the code',await p.evaluate(()=>window.sentBle.length),0);
  await set({signed:'ERROR:LOCKED'});await field.fill('12a3456');eq('digits only',await field.inputValue(),'123456');await click(p,B(p,'Підтвердити'));await run();ok('wrong code',(await msg()).includes('не збігся'),await msg());
  await p.clock.runFor(3000);eq('one guess, not one a second',await p.evaluate(()=>window.sentBle.length),1);
  for(const [h,t] of [['ERROR:TOO_FAST','Забагато'],['ERROR:BUSY','йде сеанс'],['ERROR:BAD','стара прошивка'],['CODE:0000abcd','півтори']]){await set({hello:h});await click(p,B(p,'Новий код'));await run();ok('hello '+h,(await msg()).includes(t),await msg());}
  const good='STATE:IDLE;WHY:-;MODE:S1;AMP:0.0;MAX:30.0;US:100;HZ:80;Z:2000;RS:900;BATT:80;LEFT:600;MIN:10;SET:0;SND:1;LANG:UK;REST:0;SIZE:4;INNER:0;HIDE:0;EAR:0;HI:0;GOAL:0.0;CARE:0';
  await set({signed:good});await field.fill('123456');await click(p,B(p,'Підтвердити'));await run();eq('paired',await field.count(),0);await set({signed:null});
  const say=s=>p.evaluate(t=>window.bleText(t),s);const L=(st,a)=>`STATE:${st};WHY:-;MODE:S1;AMP:${a};MAX:30.0;US:100;HZ:80;Z:2000;RS:900;BATT:80;LEFT:600;MIN:10;SET:0;SND:1;LANG:UK;REST:0;SIZE:4;INNER:0;HIDE:0;EAR:0;HI:0;GOAL:${a};CARE:0\n`;
  globalThis.last=()=>p.evaluate(()=>window.sentBle.map(s=>s.trim()).filter(s=>s!=='PING'&&s!=='GET_STATUS'));
  const why=(await p.evaluate(()=>1));await say(L('IDLE','0.0'));await p.waitForTimeout(300);
  R.push('ble state '+await st(p)+' sent '+(await last()).join(','));
  await click(p,p.locator('.go'));ok('ble START',(await last()).includes('START'),(await last()).join());
  await nav(p,'Точки');await click(p,B(p,'Показати всі точки на тілі'));for(const l of await p.locator('.checks',{hasText:'Я лікар'}).locator('input').all())await l.check();await click(p,B(p,'Увімкнути режим лікаря'));
  await p.locator('.filter').selectOption({label:'Усі точки: 361'});await p.clock.runFor(300);await p.locator('.seek input').fill('HT1');await p.clock.runFor(300);await click(p,p.locator('.codes button').first());for(const l of await p.locator('.checks',{hasText:'Прочитав'}).locator('input').all())await l.check();const n0=(await last()).length;await click(p,p.locator('.row .main'));eq('ble limit goes first',(await last())[n0],'SET_CARE:5');await nav(p,'Прилад');
  await click(p,M(p,'M1'));ok('ble MODE',(await last()).includes('SET_MODE:M1'),(await last()).join());
  await say(L('RUN','1.0'));await p.waitForTimeout(300);
  await click(p,B(p,'Збільшити струм'));ok('ble +',(await last()).includes('SET_AMP:1.5'),(await last()).join());
  await click(p,B(p,'Зменшити струм'));ok('ble -',(await last()).includes('SET_AMP:0.5'),(await last()).join());
  await click(p,p.locator('.stop'));eq('ble STOP',(await last()).at(-1),'STOP');
  ok('device keys disabled',await B(p,'Меню').isDisabled(),'enabled');
  // a full trial against a device, with the browser clock moved on
  await say(L('IDLE','0.0'));await nav(p,'Щоденник');await click(p,B(p,'S1'));await click(p,B(p,'Почати дослід'));
  for(let i=0;i<75;i++){await say(L('RUN','2.0'));await p.clock.runFor(1000);}
  await say(L('IDLE','0.0'));await p.clock.runFor(300);
  await click(p,B(p,'Записати'));eq('saved',await p.locator('.found .log li').count(),1);
  await click(p,p.locator('.found').getByRole('button',{name:'Копіювати CSV'}));ok('lab csv',(await clip(p)).startsWith('time_ms'),'none');
  await click(p,B(p,'Видалити'));eq('deleted',await p.locator('.found .log li').count(),0);
  R.push('after delete: '+(await p.locator('.found button').allInnerTexts()).join(','));
  await click(p,p.locator('.found button').last());eq('undo',await p.locator('.found .log li').count(),1);
  await nav(p,'Прилад');ok('every command is signed',!(await p.evaluate(()=>window.sentBle.some(s=>s.startsWith('UNSIGNED')))),'unsigned');
  // the device was restarted and forgot the phone
  await say('ERROR:LOCKED\n');await run();eq('code asked again',await field.count(),1);await click(p,p.locator('.gate').getByRole('button',{name:"Від'єднати"}));await run();eq('left from the code',await p.locator('.gate').count(),0);
  await click(p,B(p,"Під'єднати прилад"));await click(p,B(p,"Нічого з цього, під'єднати"));await run();await set({signed:good});await field.fill('123456');await click(p,B(p,'Підтвердити'));await run();
  await click(p,B(p,"Від'єднати"));await p.waitForTimeout(300);ok('back to demo',await B(p,"Під'єднати прилад").count()===1,'no');
 });await scan(p);
 await T('reload',async()=>{await p.reload();await p.waitForSelector('.device canvas');await nav(p,'Щоденник');eq('journal survives reload',await p.locator('.found .log li').count(),1);});await p.close();}
async function reading(){
 const p=await make();
 await T('reading a muscle',async()=>{
  await nav(p,"М'язи");await click(p,B(p,"Побачити роботу м'яза"));await click(p,B(p,'Почати вимір'));
  const step=()=>p.innerText('.effort .state strong'),big=()=>p.innerText('.effort .big'),pull=v=>p.locator('#effort').fill(String(v));
  eq('waits',await step(),'Зачекайте');await p.waitForTimeout(1800);eq('rest',await step(),"Розслабте м'яз");await p.waitForTimeout(3000);eq('squeeze',await step(),'Стисніть щосили');
  await pull(100);await p.waitForTimeout(4200);eq('shows',await step(),'Ваше зусилля');ok('full effort',parseInt(await big())>80,await big());
  await pull(50);await p.waitForTimeout(1500);const h=parseInt(await big());ok('half effort',h>38&&h<62,h);await pull(0);await p.waitForTimeout(1500);ok('no effort',parseInt(await big())<8,await big());
  await click(p,B(p,'Відірвати електрод'));await p.waitForTimeout(400);eq('loose',await step(),'Електрод відійшов');await click(p,B(p,'Відірвати електрод'));
  await p.waitForTimeout(9200);eq('no squeeze, no scale',await step(),'Сигнал заслабкий');await click(p,B(p,'Виміряти знову'));eq('again',await step(),'Зачекайте');
  await click(p,B(p,'Закінчити'));eq('finished',await p.locator('.effort').count(),0);
  await busy(p);await nav(p,"М'язи");ok('not over a session',await B(p,'Почати вимір').isDisabled(),'enabled');await click(p,B(p,'Зупинити сеанс'));ok('free again',await B(p,'Почати вимір').isEnabled(),'disabled');
  await click(p,B(p,'Тренувати'));ok('programs back',await p.locator('.programs').count()===1,'none');
  // the strong range: for muscles only
  const nums=()=>p.locator('.programs .nums').nth(4).innerText();const low=await nums();await click(p,B(p,'до 100 мА'));ok('more for muscles',await nums()!==low&&(await nums()).includes('100,0'),await nums());
  await nav(p,'Прилад');await click(p,B(p,'до 30 мА'));await click(p,B(p,'до 100 мА'));await click(p,M(p,'S1'));ok('no points at 100 mA',(await p.innerText('.now .hint')).includes('лише для м'),await p.innerText('.now .hint'));
  await click(p,p.locator('.go'));eq('refused',await st(p),'Готовий');await click(p,p.locator('.notice button'));
  await click(p,M(p,'E3'));await click(p,p.locator('.go'));await click(p,B(p,'Дозволити старт'));await p.waitForTimeout(2500);eq('muscles run',await st(p),'Працює');
  await click(p,B(p,'до 30 мА'));eq('moving the switch stops',await st(p),'Готовий');await nav(p,"М'язи");await click(p,B(p,'до 30 мА'));eq('back to small',await nums(),low);
 });await p.close();}
async function blind(){
 const p=await make();const secret=()=>p.evaluate(()=>localStorage.getItem('blind'));
 await T('blind comparison',async()=>{
  await nav(p,'Щоденник');await click(p,B(p,'Сліпе порівняння'));
  await click(p,B(p,'Показати приклад результату'));ok('example verdict',(await p.innerText('.outcome h2')).includes('S1'),await p.innerText('.outcome h2'));await click(p,B(p,'Показати приклад результату'));
  for(const z of ['Плече','Передпліччя','Поперек','Стегно','Коліно','Стопа','Литка','Біль','Втома',"Напруга м'язів"])await click(p,B(p,z));
  const first=p.getByRole('group',{name:'Перший режим'}).getByRole('button'),second=p.getByRole('group',{name:'Другий режим'}).getByRole('button');
  for(const i of [1,3,0])await click(p,first.nth(i));ok('no pair of one mode',await second.nth(0).isDisabled(),'enabled');for(const i of [3,2,1])await click(p,second.nth(i));
  await click(p,B(p,'Почати порівняння'));ok('order kept',/^calf,tension,S1,M1,[01]{10}$/.test(await secret()),await secret());
  await click(p,B(p,'Почати сеанс'));eq('to the device',await p.getAttribute('main','data-view'),'control');
  const text=await p.innerText('main');ok('no name on the page',!/\b(S1|M1)\b/.test(text)&&text.includes('назву режиму приховано'),text.slice(0,300));eq('no settings',await p.locator('.modes').count(),0);
  await nav(p,"М'язи");eq('muscle page tells nothing',await p.locator('.programs li.on').count(),0);
  await nav(p,'Щоденник');ok('other tab closed',await B(p,'Порівняння режимів').isDisabled(),'open');await click(p,B(p,'До приладу'));
  // looking at the mode on the device spoils the session
  await click(p,p.locator('.go'));await click(p,B(p,'Назад'));await click(p,B(p,'Повернути ручку праворуч'));ok('uncovered',await p.locator('.modes').count()===2,'covered');
  await nav(p,'Щоденник');await click(p,B(p,'Скасувати сеанс'));ok('still ten',/^calf,tension,S1,M1,[01]{10}$/.test(await secret()),await secret());
  await click(p,B(p,'Почати сеанс'));await click(p,p.locator('.go'));await click(p,B(p,'Дозволити старт'));await p.waitForTimeout(2300);await click(p,p.locator('.stop'));await p.waitForTimeout(300);
  ok('short session refused',(await p.innerText('.setup')).includes('менше хвилини'),await p.innerText('.setup'));await click(p,B(p,'Зрозуміло'));
  await nav(p,'Прилад');ok('cover lifted afterwards',await p.locator('.modes').count()===2,'covered');await nav(p,'Щоденник');
  await busy(p);await nav(p,'Щоденник');ok('busy',await B(p,'Почати сеанс').isDisabled(),'enabled');await click(p,B(p,'Зупинити сеанс'));
  // ten rated sessions, put in place as if they had been done
  await p.evaluate(()=>{const [h]=localStorage.getItem('blind').split('\n'),o=h.split(',')[4];const row=c=>`1700000000000,calf,tension,${c==='0'?'S1':'M1'},100,80,5.0,600,2000,1800,6,${c==='0'?2:5}`;localStorage.setItem('blind',[h,...[...o].slice(0,9).map(row)].join('\n'))});
  await p.reload();await p.waitForSelector('.device canvas');await nav(p,'Щоденник');await click(p,B(p,'Сліпе порівняння'));ok('last one',(await p.innerText('.setup h2')).includes('10 із 10'),await p.innerText('.setup h2'));
  await click(p,B(p,'Закінчити достроково'));await click(p,B(p,'Ні, продовжити'));
  await p.evaluate(()=>{const t=localStorage.getItem('blind'),o=t.split('\n')[0].split(',')[4][9];localStorage.setItem('blind',t+`\n1700000000000,calf,tension,${o==='0'?'S1':'M1'},100,80,5.0,600,2000,1800,6,${o==='0'?2:5}`)});
  await p.reload();await p.waitForSelector('.device canvas');await nav(p,'Щоденник');await click(p,B(p,'Сліпе порівняння'));eq('names are out',await p.innerText('.outcome h2'),'S1 допоміг більше');
  await click(p,B(p,'Перенести в щоденник і почати нове'));eq('nothing left',await secret(),null);await click(p,B(p,'Порівняння режимів'));eq('in the diary',await p.locator('.found .log li').count(),10);
  await click(p,B(p,'Сліпе порівняння'));await click(p,B(p,'Почати порівняння'));await click(p,B(p,'Закінчити достроково'));await click(p,B(p,'Так, закінчити'));eq('ended early',await secret(),null);
 });await p.close();}
async function care(){
 const p=await make();await T('care',async()=>{
  await nav(p,'Точки');
  // finger pressure stands beside the complaints that current did not help
  for(const n of ['Коліно, артроз','Поперек']){await click(p,B(p,n));eq(n+' by hand',await p.locator('.hand a').count()>0,true);await click(p,B(p,'← Що турбує?'));}
  await click(p,B(p,'Нудота'));eq('no hand without trials',await p.locator('.hand').count(),0);await click(p,B(p,'← Що турбує?'));
  await click(p,B(p,'Показати всі точки на тілі'));
  const choose=async n=>{const o=p.locator('.filter option').filter({hasText:n});await p.locator('.filter').selectOption(await o.getAttribute('value'));await p.waitForTimeout(150);};
  await choose('Усі точки');const find=async c=>{await p.locator('.seek input').fill(c);await p.waitForTimeout(100);await p.locator('.codes button').getByText(c,{exact:true}).first().click();await p.waitForTimeout(100)};
  const send=p.locator('.row .main'),on=B(p,'Увімкнути режим лікаря'),page=()=>p.innerText('.map');
  // shut places: why, another way, and a finger only where it is safe
  for(const c of ['ST9','GV20','BL1','GB20','CV17','CV14','CV1']){await find(c);ok(c+' says what else',(await page()).includes('Що можна натомість')&&await send.count()===0,'nothing');}
  await find('ST9');ok('carotid is not pressed',(await page()).includes('Пальцем не натискати'),'pressed');ok('ear route',(await page()).includes('вушну раковину'),'none');
  await find('GV20');const way=p.locator('.map .aims button').first(),to=await way.locator('b').innerText();await way.click();await p.waitForTimeout(150);ok('the other way opens',(await p.innerText('.card h2')).startsWith(to+' ')&&await send.count()===1,to);
  // every alternative of every shut point leads to an open one
  const K=await p.evaluate(async KEY=>{const key=eval(KEY),w=()=>new Promise(r=>setTimeout(r)),keys=[],bad=[];const input=document.querySelector('.seek input'),mer=document.querySelector('.meridian');input.value='';input.dispatchEvent(new Event('input',{bubbles:true}));
   for(let m=0;m<14;m++){mer.value=String(m);mer.dispatchEvent(new Event('change',{bubbles:true}));await w();await w();for(const c of [...document.querySelectorAll('.codes button')]){c.click();await w();await w();const n=document.querySelectorAll('.map .aims button').length;for(let i=0;i<n;i++){const a=document.querySelectorAll('.map .aims button')[i],to=a.querySelector('b').innerText;keys.push(key(a));a.click();await w();await w();if(!document.querySelector('.card h2').innerText.startsWith(to+' ')||!document.querySelector('.row .main'))bad.push(c.innerText+'>'+to);c.click();await w();await w();}}}mer.value='';mer.dispatchEvent(new Event('change',{bubbles:true}));await w();return {keys,bad}},'('+KEY+')');
  for(const k of K.keys){seen.set(k,1);hit.add(k);}eq('alternatives open',K.bad.join(),'');ok('many alternatives',K.keys.length>200,K.keys.length);
  // clinician mode: off, asks twice, then opens some places
  await find('BL13');eq('shut before',await send.count(),0);ok('needs answers',await on.isDisabled(),'enabled');
  const own=p.locator('.checks',{hasText:'Я лікар'}).locator('input');await own.nth(0).check();ok('needs both',await on.isDisabled(),'enabled');await own.nth(1).check();await click(p,on);
  const tick=async()=>{for(const l of await p.locator('.checks',{hasText:'Прочитав'}).locator('input').all()){ok('locked before a tick',await send.isDisabled(),'can send');await l.check();}};
  const sent=async ma=>{await click(p,send);await click(p,B(p,'До приладу'));eq('limit '+ma,await p.innerText('.amp small'),'межа '+ma+',0');};
  await find('BL13');ok('risks shown',(await page()).includes('Міжреброві нерви'),'none');await tick();ok('ticks unlock',await send.isEnabled(),'locked');
  await find('BL14');ok('another point asks again',await send.isDisabled(),'can send');ok('the limit of this place',(await page()).includes('Межа струму 10,0 мА'),'other');await tick();await sent(10);
  // the device holds the limit against the knob, and nothing lifts it during a session
  await click(p,B(p,'5 x 5 см'));await click(p,p.locator('.go'));await click(p,B(p,'Дозволити старт'));await p.waitForTimeout(2300);
  for(let i=0;i<26;i++){await B(p,'Повернути ручку праворуч').click();await p.waitForTimeout(20);}await p.waitForTimeout(500);eq('knob stops at the limit',await p.innerText('.amp b'),'10,0');
  const lift=B(p,'Зняти: електроди на руці, нозі чи попереку');ok('not in a session',await lift.isDisabled(),'enabled');await click(p,p.locator('.stop'));
  for(const m of ALL){await click(p,M(p,m));ok('limit stays in '+m,parseFloat((await p.innerText('.amp small')).split(' ')[1].replace(',','.'))<=10,await p.innerText('.amp small'));}
  await click(p,lift);eq('lifted',await lift.count(),0);
  // small and shallow places
  const map=async()=>{await nav(p,'Точки');await click(p,B(p,'Показати всі точки на тілі'));await choose('Усі точки');};
  await map();for(const c of ['HT1','ST30']){await find(c);await tick();await sent(5);await map();}
  await find('LU11');await tick();ok('a finger needs the smallest electrode',await send.isDisabled(),'can send');await click(p,B(p,'круглі 1 см'));ok('fits',await send.isEnabled(),'locked');await click(p,B(p,'5 x 5 см'));ok('too large again',await send.isDisabled(),'can send');
  // an ordinary place lifts the limit
  await find('ST36');await click(p,B(p,'S1: рівний ритм'));await click(p,send);await click(p,B(p,'До приладу'));eq('ordinary place',await p.locator('.stopped',{hasText:'обережного місця'}).count(),0);
  // every point again: which open and which never do
  await map();const mer=p.locator('.meridian');await p.locator('.seek input').fill('');let open=0,shut=0;
  for(let i=0;i<14;i++){await mer.selectOption(String(i));await p.waitForTimeout(100);const [a,b]=await p.evaluate(async()=>{let a=0,b=0;const w=()=>new Promise(r=>setTimeout(r));for(const x of [...document.querySelectorAll('.codes button')]){x.click();await w();await w();document.querySelector('.row .main')?a++:b++;}return [a,b]});open+=a;shut+=b;}
  eq('open to a clinician',open,250);eq('shut to everyone',shut,111);await mer.selectOption('');
  await click(p,B(p,'Вимкнути режим лікаря'));await find('BL13');eq('shut again',await send.count(),0);
  await own.nth(0).check();await own.nth(1).check();await click(p,on);await p.reload();await p.waitForSelector('.device canvas');await map();await find('BL13');eq('a reload forgets it',await send.count(),0);
 });await p.close();}
async function breath(){
 const p=await make({clock:1});p.fake=true;await T('breath',async()=>{
  await nav(p,'Повільне дихання');const left=()=>p.innerText('.left'),word=()=>p.innerText('.lung strong');
  for(const [n,t] of [['1 хв','1:00'],['3 хв','3:00'],['5 хв','5:00'],['10 хв','10:00'],['1 хв','1:00']]){await click(p,B(p,n));eq('minutes '+n,await left(),t);}
  await click(p,B(p,'Почати дихати'));eq('in',await word(),'Вдих');ok('locked while running',await B(p,'5 хв').isDisabled(),'enabled');await p.clock.runFor(4500);eq('out',await word(),'Видих');
  await click(p,B(p,'Зупинити дихання'));eq('reset',await left(),'1:00');await click(p,B(p,'Почати дихати'));await p.clock.runFor(61500);eq('ends by itself',await word(),'Готово');
 });await p.close();}
async function tour(){
 // The guided demo: its buttons here; app/tests/dom/demo.mjs runs it to the end.
 const p=await make();await T('tour',async()=>{
  const at=()=>p.getAttribute('.tour','data-step');
  await click(p,B(p,'Демо: покажи все сам'));ok('tour panel',await p.locator('.tour').count()===1,'no panel');
  await click(p,B(p,'Пауза'));const was=await at();await p.waitForTimeout(2500);eq('tour paused',await at(),was);
  await click(p,B(p,'Далі'));eq('tour next',await at(),String(+was+1));
  await click(p,B(p,'Крок назад'));eq('tour back',await at(),was);
  await click(p,B(p,'Продовжити'));await click(p,B(p,'Вийти з демо'));eq('tour left',await p.locator('.tour').count(),0);
  await nav(p,'Ще');await click(p,B(p,'Демо: застосунок покаже себе сам'));ok('tour from More',await p.locator('.tour').count()===1,'no panel');
  await click(p,B(p,'Вийти з демо'));eq('tour left again',await p.locator('.tour').count(),0);
 });await p.close();}
const groups={care,breath,reading,blind,control,points,base,lab,notes,muscles,ble,tour};
// A third argument runs one group only: node app/tests/buttons.mjs dist points
await Promise.all((process.argv[3]?[process.argv[3]]:Object.keys(groups)).map(g=>groups[g]()));
const un=[...seen.keys()].filter(k=>!hit.has(k));
console.log('PASS',pass,'BAD',bad.length);bad.forEach(x=>console.log(' -',x));console.log('distinct buttons',seen.size,'clicked',hit.size);console.log('not clicked:',un);console.log(R.join('\n'));console.log('log',log.length,(log[0]||'').slice(0,300));await b.close();srv.close();if(bad.length||un.some(k=>!k.endsWith('Скопійовано')&&!k.startsWith('lab / Своє місце')))process.exitCode=1;
