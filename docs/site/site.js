'use strict';
const $=(s,r=document)=>r.querySelector(s),$$=(s,r=document)=>[...r.querySelectorAll(s)],wait=ms=>new Promise(r=>setTimeout(r,ms));
const still=matchMedia('(prefers-reduced-motion: reduce)').matches||location.search.includes('still');
/* The app's badge: 850 ms plus 40 ms a letter, then a short fade. */
function badge(el,text){clearTimeout(el.t);el.textContent=text;el.classList.toggle('off',text!='Pinned');el.classList.add('on');el.t=setTimeout(()=>el.classList.remove('on'),850+40*text.length)}
async function press(k){k.classList.add('down');await wait(170);k.classList.remove('down')}

/* The big keys pin and unpin the window next to them. */
{const k=$('#bigkeys'),w=$('#target'),b=$('.badge',w);k.onclick=()=>{const on=k.getAttribute('aria-pressed')!='true';press(k);k.setAttribute('aria-pressed',on);w.classList.toggle('pinned',on);w.classList.remove('under');if(b)badge(b,on?'Pinned':'Unpinned');clearTimeout(k.t);if(!on)k.t=setTimeout(()=>w.classList.add('under'),700)}}

/* The warning link opens its answer. */
$('#why').onclick=()=>$('#warning').open=true;
{const f=()=>{if(location.hash=='#warning')$('#warning').open=true};f();addEventListener('hashchange',f)}

const ease='cubic-bezier(.2,.8,.2,1)';
/* Fade the lesson, and click what is behind it. */
{const d=$('#demo'),w=$('#over'),f=$('#fade'),o=$('#faded'),sw=$('#through'),h=$('#hint');let g,p=[0,0];
f.oninput=()=>{document.documentElement.style.setProperty('--o',f.value/100);o.textContent=f.value+'%'};
const set=v=>{sw.setAttribute('aria-checked',v);d.classList.toggle('clicks',v);h.textContent=v?'Tick a box behind the lesson.':'Drag the lesson.'};set(true);sw.onclick=()=>set(sw.getAttribute('aria-checked')!='true');
w.onpointerdown=e=>{if(e.button)return;const a=w.getBoundingClientRect(),q=d.getBoundingClientRect();g=[e.clientX-p[0],e.clientY-p[1],p[0]+q.left-a.left+8,p[0]+q.right-a.right-8,p[1]+q.top-a.top+8,p[1]+q.bottom-a.bottom-8];w.setPointerCapture(e.pointerId);e.preventDefault()};
w.onpointermove=e=>{if(g){p=[Math.max(g[2],Math.min(g[3],e.clientX-g[0])),Math.max(g[4],Math.min(g[5],e.clientY-g[1]))];w.style.translate=p[0]+'px '+p[1]+'px'}};
w.onpointerup=w.onpointercancel=()=>g=null;
let wide=innerWidth;addEventListener('resize',()=>{if(innerWidth!=wide){wide=innerWidth;g=null;p=[0,0];w.style.translate=''}})}

/* Restart: the screen switches off, comes back on, and the pin returns. */
{const st=$('#restart'),c=$('#back'),b=$('.badge',c),d=$('.big',st);let busy;
const off=e=>e.animate([{transform:'none',filter:'none'},{transform:'scale(1,.006)',filter:'brightness(3)',offset:.55},{transform:'scale(.35,.006)',opacity:1,offset:.8},{transform:'scale(0,.006)',opacity:0}],{duration:480,easing:'ease-in',fill:'forwards'});
const open=e=>{e.getAnimations().forEach(a=>a.cancel());e.animate([{opacity:0,transform:'scale(.9) translateY(24px)'},{opacity:1,transform:'scale(1.015)',offset:.7},{opacity:1,transform:'none'}],{duration:480,easing:ease})};
$('#again').onclick=async()=>{if(busy)return;busy=true;c.style.opacity=0;off(d);await wait(900);open(d);await wait(560);c.style.opacity='';c.classList.remove('pinned');open(c);await wait(640);c.classList.add('pinned');badge(b,'Pinned');busy=false}}

const play=document.documentElement.classList.contains('play')&&!still;
/* Calls fn(true) and fn(false) as el enters and leaves the screen. */
const near=(el,fn,m='0px',th=0)=>new IntersectionObserver(e=>fn(e.at(-1).isIntersecting),{rootMargin:m,threshold:th}).observe(el);
const once=(el,fn,m='-12% 0px')=>{let done;near(el,v=>{if(v&&!done){done=1;fn()}},m)};

if(play){
/* Headings rise word by word; the rest drifts in. */
for(const h of $$('main>section h2')){let i=0;const words=h.textContent.split(' ');h.setAttribute('aria-label',h.textContent);h.replaceChildren(...words.flatMap(t=>{const w=document.createElement('span'),n=document.createElement('i');w.className='w';w.style.setProperty('--i',i++);w.ariaHidden='true';n.textContent=t;w.append(n);return i<words.length?[w,' ']:[w]}));h.classList.add('rise');once(h,()=>h.classList.add('in'))}
for(const e of $$('main>section .say>p,main>section .say>.btn,.fig,.app,.table,.faq,.controls')){e.classList.add('drift');once(e,()=>e.classList.add('in'))}

/* The big keys drop in, then press themselves once. */
{const k=$('#bigkeys'),w=$('#target');once(k,async()=>{k.classList.add('in');$$('kbd',k).forEach((e,i)=>e.animate([{opacity:0,transform:`translateY(-140px) rotate(${[-14,8,18][i]}deg)`},{opacity:1,transform:'translateY(8px) scale(1.06,.9)',offset:.62},{transform:'translateY(-7px) scale(.98,1.04)',offset:.8},{opacity:1,transform:'none'}],{duration:640,delay:i*130,fill:'backwards',easing:'cubic-bezier(.4,0,.6,1)'}));
await wait(1150);if(k.getAttribute('aria-pressed')!='true')return;for(const e of $$('kbd',k)){e.animate([{translate:'0 0'},{translate:'0 5px'},{translate:'0 0'}],{duration:260});await wait(110)}w.animate([{scale:1},{scale:1.07,offset:.4},{scale:1}],{duration:420,easing:ease});badge($('.badge',w),'Pinned')},'-20% 0px')}

/* "Pinned" in the app's own ten languages, once through. */
{const t=$('#tongues'),L=['Pinned','\u00c9pingl\u00e9e','Anclada','Fixada','\u0417\u0430\u043a\u0440\u0435\u043f\u043b\u0435\u043d\u043e','\u5df2\u7f6e\u9876','\u092a\u093f\u0928 \u0915\u0940 \u0917\u0908','\u09aa\u09bf\u09a8 \u0995\u09b0\u09be','\u067e\u0646 \u0634\u062f\u06c1','\u0645\u062b\u0628\u0651\u062a\u0629'];
once(t,async()=>{await wait(700);for(const x of [...L.slice(1),L[0]]){const a=t.firstChild,b=document.createElement('i'),w=t.offsetWidth-a.offsetWidth;b.textContent=x;b.style.cssText='position:absolute;visibility:hidden';t.append(b);t.style.width=w+b.offsetWidth+'px';a.animate([{transform:'none'},{transform:'translateY(-110%)'}],{duration:200,easing:'ease-in',fill:'forwards'});await wait(180);a.remove();b.style.cssText='';b.animate([{transform:'translateY(110%)'},{transform:'none'}],{duration:240,easing:ease});await wait(300)}t.style.width=''},'-25% 0px')}

/* Two downloads. One is already done. */
{const r=$('.race'),b=$('[data-to]',r);b.textContent='0 MB';r.classList.add('drift');once(r,()=>{r.parentNode.classList.add('in');r.classList.add('in');const t0=performance.now();requestAnimationFrame(function f(t){const k=Math.max(0,Math.min(1,(t-t0-200)/2600)),e=k<.5?2*k*k:1-(2-2*k)**2/2;b.textContent=Math.round(316*e)+' MB';if(k<1)requestAnimationFrame(f)})},'-20% 0px')}

/* Smooth scrolling, for a mouse wheel only. */
if(matchMedia('(pointer:fine)').matches){const s=document.createElement('script');s.src='site/vendor/lenis.min.js';s.onload=()=>{window.lenis=new Lenis({lerp:.11,anchors:true,autoRaf:true})};document.head.append(s)}

/* The pinned window stays on top of the page itself: it leaves one scene, rides along the edge and lands in the next. */
{const S=['#video','#core','#target','#over','#back','#imp'].map(s=>$(s)),r=document.createElement('div'),box=document.createElement('div');r.id='rider';r.className='pinned';r.inert=true;r.ariaHidden='true';box.className='in';r.append(box);document.body.append(r);
const V=document.createElement('p'),WORDS=['Coming with you.','Excuse me. Coming through.','Still here.','Still on top.'],LONG=[['.app','That\u2019s me in there.'],['#compare','I\u2019m the 6.'],['#questions','Good question.'],['#download','Go on. Click it.']];V.className='voice';let said='';
let leg=-1,A,B,want=false,last=scrollY,tilt=0;const mix=(a,b,t)=>a+(b-a)*t,ss=t=>{t=Math.max(0,Math.min(1,t));return t*t*(3-2*t)};
const clone=e=>{const q=e.cloneNode(true);q.classList.remove('pinned','away','under','tame');q.style.cssText='width:'+e.offsetWidth+'px;height:'+e.offsetHeight+'px';$$('.badge',q).forEach(x=>x.remove());return {q,w:e.offsetWidth,h:e.offsetHeight}};
const clear=()=>{if(leg<0)return;leg=-1;r.classList.remove('on');S.forEach(e=>e.classList.remove('away'));box.replaceChildren()};
const frame=()=>{want=false;const wide=innerWidth>=1200,mid=innerHeight/2;if(!wide)return clear();
const R=S.map(e=>e.getBoundingClientRect()),C=R.map(q=>q.top+q.height/2-mid);let i=-1;for(let k=0;k<5;k++)if(C[k]<=0&&C[k+1]>0)i=k;
if(i<0)return clear();const t=-C[i]/(C[i+1]-C[i]),e=(t-.14)/.72;if(e<=0||e>=1)return clear();
if(i==0)dispatchEvent(new Event('carry'));if(!S[i].classList.contains('pinned')||!S[i+1].classList.contains('pinned'))return clear();
if(leg!=i){clear();leg=i;A=clone(S[i]);B=clone(S[i+1]);box.replaceChildren(A.q,B.q,V);S[i].classList.add('away');S[i+1].classList.add('away');r.classList.add('on')}
const span=(C[i+1]-C[i])*.72,cut=Math.min(.34,300/span),a=ss(e/cut),b=ss((e-1+cut)/cut),g=ss((e-.5)/.16+.5),m=230,mh=112;
const P=R[i],Q=R[i+1],w=mix(mix(P.width,m,a),Q.width,b),h=mix(mix(P.height,mh,a),Q.height,b),x=mix(mix(P.left,innerWidth-m-36,a),Q.left,b),y=mix(mix(P.top,mid-mh/2,a),Q.top,b);
const v=scrollY-last;last=scrollY;tilt+=(Math.max(-9,Math.min(9,v*.16))*(a-b)-tilt)*.18;if(Math.abs(tilt)>.05)ask();
r.style.width=w+'px';r.style.height=h+'px';r.style.transform=`translate(${x}px,${y}px) rotate(${tilt.toFixed(2)}deg)`;
A.q.style.transform=`scale(${w/A.w},${h/A.h})`;B.q.style.transform=`scale(${w/B.w},${h/B.h})`;B.q.style.opacity=g;const talk=Math.min(ss((a-.55)/.35),ss((.45-b)/.35));V.style.opacity=talk;let m_=WORDS[i];if(i==4)for(const [s,x] of LONG)if($(s).getBoundingClientRect().top<innerHeight*.72)m_=x;if(m_!=said){said=m_;V.textContent=m_;if(talk>.5){V.animate([{transform:'translateY(50%)',opacity:0},{transform:'none',opacity:talk}],{duration:260,easing:ease});r.animate([{scale:1},{scale:1.1,offset:.35},{scale:.97,offset:.7},{scale:1}],{duration:420,easing:'ease-out'})}}};
const ask=()=>{if(!want){want=true;requestAnimationFrame(frame)}};addEventListener('scroll',ask,{passive:true});addEventListener('resize',()=>{clear();ask()})}
}

/* A small painter for windows: used by the opening, the tunnel, the hero's backdrop and the footer. */
const TITLES=['Inbox (214)','Untitled','Chat','Another tab','Budget_final_v7','New folder','Music','Updates','Downloads','Calendar','Meeting notes','Settings','Copy of copy','Are you sure?','Untitled 2'];
const rr=(c,x,y,w,h,r)=>{c.beginPath();c.roundRect(x,y,w,h,r)};
/* Draws one window centred on 0,0. k: what is inside. */
const paint=(c,w,h,k,C,title,bar=1)=>{const x=-w/2,y=-h/2,u=Math.min(w,h*1.5)/200;rr(c,x,y,w,h,8);c.fillStyle=C.bg;c.fill();c.lineWidth=1;c.strokeStyle=C.line;c.stroke();const t=bar?26:0;
if(bar){c.strokeStyle=c.fillStyle=C.dim;c.font='500 11px F,"Segoe UI",sans-serif';c.textBaseline='middle';c.fillText(title,x+12,y+14,w-44);c.beginPath();c.moveTo(x+w-20,y+10);c.lineTo(x+w-12,y+18);c.moveTo(x+w-12,y+10);c.lineTo(x+w-20,y+18);c.stroke()}
const l=x+14,T=y+t+12,W=w-28,H=h-t-26;if(H<24)return;c.save();rr(c,x,y,w,h,8);c.clip();c.fillStyle=C.dim;c.strokeStyle=C.dim;c.lineWidth=1.5;const box=(a,b,d,e,r=2)=>{rr(c,a,b,Math.max(1,d),Math.max(1,e),r);c.fill()};
if(k==0)for(let i=0;i*13<H-4;i++)box(l,T+i*13,W*[1,.86,.94,.5,.9,.7,.8][i%7],4);
if(k==1){box(l,T,W,H,4);c.fillStyle=C.bg;c.beginPath();c.arc(l+W*.74,T+H*.3,H*.13,0,7);c.fill();c.beginPath();c.moveTo(l,T+H);c.lineTo(l+W*.34,T+H*.38);c.lineTo(l+W*.56,T+H*.72);c.lineTo(l+W*.7,T+H*.55);c.lineTo(l+W,T+H);c.fill()}
if(k==2){const n=6,g=W/n;for(let i=0;i<n;i++){const v=H*[.35,.6,.45,.85,.7,1][i];box(l+i*g,T+H-v,g*.62,v,2)}}
if(k==3)for(let i=0;i*22<H-10;i++){const m=W*[.55,.4,.62,.3][i%4];box(i%2?l+W-m:l,T+i*22,m,15,7)}
if(k==4)for(let i=0;i*13<H-4;i++){const d=[0,12,24,24,12,0][i%6];box(l+d,T+i*13,W*.18,4);box(l+d+W*.22,T+i*13,W*[.4,.3,.5,.2,.35,.1][i%6],4)}
if(k==5){const a=W/7,b=H/4;for(let i=0;i<28;i++){rr(c,l+(i%7)*a+1,T+(i/7|0)*b+1,a-3,b-3,2);i==16?c.fill():c.stroke()}}
if(k==6){c.beginPath();c.arc(0,T+H*.42,H*.26,0,7);c.stroke();c.beginPath();c.moveTo(-H*.08,T+H*.3);c.lineTo(H*.13,T+H*.42);c.lineTo(-H*.08,T+H*.54);c.fill();box(l,T+H-3,W,2);box(l,T+H-3,W*.4,3)}
c.restore()};
const DARKS=[{bg:'#211F1C',line:'#ffffff3d',dim:'#ffffff47'},{bg:'#2C2925',line:'#ffffff40',dim:'#ffffff52'},{bg:'#F2EFE9',line:'#F2EFE9',dim:'#1b1b1a6b'}];
/* Every kind of window is drawn once, then reused. */
const SPR=new Map(),stamp=(c,w,h,k,t)=>{const id=k+t*7;let v=SPR.get(id);if(!v){v=document.createElement('canvas');v.width=480;v.height=320;const g=v.getContext('2d');g.scale(1.6,1.6);g.translate(150,100);paint(g,298,198,k,DARKS[t],TITLES[id%15]);SPR.set(id,v)}c.drawImage(v,-w/2,-h/2,w,h)};
const css=n=>getComputedStyle(document.documentElement).getPropertyValue(n).trim();
/* Slow machines get a coarser picture, not a slower one. */
let fine=1;const pace=()=>{let a=0,n=0,slow=0;return(t,refit)=>{const d=t-a;a=t;if(d>400||d<=0)return;n++;slow=slow*.8+d*.2;if(n>4&&slow>26&&fine>.45){fine*=.7;n=0;slow=16;refit()}return slow}};
const fit=(cv,w,h,q=1)=>{const d=Math.min(devicePixelRatio||1,1.5)*q;cv.width=w*d;cv.height=h*d;const c=cv.getContext('2d');c.setTransform(d,0,0,d,0,0);return c};
const lerp=(a,b,t)=>a+(b-a)*t,clamp=(v,a=0,b=1)=>Math.max(a,Math.min(b,v)),out=t=>1-(1-t)**3,inn=t=>t*t*t,back=t=>1+2.7*(t-1)**3+1.7*(t-1)**2;
const rnd=s=>{let a=s;return()=>{a=a*16807%2147483647;return(a-1)/2147483646}};

/* ---------- The opening ---------- */
{const root=document.documentElement;if(root.classList.contains('intro')){
const cv=document.createElement('canvas');cv.id='opening';cv.ariaHidden='true';document.body.append(cv);let W=innerWidth,H=innerHeight,c=fit(cv,W,H);const R=rnd(41),N=W<700?44:112,big=Math.min(1,W/1100+.25);
const wins=[...Array(N)].map((_,i)=>{const a=R()*6.283,d=Math.sqrt(R())*.62;return{t:.62+1.2*(i/N)**.62,x:Math.cos(a)*d*W*1.02,y:Math.sin(a)*d*H*1.1,w:(200+R()*210)*big,h:(130+R()*145)*big,r:(R()-.5)*.24,k:i%7,tone:i%6==0?2:i%2,s:.8+R()*.5,sp:(R()-.5)*3}});
wins.slice(-10).forEach((q,i)=>{q.x=(R()-.5)*W*.22;q.y=(R()-.5)*H*.2});
const CW=Math.min(420,W*.78),CH=CW*.6;let t0,stop=false,done=false,baked=0,g2;const bk=document.createElement('canvas');const KEYS=['Win','Ctrl','T'];
const end=()=>{if(done)return;done=true;for(const e of EV)removeEventListener(e,skip,true);cv.remove();root.classList.remove('intro','landed');dispatchEvent(new Event('introdone'))};
const skip=()=>{if(!stop&&now()<2.75){t0-=(2.75-now())*1000;stop=true}};const EV=['pointerdown','wheel','keydown','touchstart'];for(const e of EV)addEventListener(e,skip,{capture:true,passive:true});
const now=()=>(performance.now()-t0)/1000;
const core=(x,y,w,h,s,draw,label)=>{c.save();c.translate(x,y);c.scale(s,s);rr(c,-w/2,-h/2,w,h,8);c.globalAlpha=clamp(draw*2-1);c.fillStyle='#171615';c.fill();c.globalAlpha=1;c.lineWidth=2.5/s;c.strokeStyle='#C49464';const L=2*(w+h);c.setLineDash([L*draw,L]);c.stroke();c.setLineDash([]);if(label>0){c.globalAlpha=label;c.fillStyle='#F2EFE9';c.font=`500 ${w*.115}px F,"Segoe UI",sans-serif`;c.textAlign='center';c.textBaseline='middle';c.letterSpacing='-1px';c.fillText('This one.',0,w*.02);c.letterSpacing='0px';c.textAlign='left'}c.restore()};
const tick=pace(),frame=()=>{if(done)return;t0??=performance.now();const t=now();if(tick(performance.now(),()=>{c=fit(cv,W,H,fine)})>75&&t<2.2)skip();c.setTransform(cv.width/W,0,0,cv.width/W,0,0);c.fillStyle='#0F0E0D';c.fillRect(0,0,W,H);c.save();
const hit=2.32,sh=t>hit&&t<hit+.3?(1-(t-hit)/.3)*14:0;c.translate(W/2+Math.sin(t*90)*sh,H/2+Math.cos(t*77)*sh);
if(t<hit)core(0,0,CW,CH,.9+.1*out(clamp(t/.6)),out(clamp(t/.55)),clamp((t-.3)/.25));
if(t<hit&&baked)c.drawImage(bk,-W/2,-H/2,W,H);for(let n=t<hit?baked:0;n<wins.length;n++){const q=wins[n];if(t<q.t)break;const a=clamp((t-q.t)/.24);c.save();if(t<hit){const z=lerp(1.9,q.s,out(a));c.translate(q.x*lerp(1.5,1,out(a)),q.y*lerp(1.5,1,out(a)));c.rotate(q.r+(1-a)*.4*Math.sign(q.r));c.scale(z,z);c.globalAlpha=clamp(a*5)}
else{const b=t-hit,l=Math.hypot(q.x,q.y)+60,e=out(clamp(b/.95));c.translate(q.x+q.x/l*e*W*1.15,q.y+q.y/l*e*W*1.15);c.rotate(q.r+b*q.sp);const z=q.s*(1+e*1.6);c.scale(z,z);if(b>.95||Math.abs(q.x+q.x/l*e*W*1.15)>W*.5+q.w*z||Math.abs(q.y+q.y/l*e*W*1.15)>H*.5+q.w*z){c.restore();continue}}
stamp(c,q.w,q.h,q.k,q.tone);c.restore()}
if(t<hit)while(baked<wins.length&&t>wins[baked].t+.24){const q=wins[baked++];if(!g2)g2=fit(bk,W,H);g2.save();g2.translate(W/2+q.x,H/2+q.y);g2.rotate(q.r);g2.scale(q.s,q.s);stamp(g2,q.w,q.h,q.k,q.tone);g2.restore()}
/* The keys come down, one, two, three. */
KEYS.forEach((k,i)=>{const a=(t-1.78-i*.15)/.13;if(a<=0||t>hit+.12)return;const s=lerp(2.4,1,out(clamp(a))),K=W<700?74:104;c.save();c.translate((i-1)*(K+14),0);c.scale(s,s);c.globalAlpha=clamp(a)*(t>hit?1-(t-hit)/.12:1);rr(c,-K/2,-K/2,K,K,16);c.fillStyle='#F2EFE9';c.shadowColor='#000c';c.shadowBlur=40;c.fill();c.shadowBlur=0;c.fillStyle='#171615';c.font=`500 ${K*.26}px F,"Segoe UI",sans-serif`;c.textAlign='center';c.textBaseline='middle';c.fillText(k,0,1);c.restore()});c.restore();
if(t>=hit){const p=clamp((t-hit)/.34),g=clamp((t-2.78)/.62),e=g<.5?4*g**3:1-(-2*g+2)**3/2,v=$('#video').getBoundingClientRect(),x=lerp(W/2,v.left+v.width/2,e),y=lerp(H/2,v.top+v.height/2,e),w=lerp(CW,v.width,e),h=lerp(CH,v.height,e),s=lerp(.6,1,back(p));
/* A ring of force, then the page opens from the window outward. */
const b=clamp((t-hit)/.6);if(b<1){c.beginPath();c.arc(W/2,H/2,out(b)*W*.75,0,7);c.lineWidth=(1-b)*5;c.strokeStyle=`rgba(196,148,100,${1-b})`;c.stroke()}
if(g>0){const o=e*Math.max(W,H)*1.15;c.globalCompositeOperation='destination-out';rr(c,x-w/2-o,y-h/2-o,w+o*2,h+o*2,8+o*.12);c.fill();c.globalCompositeOperation='source-over'}
if(g>.72)root.classList.add('landed');c.globalAlpha=1-clamp((g-.8)/.2);core(x,y,w,h,s*(1+Math.sin(g*3.14)*.05),1,1-clamp((g-.35)/.3));c.globalAlpha=1}
if(t>3.42)return end();requestAnimationFrame(frame)};
const go=()=>requestAnimationFrame(frame);Promise.race([document.fonts.load('500 20px F'),wait(400)]).then(go);setTimeout(end,6500)}}

/* ---------- Behind the hero: windows blown to the far wall, leaning away from the pointer ---------- */
if(play){const h=$('#hero'),cv=document.createElement('canvas');cv.className='far';cv.ariaHidden='true';h.prepend(cv);let W,H,c,run=false,mx=0,my=0,x=0,y=0,z=0,on=true,born=0;const R=rnd(7),L=[...Array(26)].map((_,i)=>{const a=i/26*6.283+R()*.2,d=.62+R()*.5;return{a:Math.cos(a)*d,b:Math.sin(a)*d*.95,z:.45+R()*.75,w:150+R()*110,h:96+R()*80,r:(R()-.5)*.5,k:i%7,n:TITLES[i%15]}}).sort((a,b)=>a.z-b.z);
const size=()=>{W=h.clientWidth;H=h.clientHeight;c=fit(cv,W,H);ask()},draw=()=>{const C={bg:css('--bg'),line:css('--line'),dim:css('--line')};c.clearRect(0,0,W,H);const g=out(clamp((performance.now()-born)/900));for(const q of L){const s=q.z*(1+z*2.4*q.z),k=(.55+.45*g)*(1+z*1.7*q.z);c.save();c.translate(W/2+q.a*W*.56*k-x*70*q.z,H*.46+q.b*H*.56*k-y*46*q.z);c.rotate(q.r+x*.05*q.z);c.scale(s,s);c.globalAlpha=g*clamp(1.1-z*1.3);paint(c,q.w,q.h,q.k,C,q.n);c.restore()}};
const step=()=>{const tz=clamp(scrollY/H);x+=(mx-x)*.07;y+=(my-y)*.07;z+=(tz-z)*.18;draw();if(on&&(Math.abs(mx-x)+Math.abs(my-y)+Math.abs(tz-z)>.002||performance.now()-born<950))requestAnimationFrame(step);else run=false},ask=()=>{if(!run&&born){run=true;requestAnimationFrame(step)}};
const start=()=>{born=performance.now();ask()};if(matchMedia('(pointer:fine)').matches)addEventListener('pointermove',e=>{mx=e.clientX/innerWidth*2-1;my=e.clientY/innerHeight*2-1;if(on)ask()},{passive:true});addEventListener('scroll',()=>on&&ask(),{passive:true});addEventListener('resize',size);addEventListener('themechange',()=>ask());near(h,v=>{on=v;if(v)ask()});size();
document.documentElement.classList.contains('intro')?addEventListener('introdone',start,{once:true}):start()}

/* ---------- The tunnel: everything rushes past, one window does not ---------- */
if(play){const T=$('#tunnel'),cv=$('canvas',T),core=$('#core'),say=$('#line2'),num=$('#opened');let W,H,c,on=false,run=false,p=0,q=0,cur=-1;const R=rnd(97),N=innerWidth<700?46:84,D=9,LINES=['Things pop up.','Things get in the way.','Things never stop.','This one stays.'];
const L=[...Array(N)].map((_,i)=>{const a=i*2.399+R()*.5,d=.34+R()*.62;return{a:Math.cos(a)*d,b:Math.sin(a)*d,z:R()*D,w:200+R()*150,h:130+R()*110,r:(R()-.5)*.5,sp:(R()-.5)*1.2,k:i%7,t:i%5==0?2:i%2}});
const size=()=>{W=T.clientWidth;H=cv.parentNode.clientHeight;c=fit(cv,W,H,fine);ask()};
const tick=pace(),draw=()=>{c.fillStyle='#0F0E0D';c.fillRect(0,0,W,H);const trip=(p<.8?p:.8+(p-.8)*.5)*26,gone=clamp((p-.8)/.16);
c.strokeStyle='#ffffff14';c.lineWidth=1;for(let i=0;i<9;i++){const z=((i-trip)%9+9)%9+.12,s=1/z;c.globalAlpha=clamp(1.2-z/8)*(1-gone);c.strokeRect(W/2-W*.62*s,H/2-H*.62*s,W*1.24*s,H*1.24*s)}
const V=L.map(o=>({o,z:((o.z-trip*(1+gone*0))%D+D)%D+.16})).sort((a,b)=>b.z-a.z);
for(const {o,z} of V){const s=1/z,f=clamp(1.25-z/D)*clamp((z-.16)*7)*(1-gone);if(f<=.01)continue;const X=o.a*W*.62*s,Y=o.b*H*.72*s;if(Math.abs(X)>W*1.1||Math.abs(Y)>H*1.2)continue;c.save();c.translate(W/2+X*(1+gone*1.5),H/2+Y*(1+gone*1.5));c.rotate(o.r+o.sp*(1-z/D));c.scale(s*.92,s*.92);c.globalAlpha=f;stamp(c,o.w,o.h,o.k,o.t);c.restore()}c.globalAlpha=1;
num.textContent=(7+Math.round(p<.8?p/.8*207:207))+' windows open';const n=p<.26?0:p<.52?1:p<.8?2:3;if(n!=cur){const first=cur<0;cur=n;say.textContent=LINES[n];if(!first){say.animate([{transform:'translateY(60%)',opacity:0},{transform:'none',opacity:1}],{duration:340,easing:ease});core.animate([{scale:1},{scale:n==3?1.12:1.04,offset:.4},{scale:1}],{duration:n==3?620:300,easing:ease})}}};
const step=()=>{const r=T.getBoundingClientRect();q=clamp(-r.top/(r.height-innerHeight));p+=(q-p)*.16;tick(performance.now(),()=>{c=fit(cv,W,H,fine)});draw();if(on&&Math.abs(q-p)>.0004)requestAnimationFrame(step);else run=false},ask=()=>{if(on&&!run){run=true;requestAnimationFrame(step)}};
near(T,v=>{on=v;ask()},'30% 0px');addEventListener('scroll',ask,{passive:true});addEventListener('resize',size);size()}

/* The footer: letters and windows to throw about, and one window that will not go under. */
{const y=$('#yard'),pile=$('#pile'),w=$('#imp'),x=$('#shut'),q=$('#quip'),f=$('#free'),tidy=$('#tidy'),SAY=['Try to close me.','Nope.','I\u2019m pinned. Remember?','Too slow.','Fine. You know the keys.'],SPOT=[[0,0],[-.85,.35],[.9,-.5],[-.5,-.8],[0,0]];
let n=0,at=[0,0],busy=false,M,E,walls=[],items=[],imp=null,run=false,hold=null,seen=false,queue=0,pull=null,neat=0,plan=null;
const T=v=>`translate(${v[0]}px,${v[1]}px)`,small=()=>y.clientWidth<700;
const place=p=>{const a=(y.clientWidth-w.offsetWidth)/2-16,b=Math.min(y.clientHeight*.16,w.offsetTop-20),to=[Math.round(p[0]*Math.min(a,460)),Math.round(p[1]*b)],mid=[(at[0]+to[0])/2,Math.min(at[1],to[1])-36];
if(play)w.animate([{transform:T(at)},{transform:T(mid)+` rotate(${to[0]>at[0]?7:-7}deg)`},{transform:T(to)}],{duration:420,easing:'ease-in-out'}).finished.then(()=>busy=false);else busy=false;at=to;w.style.transform=T(to)};
const up=o=>M.Sleeping.set(o.body,false),all=()=>imp?[...items,imp]:items;
const jolt=k=>{for(const o of all()){up(o);M.Body.setVelocity(o.body,{x:o.body.velocity.x+(Math.random()-.5)*k,y:o.body.velocity.y-Math.random()*k})}wake()};
const dodge=()=>{if(busy||n>=4||imp)return;busy=true;n++;q.textContent=SAY[n];w.classList.toggle('tame',n==4);place(SPOT[n]);if(M&&!neat)jolt(5)};
x.onpointerenter=e=>{if(e.pointerType=='mouse')dodge()};x.onclick=()=>n<4?dodge():press(f);
/* Physics, loaded only when the footer is close. */
const size=()=>{const W=y.clientWidth,H=y.clientHeight,o={isStatic:true,friction:.8};M.Composite.remove(E.world,walls);walls=[M.Bodies.rectangle(W/2,H+60,W*3,120,o),M.Bodies.rectangle(-60,H/2-900,120,H*8,o),M.Bodies.rectangle(W+60,H/2-900,120,H*8,o)];M.Composite.add(E.world,walls)};
let c=0;const join=(o)=>{M.Composite.add(E.world,o.body);items.push(o);grab(o.e,o);draw(o)};
const add=(px,py)=>{const s=small()?.62:1,W=Math.round((150+Math.random()*120)*s),H=Math.round((104+Math.random()*70)*s),e=document.createElement('div'),v=document.createElement('canvas');e.className='pane';e.style.cssText=`width:${W}px;height:${H}px`;const o={e,v,w:W,h:H,k:c%7,t:c%4==0,n:TITLES[c++%15]};skin(o);const b=document.createElement('b');e.append(v,b);pile.append(e);
o.body=M.Bodies.rectangle(px,py,W,H,{angle:(Math.random()-.5)*.9,restitution:.28,friction:.45,frictionAir:.012,density:.001,chamfer:{radius:6}});M.Body.setAngularVelocity(o.body,(Math.random()-.5)*.08);join(o);
b.onclick=()=>{drop(o);e.animate([{scale:1,opacity:1},{scale:1.08,opacity:1,offset:.3},{scale:0,opacity:0}],{duration:260}).finished.then(()=>e.remove());if(neat)lay();wake()};
const panes=items.filter(z=>!z.L);if(panes.length>26){drop(panes[0]);panes[0].e.remove()}};
const skin=o=>{const k=o.t?{bg:css('--ink'),line:css('--ink'),dim:document.documentElement.dataset.theme=='dark'?'#17161580':'#ffffff80'}:{bg:css('--win'),line:css('--edge'),dim:css('--edge')},g=fit(o.v,o.w,o.h);o.v.style.cssText=`width:${o.w}px;height:${o.h}px`;g.translate(o.w/2,o.h/2);paint(g,o.w-1,o.h-1,o.k,k,o.n)};
/* P, i, n, I, t: heavy things. */
const letters=()=>{const F=small()?y.clientWidth*.3:Math.min(300,y.clientWidth*.19),g=document.createElement('canvas').getContext('2d');g.font=`600 ${F}px F`;let X=y.clientWidth/2-g.measureText('PinIt').width/2-F*.1;[...'PinIt'].forEach((l,i)=>{const m=g.measureText(l),W=Math.ceil(m.actualBoundingBoxRight+m.actualBoundingBoxLeft)+4,H=Math.ceil(m.actualBoundingBoxAscent+m.actualBoundingBoxDescent)+4,e=document.createElement('div'),v=document.createElement('canvas');e.className='pane glyph';e.style.cssText=`width:${W}px;height:${H}px`;e.append(v);pile.append(e);
const o={e,v,w:W,h:H,L:l,i,F,ox:m.actualBoundingBoxLeft+2,oy:m.actualBoundingBoxAscent+2};o.ink=()=>{const k=fit(v,W,H);v.style.cssText=`width:${W}px;height:${H}px`;k.font=`600 ${F}px F`;k.fillStyle=css('--ink');k.fillText(l,o.ox,o.oy)};o.ink();o.body=M.Bodies.rectangle(X+W/2,-H-i*30-innerHeight*.3,W,H,{restitution:.12,friction:.7,density:.004,angle:(i%2?-1:1)*.05,chamfer:{radius:4}});X+=W+F*.09;o.wait=i*170;e.style.visibility='hidden';setTimeout(()=>{e.style.visibility='';join(o);M.Body.setVelocity(o.body,{x:0,y:18});wake()},o.wait)})};
const drop=o=>{M.Composite.remove(E.world,o.body);items=items.filter(z=>z!=o);items.forEach(up)};
const draw=o=>{const b=o.body,p=b.position;o.e.style.transform=`translate(${p.x-(o.imp?o.cx:o.w/2)}px,${p.y-(o.imp?o.cy:o.h/2)}px) rotate(${b.angle}rad)`};
const pt=e=>{const r=y.getBoundingClientRect();return{x:e.clientX-r.left,y:e.clientY-r.top}};
const grab=(e,o)=>{e.addEventListener('pointerdown',v=>{if(v.button||v.target.closest('b,button')||!o.body)return;v.stopPropagation();if(neat)mess(0);const p=pt(v),b=o.body;up(o);hold={o,c:M.Constraint.create({pointA:p,bodyB:b,pointB:M.Vector.sub(p,b.position),stiffness:.12,damping:.12,length:0}),from:p};M.Composite.add(E.world,hold.c);e.classList.add('held');e.setPointerCapture(v.pointerId);v.preventDefault();wake()});
e.addEventListener('pointermove',v=>{if(hold&&hold.o==o){hold.c.pointA=pt(v);up(o);wake()}});
const let_=v=>{if(!hold||hold.o!=o)return;const p=pt(v),tap=Math.hypot(p.x-hold.from.x,p.y-hold.from.y)<4;M.Composite.remove(E.world,hold.c);hold=null;e.classList.remove('held');if(tap){M.Body.setVelocity(o.body,{x:(Math.random()-.5)*10,y:-13});M.Body.setAngularVelocity(o.body,(Math.random()-.5)*.25)}wake()};e.addEventListener('pointerup',let_);e.addEventListener('pointercancel',let_)};
/* Hold the empty space: everything swirls in. Let go: everything flies. */
y.addEventListener('pointerdown',v=>{if(!M||!play||v.button||v.target.closest('#imp:not(.loose),button,a'))return;if(neat)mess(0);pull={p:pt(v),t:performance.now()};$('.tip').style.opacity=0;E.gravity.y=0;y.classList.add('pull');y.setPointerCapture(v.pointerId);all().forEach(up);wake()});
y.addEventListener('pointermove',v=>{if(pull)pull.p=pt(v)});
const burst=()=>{if(!pull)return;const p=pull.p,s=clamp((performance.now()-pull.t)/1200,.25,1);pull=null;E.gravity.y=1.1;y.classList.remove('pull');for(const o of all()){const b=o.body,dx=b.position.x-p.x,dy=b.position.y-p.y,d=Math.hypot(dx,dy)||1,k=(o.L?20:30)*s;up(o);M.Body.setVelocity(b,{x:dx/d*k,y:dy/d*k-8*s});M.Body.setAngularVelocity(b,(Math.random()-.5)*.5*s)}ring(p,s);wake()};
y.addEventListener('pointerup',burst);y.addEventListener('pointercancel',burst);y.addEventListener('contextmenu',e=>pull&&e.preventDefault());
const ring=(p,s)=>{const r=document.createElement('i');r.className='ring';r.style.cssText=`left:${p.x}px;top:${p.y}px`;y.append(r);r.animate([{transform:'scale(0)',opacity:1},{transform:`scale(${6*s+2})`,opacity:0}],{duration:700,easing:'cubic-bezier(.1,.7,.2,1)'}).finished.then(()=>r.remove())};
let prev=0;const wake=()=>{if(M&&!run&&seen&&play){run=true;prev=performance.now();requestAnimationFrame(step)}};
const step=t=>{const d=Math.min(33,Math.max(8,t-prev));prev=t;let live=!!hold||queue>0||!!pull;
if(neat){neat=Math.min(1,neat+d/900);const e=1-(1-neat)**4;for(const o of items){const g=plan.get(o);if(!g)continue;M.Body.setPosition(o.body,{x:lerp(g.x0,g.x,e),y:lerp(g.y0,g.y,e)});M.Body.setAngle(o.body,g.a*(1-e));draw(o)}if(neat<1&&seen)requestAnimationFrame(step);else run=false;return}
if(pull)for(const o of all()){const b=o.body,dx=pull.p.x-b.position.x,dy=pull.p.y-b.position.y,r=Math.hypot(dx,dy)||1,want=o.L?150:230,k=(r-want)/r*.055;M.Body.setVelocity(b,{x:b.velocity.x*.86+dx*k-dy/r*2.1,y:b.velocity.y*.86+dy*k+dx/r*2.1})}
M.Engine.update(E,d/2);M.Engine.update(E,d/2);for(const o of all()){if(!o.body.isSleeping)live=true;if(o.body.speed>45)M.Body.setSpeed(o.body,45);draw(o)}
if(live&&seen)requestAnimationFrame(step);else run=false};
/* Tidy up: the letters spell the name, the windows tile. */
const lay=()=>{plan=new Map();const W=y.clientWidth,H=y.clientHeight,G=items.filter(o=>o.L).sort((a,b)=>a.i-b.i),P=items.filter(o=>!o.L),set=(o,X,Y)=>plan.set(o,{x0:o.body.position.x,y0:o.body.position.y,a:o.body.angle%6.283,x:X,y:Y});
const gap=(small()?8:14),rows=[],max=Math.min(W-32,1240);P.sort((a,b)=>b.h-a.h);let cur=[],cwid=0;for(const o of P){if(cur.length&&cwid+gap+o.w>max){rows.push(cur);cur=[];cwid=0}cwid+=(cur.length?gap:0)+o.w;cur.push(o)}if(cur.length)rows.push(cur);let Y=H-gap;for(const r of rows){const h=r[0].h,tw=r.reduce((s,o)=>s+o.w+gap,-gap);let X=(W-tw)/2;for(const o of r){set(o,X+o.w/2,Y-h/2);X+=o.w+gap}Y-=h+gap}
const F=G[0]?.F||0,tw=G.reduce((s,o)=>s+o.w+F*.07,-F*.07);let X=(W-tw)/2;for(const o of G){set(o,X+o.w/2,Math.max(F*.74+36,Y-gap*1.5)-o.h/2);X+=o.w+F*.07}neat=.0001;wake()};
const mess=k=>{neat=0;plan=null;tidy.textContent='Tidy up';y.classList.remove('neat');items.forEach(o=>{up(o);M.Body.setVelocity(o.body,{x:(Math.random()-.5)*k,y:-Math.random()*k});M.Body.setAngularVelocity(o.body,(Math.random()-.5)*k*.012)});wake()};
tidy.onclick=()=>first().then(()=>{if(neat)return mess(34);if(!items.length)return;if(imp)$('#recall').click();tidy.textContent='Make a mess';y.classList.add('neat');lay()});
const rain=async k=>{if(neat)mess(6);queue+=k;wake();while(k--){add(y.clientWidth*(.1+Math.random()*.8),-innerHeight*.95-Math.random()*80);queue--;wake();await wait(120)}};
const load=()=>new Promise((ok,no)=>{const s=document.createElement('script');s.src='site/vendor/matter.min.js';s.onload=ok;s.onerror=no;document.head.append(s)}).then(()=>{M=Matter;E=M.Engine.create({enableSleeping:true,gravity:{y:1.1}});size()});
let ready;const first=()=>ready??=load();
if(play){once(y,first,'900px 0px');let rained;near(y,v=>{seen=v;if(v)first().then(()=>{if(!rained){rained=1;rain(small()?7:13);setTimeout(letters,1500)}wake()})},'0px',.25);
$('#more').onclick=()=>first().then(()=>rain(4));addEventListener('themechange',()=>items.forEach(o=>o.L?o.ink():skin(o)))}
/* Unpinned, it falls into the pile like any other window. */
const release=async()=>{if(busy||imp||!w.classList.contains('pinned'))return;busy=true;if(neat)mess(6);press(f);w.classList.remove('pinned');q.textContent='Oh. Free!';await wait(play?620:0);w.classList.remove('tame');
if(play){await first();const cx=w.offsetLeft+w.offsetWidth/2,cy=w.offsetTop+w.offsetHeight/2,body=M.Bodies.rectangle(cx+at[0],cy+at[1],w.offsetWidth,w.offsetHeight,{restitution:.3,friction:.45,chamfer:{radius:6}});M.Body.setAngularVelocity(body,.05);M.Body.setVelocity(body,{x:1.5,y:-7});M.Composite.add(E.world,body);imp={e:w,body,imp:1,w:w.offsetWidth,h:w.offsetHeight,cx,cy};w.classList.add('loose');q.textContent='Wheee.';x.tabIndex=-1;wake()}else w.hidden=true;
y.classList.add('empty');busy=false;$('#recall').focus({preventScroll:true})};
f.onclick=release;grab(w,{get body(){return imp&&imp.body},e:w});
$('#recall').onclick=()=>{const from=w.style.transform;if(imp){M.Composite.remove(E.world,imp.body);items.forEach(up);imp=null}n=0;at=[0,0];w.hidden=false;x.tabIndex=0;y.classList.remove('empty');w.classList.remove('loose','tame');w.classList.add('pinned');q.textContent='Missed me?';w.style.transform='';x.focus({preventScroll:true});if(play)w.animate([{transform:from},{transform:'translateY(-14px) scale(1.04)',offset:.75},{transform:'none'}],{duration:620,easing:ease});wake()};
document.addEventListener('keydown',e=>{if(e.key.toLowerCase()!='t'||e.repeat||e.altKey||e.ctrlKey!=e.metaKey||n<4||imp||w.hidden||e.target.closest('input,#code'))return;const r=y.getBoundingClientRect();if(r.top<innerHeight&&r.bottom>0){e.preventDefault();release()}});
let wide=innerWidth;addEventListener('resize',()=>{if(innerWidth==wide)return;wide=innerWidth;if(!imp){at=[0,0];w.style.transform=''}if(M){size();for(const o of all()){up(o);const p=o.body.position;if(p.x>y.clientWidth-20)M.Body.setPosition(o.body,{x:Math.max(60,y.clientWidth-90),y:p.y})}neat?lay():wake()}})}
