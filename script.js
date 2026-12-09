// ===== helpers =====
const $ = s => document.querySelector(s);
const rnd = (min, n) => min + Math.floor(Math.random() * n); // min .. min+n-1 (like nextInt(n) + min)
const sleep = ms => new Promise(r => setTimeout(r, ms));
const ATK = ['Quick Strike', 'Power Strike', 'Ultimate Move'];

// ===== game data (same numbers as the Java game) =====
const F = { // h/s/d = [min, bonus] for health, strength, dexterity
  cap:    {n:'Captain America', q:'I can do this all day.', h:[80,200], s:[75,100], d:[50,50],  t:'Balanced super-soldier'},
  hulk:   {n:'Hulk', q:'HULK SMASH!', h:[80,200], s:[75,150], d:[50,100], t:'Huge strength, but slow'},
  spider: {n:'Spider-Man', q:'With great power comes great responsibility.', h:[80,100], s:[75,100], d:[200,100], t:'Fast and agile'},
  skull:  {n:'Red Skull', q:'Hail Hydra!', h:[80,200], s:[75,100], d:[50,50]},
  thanos: {n:'Thanos', q:'I am inevitable.', h:[80,200], s:[75,150], d:[50,100]},
  loki:   {n:'Loki', q:'I am burdened with glorious purpose.', h:[80,100], s:[75,100], d:[200,100]}
};
const W = {
  shield: {n:'Vibranium Shield',  dmg:50,  dex:10, hc:50, roll:100, sd:12, rb:5,  t:'Light: easy to land'},
  gaunt:  {n:'Repulsor Gauntlet', dmg:75,  dex:15, hc:54, roll:97,  sd:10, rb:15, t:'Balanced'},
  mjol:   {n:'Mjolnir',           dmg:140, dex:25, hc:59, roll:94,  sd:8,  rb:20, t:'Heavy: huge damage'}
};
const A = {
  nano:  {n:'Nano Suit',         p:50,  dex:10, t:'Light protection'},
  weave: {n:'Vibranium Weave',   p:75,  dex:20, t:'Medium protection', crit:50},
  bust:  {n:'Hulkbuster Armour', p:100, dex:30, t:'Heavy protection', crit:75}
};
const HEROES = ['cap','hulk','spider'], VILLAINS = ['skull','thanos','loki'];

// ===== artwork (inline SVG) =====
const WSVG = {
  shield:'<circle r="24" fill="#c1121f" stroke="#fff"/><circle r="18" fill="#fff"/><circle r="13" fill="#c1121f"/><circle r="8.5" fill="#1d4ed8"/><path d="M0-6 2-1.5 7-1.5 3 1.5 4.5 6.5 0 3.5-4.5 6.5-3 1.5-7-1.5-2-1.5z" fill="#fff"/>',
  gaunt:'<rect x="-15" y="-18" width="30" height="34" rx="9" fill="#d4a017" stroke="#7c5a00" stroke-width="2"/><rect x="-15" y="-26" width="8" height="12" rx="4" fill="#b8860b"/><rect x="-3" y="-28" width="8" height="12" rx="4" fill="#b8860b"/><circle cy="0" r="9" fill="#67e8f9" stroke="#fff"/><circle r="4" fill="#fff"/>',
  mjol:'<rect x="-3.5" y="-2" width="7" height="42" rx="2" fill="#7c4a1d"/><rect x="-24" y="-24" width="48" height="26" rx="5" fill="#9ca3af" stroke="#4b5563" stroke-width="2"/><path d="M-24-16H24M-24-8H24" stroke="#6b7280"/><rect x="-3.5" y="30" width="7" height="6" fill="#d4a017"/>'
};
const ASVG = { // drawn over the torso (x 42-98, y 62-135)
  nano:'<path d="M46 80H94M48 100H92M50 120H90M70 64V134" stroke="#67e8f9" stroke-width="2.5" fill="none"/><circle cx="70" cy="96" r="6" fill="#67e8f9" stroke="#fff"/>',
  weave:'<path d="M42 62Q70 52 98 62L92 135H48Z" fill="#1f2937" stroke="#d4a017" stroke-width="3"/><path d="M56 78l14-8 14 8v16l-14 8-14-8zM56 108l14 8 14-8" fill="none" stroke="#d4a017" stroke-width="3"/><circle cx="70" cy="86" r="4" fill="#d4a017"/>',
  bust:'<path d="M38 62Q70 50 102 62L96 135H44Z" fill="#c1121f" stroke="#ffd23f" stroke-width="3"/><circle cx="70" cy="92" r="11" fill="#67e8f9" stroke="#ffd23f" stroke-width="3"/><circle cx="70" cy="92" r="5" fill="#fff"/><circle cx="36" cy="68" r="15" fill="#c1121f" stroke="#ffd23f" stroke-width="3"/><circle cx="104" cy="68" r="15" fill="#c1121f" stroke="#ffd23f" stroke-width="3"/><path d="M50 122H90" stroke="#ffd23f" stroke-width="4"/>'
};
const eyes = '<circle cx="63" cy="40" r="2.5" fill="#111"/><circle cx="77" cy="40" r="2.5" fill="#111"/>';
const D = { // skin, torso, legs, boots, scale, head extras, chest extras
  cap:{sk:'#f1c8a0',su:'#1d4ed8',lg:'#1e3a8a',bt:'#7f1d1d',sc:1,
    hd:'<path d="M50 40A20 20 0 0 1 90 40Q70 28 50 40Z" fill="#1d4ed8"/><text x="70" y="36" font-size="9" font-weight="900" fill="#fff" text-anchor="middle">A</text>'+eyes+'<path d="M63 50Q70 54 77 50" stroke="#7f1d1d" fill="none"/>',
    ch:'<path d="M48 118H92L90 135H50Z" fill="#fff"/><path d="M52 124H88M52 130H88" stroke="#e23a3a" stroke-width="3"/><text x="70" y="96" font-size="30" fill="#fff" text-anchor="middle">★</text>'},
  hulk:{sk:'#3fa34d',su:'#3fa34d',lg:'#6d28d9',bt:'#3fa34d',sc:1.12,
    hd:'<path d="M50 36Q70 14 90 36Q70 26 50 36Z" fill="#111"/><path d="M58 38l8 3M82 38l-8 3" stroke="#111" stroke-width="3"/>'+eyes.replace(/#111/g,'#fff')+'<path d="M61 52H79" stroke="#14532d" stroke-width="3"/>',
    ch:'<path d="M58 80Q70 90 82 80M70 84V120" stroke="#2b7a38" stroke-width="2" fill="none"/>'},
  spider:{sk:'#dc2626',su:'#dc2626',lg:'#1d4ed8',bt:'#991b1b',sc:1,
    hd:'<path d="M70 18V58M52 30Q70 36 88 30M50 42Q70 48 90 42" stroke="#7f1d1d" fill="none"/><path d="M56 36Q62 30 67 40Q62 44 56 36ZM84 36Q78 30 73 40Q78 44 84 36Z" fill="#fff" stroke="#111" stroke-width="2"/>',
    ch:'<path d="M70 62V135M46 80Q70 92 94 80M48 104Q70 114 92 104" stroke="#7f1d1d" fill="none"/><path d="M70 84l-8-8M70 84l8-8M70 84l-9 4M70 84l9 4M70 84v14" stroke="#111" stroke-width="3"/>'},
  skull:{sk:'#b91c1c',su:'#1f2937',lg:'#111827',bt:'#000',sc:1,
    hd:'<path d="M48 26L70 14 92 26 90 32Q70 24 50 32Z" fill="#111827"/><ellipse cx="62" cy="40" rx="4" ry="5" fill="#000"/><ellipse cx="78" cy="40" rx="4" ry="5" fill="#000"/><path d="M68 48l2 4 2-4zM58 56H82M62 54v4M70 54v4M78 54v4" stroke="#000" fill="#000"/>',
    ch:'<path d="M48 110H92" stroke="#facc15" stroke-width="4"/><circle cx="70" cy="110" r="4" fill="#facc15"/><circle cx="62" cy="84" r="2.5" fill="#facc15"/><circle cx="78" cy="84" r="2.5" fill="#facc15"/><path d="M70 62V108" stroke="#374151"/>'},
  thanos:{sk:'#8b5cf6',su:'#c28e0e',lg:'#4c1d95',bt:'#78350f',sc:1.2,
    hd:'<path d="M50 34Q70 8 90 34Q70 24 50 34Z" fill="#d4a017"/><path d="M58 39l8 3M82 39l-8 3" stroke="#2e1065" stroke-width="3"/>'+eyes.replace(/#111/g,'#fde68a')+'<path d="M66 54Q70 58 74 54M70 48V52" stroke="#2e1065" fill="none"/>',
    ch:'<path d="M44 62Q70 54 96 62L92 78Q70 70 48 78Z" fill="#7c3aed"/><circle cx="70" cy="100" r="7" fill="#f43f5e" stroke="#fde68a" stroke-width="2"/>'},
  loki:{sk:'#e8d5c0',su:'#15803d',lg:'#14532d',bt:'#111',sc:1,
    hd:'<path d="M50 38Q50 16 70 16Q90 16 90 38Q80 26 70 28Q60 26 50 38Z" fill="#111"/><path d="M52 24Q38 12 40 -2Q48 8 56 16ZM88 24Q102 12 100 -2Q92 8 84 16Z" fill="#facc15" stroke="#a16207"/><path d="M54 26H86" stroke="#facc15" stroke-width="4"/>'+eyes+'<path d="M64 51Q70 54 76 51" stroke="#7f1d1d" fill="none"/>',
    ch:'<path d="M70 62V135M52 70L88 128M88 70L52 128" stroke="#facc15" stroke-width="2.5"/><path d="M48 118H92" stroke="#facc15" stroke-width="4"/>'}
};
function fig(k, w, a) { // a full fighter: body + optional weapon + optional armour
  const d = D[k];
  return `<svg class="fig" viewBox="-8 -40 160 250">
  <ellipse cx="70" cy="203" rx="46" ry="6" fill="#0006"/>
  <g transform="translate(70 200) scale(${d.sc}) translate(-70 -200)">
    <rect x="46" y="128" width="20" height="62" rx="7" fill="${d.lg}"/><rect x="74" y="128" width="20" height="62" rx="7" fill="${d.lg}"/>
    <rect x="43" y="184" width="25" height="15" rx="6" fill="${d.bt}"/><rect x="72" y="184" width="25" height="15" rx="6" fill="${d.bt}"/>
    <rect x="24" y="64" width="17" height="58" rx="8" fill="${d.sk}"/>
    <path d="M42 62Q70 52 98 62L92 135H48Z" fill="${d.su}"/>${d.ch}${a ? ASVG[a] : ''}
    <rect x="99" y="64" width="17" height="52" rx="8" fill="${d.sk}" transform="rotate(-12 106 66)"/>
    ${w ? `<g transform="translate(122 108)">${WSVG[w]}</g>` : ''}
    <rect x="62" y="52" width="16" height="10" fill="${d.sk}"/><circle cx="70" cy="38" r="20" fill="${d.sk}"/>${d.hd}
  </g></svg>`;
}
const wIcon = k => `<svg viewBox="-40 -40 80 90"><g>${WSVG[k]}</g></svg>`;
const aIcon = k => `<svg viewBox="30 40 80 110"><path d="M42 62Q70 52 98 62L92 135H48Z" fill="#475569"/>${ASVG[k]}</svg>`;

// ===== pick screen =====
const sel = {h:null, w:null, a:null};
function cards(box, items, art, key) {
  $(box).innerHTML = Object.keys(items).map(k => `<button class="card" data-k="${k}">${art(k)}<b>${items[k].n}</b><small>${items[k].t}</small></button>`).join('');
  $(box).onclick = e => {
    const c = e.target.closest('.card'); if (!c) return;
    sel[key] = c.dataset.k;
    $(box).querySelectorAll('.card').forEach(x => x.classList.toggle('on', x === c));
    const ok = sel.h && sel.w && sel.a;
    $('#go').disabled = !ok; $('#go').textContent = ok ? 'FIGHT!' : 'Pick all three to fight';
  };
}
function buildPick() {
  const hs = {}; HEROES.forEach(k => hs[k] = F[k]);
  cards('#gh', hs, k => fig(k), 'h'); cards('#gw', W, wIcon, 'w'); cards('#ga', A, aIcon, 'a');
  sel.h = sel.w = sel.a = null; $('#go').disabled = true; $('#go').textContent = 'Pick all three to fight';
}

// ===== battle =====
let H, V, round, busy, over;
function make(k, wk, ak, el) {
  const f = F[k], a = A[ak];
  const hp = rnd(f.h[0], f.h[1]);
  return {k, el, n:f.n, q:f.q, hp, max:hp, str:rnd(f.s[0], f.s[1]), dex:rnd(f.d[0], f.d[1]), wk, ak, w:W[wk], a:{...a, prot:a.p}};
}
function draw(f, role) {
  f.el.innerHTML = `<div class="nm">${f.n}</div>
    <div class="bar"><i id="${role}hp"></i></div><div class="nums" id="${role}hn"></div>
    <div class="bar ar"><i id="${role}ar"></i></div><div class="nums" id="${role}an"></div>
    ${fig(f.k, f.wk, f.ak)}
    <div class="chips">${f.w.n} · ${f.a.n}<br>STR ${f.str} · DEX ${f.dex}</div>`;
  refresh(f, role);
}
function refresh(f, role) {
  const pct = f.hp / f.max;
  const i = $(`#${role}hp`); i.style.width = Math.max(0, pct * 100) + '%'; i.className = pct > .5 ? '' : pct > .25 ? 'mid' : 'low';
  $(`#${role}hn`).textContent = `Health ${Math.max(0, f.hp)} / ${f.max}`;
  $(`#${role}ar`).style.width = (f.a.prot / f.a.p * 100) + '%';
  $(`#${role}an`).textContent = `Armour ${f.a.prot} / ${f.a.p}`;
}
function say(t, c) { const l = $('#log'); l.insertAdjacentHTML('beforeend', `<p class="${c}">${t}</p>`); l.scrollTop = l.scrollHeight; }
function wear(a, dmg) { // armour effectiveness, same rules as the Java armour classes
  if (a.crit === undefined) a.prot -= 1 + Math.floor(dmg / 10);
  else if (dmg >= a.crit) a.prot -= a.crit === 50 ? rnd(5, 10) : rnd(9, 20);
  if (a.prot < 0) a.prot = 0;
}
function pop(el, txt, miss) {
  el.insertAdjacentHTML('beforeend', `<div class="float${miss ? ' miss' : ''}">${txt}</div>`);
  setTimeout(() => el.querySelector('.float')?.remove(), 1200);
}
async function turn(a, d, ch, isHero) {
  const ar = isHero ? 'h' : 'v', dr = isHero ? 'v' : 'h';
  $('#turn').textContent = isHero ? `${a.n}: your move` : `${a.n} is attacking...`;
  say(`${a.n} attacks with ${a.w.n}: ${ATK[ch - 1]}!`, ar);
  const fig_ = a.el.querySelector('.fig'); fig_.classList.add(isHero ? 'lungeR' : 'lungeL');
  await sleep(300);
  const fh = a.w.hc + (a.w.dex - Math.floor(a.dex / 10)) + Math.floor(a.a.dex / 10) + ch * 2; // final hit chance
  const raw = rnd(1, a.w.roll) >= fh ? a.w.dmg + Math.floor(a.str / a.w.sd) + rnd(0, a.w.rb) : 0;
  if (raw > 0) {
    const dmg = raw - Math.floor(d.a.prot / 10), before = d.a.prot;
    d.el.querySelector('.fig').classList.add('hit');
    pop(d.el, '-' + dmg);
    say(`HIT! ${d.a.n} absorbed ${raw - dmg}. Damage dealt: ${dmg}`, 'm');
    wear(d.a, dmg);
    if (d.a.prot !== before) say(`${d.n}'s ${d.a.n} was damaged (${before} → ${d.a.prot})`, 'a');
    d.hp -= dmg;
    if (dmg >= 100) { $('#stage').classList.add('shake'); setTimeout(() => $('#stage').classList.remove('shake'), 450); }
  } else { pop(d.el, 'MISS!', true); say(`MISS! ${d.n} dodges the attack.`, 'm'); }
  refresh(d, dr);
  await sleep(550);
  fig_.classList.remove('lungeR', 'lungeL'); d.el.querySelector('.fig').classList.remove('hit');
  if (d.hp <= 0) finish(isHero);
}
async function attack(ch) {
  if (busy || over) return;
  busy = true; setBtns();
  round++; $('#rd').textContent = round;
  await turn(H, V, ch, true);
  if (!over) { await sleep(500); await turn(V, H, rnd(1, 3), false); }
  busy = false; setBtns();
  if (!over) $('#turn').textContent = `${H.n}: your move`;
}
function setBtns() { $('#ctrl').querySelectorAll('button').forEach(b => b.disabled = busy || over); }
function finish(heroWon) {
  over = true; const w = heroWon ? H : V;
  setTimeout(() => {
    $('#end').innerHTML = `<h2 class="${heroWon ? 'win' : 'lose'}">${heroWon ? 'VICTORY!' : 'DEFEAT'}</h2>
      <p>${w.n} defeated ${heroWon ? V.n : H.n}!<br><i>"${w.q}"</i></p>
      <div><button id="again">Play again</button></div>`;
    $('#end').hidden = false;
    $('#again').onclick = () => { $('#end').hidden = true; $('#arena').hidden = true; $('#pick').hidden = false; buildPick(); };
  }, 800);
}
function start() {
  const vk = VILLAINS[rnd(0, 3)], vw = Object.keys(W)[rnd(0, 3)], va = Object.keys(A)[rnd(0, 3)];
  H = make(sel.h, sel.w, sel.a, $('#hero')); V = make(vk, vw, va, $('#villain'));
  round = 1; busy = false; over = false;
  $('#rd').textContent = 1; $('#log').innerHTML = '';
  draw(H, 'h'); draw(V, 'v');
  $('#ctrl').innerHTML = ATK.map((n, i) => `<button data-c="${i + 1}">${n}</button>`).join('');
  $('#ctrl').onclick = e => { const b = e.target.closest('button'); if (b) attack(+b.dataset.c); };
  $('#pick').hidden = true; $('#arena').hidden = false;
  say(`${H.n} vs ${V.n}! Choose an attack.`, 'm'); $('#turn').textContent = `${H.n}: your move`;
  scrollTo(0, 0);
}
$('#go').onclick = start;
buildPick();
