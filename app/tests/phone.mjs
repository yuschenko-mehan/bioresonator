// Walks the built app on a phone-sized touch screen, the way a newcomer would:
// with everything folded, and only by tapping what is on the screen.
//   node app/tests/phone.mjs dist [folder for screenshots]
import { chromium, devices } from 'playwright';
import http from 'http'; import fs from 'fs';
const [root,shots]=process.argv.slice(2);
const types={html:'text/html',js:'text/javascript',css:'text/css',wasm:'application/wasm',woff2:'font/woff2'};
const srv=http.createServer((q,r)=>{const p=root+(q.url==='/'?'/index.html':q.url.split('?')[0]);if(!fs.existsSync(p)){r.writeHead(404);return r.end()}r.writeHead(200,{'content-type':types[p.split('.').pop()]||'text/plain'});r.end(fs.readFileSync(p))}).listen(8127);
const b=await chromium.launch({executablePath:process.env.CHROME,args:['--no-sandbox']});
let pass=0;const bad=[];const ok=(n,c,x)=>{if(c)pass++;else bad.push(n+' => '+x)};
async function walk(width,scheme){
 const {userAgent}=devices['Pixel 7'];
 const c=await b.newContext({userAgent,viewport:{width,height:Math.round(width*2.03)},deviceScaleFactor:1,isMobile:true,hasTouch:true,colorScheme:scheme});
 const p=await c.newPage();p.setDefaultTimeout(5000);p.on('pageerror',e=>bad.push(width+' ERR '+e.message));
 await p.goto('http://localhost:8127/');await p.waitForSelector('.device canvas');await p.waitForTimeout(400);
 const B=t=>p.getByRole('button',{name:t}).first(),tap=async l=>{await l.tap();await p.waitForTimeout(250)};
 const look=async n=>{
  const d=await p.evaluate(()=>{const nav=document.querySelector('nav').getBoundingClientRect();const small=[...document.querySelectorAll('main button,main select,main summary,nav button')].filter(e=>e.checkVisibility()&&!e.closest('.device,.codes')).filter(e=>{const r=e.getBoundingClientRect();return r.height<44||r.width<44}).map(e=>e.innerText||e.className);
   const cut=[...document.querySelectorAll('button,summary')].filter(e=>e.checkVisibility()&&e.scrollWidth>e.clientWidth+1).map(e=>e.innerText);
   return {over:document.documentElement.scrollWidth-innerWidth,long:document.documentElement.scrollHeight/innerHeight,nav:Math.abs(nav.bottom-innerHeight),small,cut}});
  ok(width+' '+n+' fits',d.over<=0,d.over);ok(width+' '+n+' menu at the bottom',d.nav<1,d.nav);ok(width+' '+n+' finger-sized',!d.small.length,d.small);ok(width+' '+n+' not cut',!d.cut.length,d.cut);
  if(shots){console.log(width,n,'screens',d.long.toFixed(1));await p.screenshot({path:`${shots}/${width}-${n}.png`,fullPage:true})}};
 await look('1home');
 await tap(p.locator('.doors').getByRole('button',{name:/Що турбує/}));await look('2needs');
 await tap(B('Поліневропатія ніг'));await look('3need');
 // the page scrolls when the finger starts on the body
 const cv=p.locator('.viewer canvas');await cv.scrollIntoViewIfNeeded();
 const r=await cv.boundingBox(),y=await p.evaluate(()=>scrollY),s=await c.newCDPSession(p);
 const at=(x,y)=>[{x:Math.round(x),y:Math.round(y)}],mx=r.x+r.width/2,my=Math.min(r.y+r.height/2,560);
 await s.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:at(mx,my)});for(let i=1;i<9;i++)await s.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:at(mx,my-i*30)});await s.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await p.waitForTimeout(300);
 ok(width+' scroll over the body',await p.evaluate(()=>scrollY)>y+100,'stuck at '+y);
 const send=p.locator('.row .main');ok(width+' locked before the ticks',await send.isDisabled(),'can send');
 for(const l of await p.locator('.checks label').all())await l.tap();
 ok(width+' ticks unlock',await send.isEnabled(),'locked');await tap(send);await look('4sent');await tap(B('До приладу'));await look('5device');
 const st=()=>p.innerText('.state strong');
 await tap(p.locator('.go'));ok(width+' asks',await st()==='Підтвердіть',await st());await tap(B('Дозволити старт'));await p.waitForTimeout(2200);ok(width+' runs',await st()==='Працює',await st());
 await tap(B('Збільшити струм'));await p.waitForTimeout(400);ok(width+' raises',await p.innerText('.amp b')==='0,5',await p.innerText('.amp b'));await look('6running');
 ok(width+' stop in view',await p.locator('.stop').evaluate(e=>{const r=e.getBoundingClientRect();return r.top>=0&&r.bottom<=innerHeight-60}),'hidden');
 await tap(p.locator('.stop'));ok(width+' stops',await st()==='Готовий',await st());
 await tap(p.locator('nav button').nth(2));await look('7muscles');
 await tap(B("Побачити роботу м'яза"));await look('7read');await tap(B('Почати вимір'));await p.waitForTimeout(5200);await p.locator('#effort').fill('100');await p.waitForTimeout(4300);await look('7effort');ok(width+' effort shown',parseInt(await p.innerText('.effort .big'))>70,await p.innerText('.effort .big'));await tap(B('Закінчити'));
 await tap(p.locator('nav button').nth(4));await look('8more');await tap(B(/Щоденник/));await look('9lab');
 await tap(B('Сліпе порівняння'));await look('9blind');
 // a note on a place of one's own: one tap on the body, some words, save
 await tap(B('Мої точки'));const me=p.locator('.viewer canvas');await me.scrollIntoViewIfNeeded();const m=await me.boundingBox();await p.touchscreen.tap(m.x+m.width*.44,m.y+m.height*.62);await p.waitForTimeout(400);
 ok(width+' own place',(await p.innerText('.place')).startsWith('Своє місце'),await p.innerText('.place'));
 await p.locator('#note').fill('Болить увечері після довгої ходьби');await tap(B('Зберегти замітку'));ok(width+' note saved',(await p.locator('.notes li').count())===2,await p.locator('.notes li').count());await look('9notes');
 await tap(p.locator('nav button').nth(4));await tap(B(/Імпульси/));await tap(B('Показати на прикладі'));ok(width+' example read',(await p.innerText('.read')).includes('100 Гц'),'not read');await look('10base');
 await tap(p.locator('nav button').nth(1));if(await B('← Що турбує?').count())await tap(B('← Що турбує?'));
 await tap(B('Показати всі точки на тілі'));await look('11all');
 // a tap on the whole body brings the point close
 await cv.scrollIntoViewIfNeeded();const q=await cv.boundingBox();await p.touchscreen.tap(q.x+q.width*.5,q.y+q.height*.8);await p.waitForTimeout(300);
 await look('12near');
 await tap(B('← Що турбує?'));ok(width+' back to the list',await p.locator('.list').count()===1,'no list');
 await tap(p.locator('header').getByRole('button',{name:'Eng'}));await look('13eng');
 await c.close();
}
const runs=await Promise.allSettled([walk(412,'light'),walk(360,'dark'),walk(320,'light')]);
runs.forEach(r=>r.status==='rejected'&&bad.push('CRASH '+r.reason.message.split('\n').slice(0,3).join(' ')));
console.log('PHONE PASS',pass,'BAD',bad.length);bad.forEach(x=>console.log(' -',x));
await b.close();srv.close();if(bad.length)process.exitCode=1;
