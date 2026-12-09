// ASCII art in the Java game -> SVG art here (hero, villain, weapons, armour)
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

