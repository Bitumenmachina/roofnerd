// The house on the page: turned with a drag, zoomed with two fingers or the wheel, a switch for each trade. Drawn with the
// browser's own WebGL and nothing else; everything it reads is in this file. If anything here fails the page still reads.
(function () {
'use strict';
const root = document.documentElement, el = (id) => document.getElementById(id);
const canvas = el('scene'), main = document.querySelector('main'), wide = matchMedia('(min-width: 900px)'), calm = matchMedia('(prefers-reduced-motion: reduce)');
const say = (state) => { root.dataset.house = state; };
say('still');

// ---- The 3D file, read ----
const packed = el('house').textContent.trim();
if (!packed) return;
const bytes = Uint8Array.from(atob(packed), (c) => c.charCodeAt(0)), told = JSON.parse(el('trades').textContent);
const words = new DataView(bytes.buffer), jsonLength = words.getUint32(12, true);
const doc = JSON.parse(new TextDecoder().decode(bytes.subarray(20, 20 + jsonLength))), bin = 20 + jsonLength + 8;
const gl = canvas.getContext('webgl2', { antialias: true, alpha: false, powerPreference: 'high-performance' });
if (!gl) return;

const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], add = (a, b, k) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a) => { const l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };

const places = (n) => { const a = doc.accessors[n], v = doc.bufferViews[a.bufferView], out = []; for (let k = 0; k < a.count; k++) { const o = bin + (v.byteOffset || 0) + (a.byteOffset || 0) + k * (v.byteStride || 12); out.push([words.getFloat32(o, true), words.getFloat32(o + 4, true), words.getFloat32(o + 8, true)]); } return out; };
const corners = (n) => { const a = doc.accessors[n], v = doc.bufferViews[a.bufferView], out = []; for (let k = 0; k < a.count; k++) out.push(words.getUint32(bin + (v.byteOffset || 0) + (a.byteOffset || 0) + k * 4, true)); return out; };

// What a surface is drawn as, by the word the 3D file gives its finish: courses, bricks, seams. The colour is the file's.
const PATTERN = { 'lap siding': 1, 'panel siding': 0, 'vertical siding': 2, 'board and batten': 3, 'shingles': 4, 'brick veneer': 5, 'concrete block': 6, 'stone veneer': 7, 'standing seam': 8, 'metal panels': 8, 'metal siding': 8, 'asphalt shingles': 9, 'wood shakes': 9, 'slate': 9, 'metal shingles': 9, 'tile': 9, 'glass': 10, 'door': 11, 'concrete': 12 };
const parts = [], above = {}, groups = {};
doc.nodes.forEach((n, i) => { (n.children || []).forEach((c) => { above[c] = i; }); });
doc.nodes.forEach((n, i) => {
  if (n.mesh === undefined) { if (n.extras && n.extras.path) groups[n.extras.path] = i; return; }
  const p = doc.meshes[n.mesh].primitives[0], up = doc.nodes[above[i]], m = doc.materials[p.material];
  parts.push({ name: n.name, path: n.extras.path, kind: n.extras.kind, finish: n.extras.finish, group: above[i], level: up && up.extras.kind === 'levels' ? up.name : '', levelPath: up && up.extras.kind === 'levels' ? up.extras.path : '',
    trade: told.of[n.extras.path] === undefined ? 10 : told.of[n.extras.path], rgba: m.pbrMetallicRoughness.baseColorFactor, points: places(p.attributes.POSITION), faces: p.indices === undefined ? null : corners(p.indices) });
});
// A run is drawn in the colour of what it carries, so that hot water, cold and waste are told apart.
const inLight = (c) => { const x = c / 255; return x <= 0.04045 ? x / 12.92 : Math.pow((x + 0.055) / 1.055, 2.4); };
parts.forEach((p) => { const k = told.carries[p.path]; if (k !== undefined) { p.line = k; p.rgba = [...told.lines[k].rgb.map(inLight), 1]; } });
// A thing that has a shape is drawn by it in place of its plain box: each block a box or an upright round, in what it is made of.
const MADE = { lumber: [170, 130, 90], countertop: [92, 90, 88], porcelain: [240, 242, 244], fabric: [140, 150, 165], steel: [170, 176, 182], enamel: [216, 219, 222] };
parts.forEach((p) => {
  const shape = told.shapes[p.path]; if (!shape) return;
  const a = shape.a / 1000 * Math.PI / 180, ux = [Math.cos(a), 0, -Math.sin(a)], uz = [Math.sin(a), 0, Math.cos(a)];
  p.points = []; p.faces = []; p.tint = [];
  shape.b.forEach(([x, y, z, w, h, d, round, made]) => {
    const n = round ? 24 : 4, from = p.points.length, ink = [...MADE[made].map(inLight), 1], at = [x / 1000, y / 1000, z / 1000];
    for (const up of [-h / 2000, h / 2000]) for (let i = 0; i < n; i++) {
      const t = round ? i * 2 * Math.PI / n : 0, u = round ? Math.cos(t) * w / 2000 : [-1, 1, 1, -1][i] * w / 2000, v = round ? -Math.sin(t) * d / 2000 : [1, 1, -1, -1][i] * d / 2000;
      p.points.push(add(add([at[0], at[1] + up, at[2]], ux, u), uz, v));
    }
    const face = (i, j, k) => { p.faces.push(from + i, from + j, from + k); p.tint.push(ink); };
    for (let i = 0; i < n; i++) { const j = (i + 1) % n; face(i, j, n + j); face(i, n + j, n + i); }
    for (let i = 1; i + 1 < n; i++) { face(n, n + i, n + i + 1); face(0, i + 1, i); }
  });
});
// A plumbing drawing shows a run at a weight that reads, whatever its size: a thin one is drawn out about its own line, a
// pipe to 3 1/2 in across and a cable or conduit to 2 in.
parts.forEach((p) => {
  const run = told.runs[p.path]; if (!run || !p.faces) return;
  const a = [run[0] / 1000, run[1] / 1000, run[2] / 1000], d = sub([run[3] / 1000, run[4] / 1000, run[5] / 1000], a), long = dot(d, d) || 1, least = p.kind === 'pipes' ? 0.045 : 0.025;
  p.points = p.points.map((q) => { const on = add(a, d, Math.max(0, Math.min(1, dot(sub(q, a), d) / long))), out = sub(q, on), r = Math.hypot(out[0], out[1], out[2]); return r > 1e-4 && r < least ? add(on, out, least / r) : q; });
});
// A floor laid by its walls ends on their outside face. It is drawn a 7/16 in sheet back from it: in one plane with the siding it showed
// as a band across the house.
parts.filter((p) => p.kind === 'floors' && p.faces).forEach((p) => {
  const back = 0.0111, sides = new Map(), key = (q) => q.map((x) => Math.round(x * 2000)).join(',');
  for (let k = 0; k < p.faces.length; k += 3) {
    const t = [0, 1, 2].map((e) => p.points[p.faces[k + e]]), n = unit(cross(sub(t[1], t[0]), sub(t[2], t[0])));
    if (Math.hypot(n[0], n[2]) > 0.9) t.map(key).forEach((q) => { const had = sides.get(q) || []; if (!had.some((m) => dot(m, n) > 0.999)) had.push(n); sides.set(q, had); });
  }
  p.points = p.points.map((q) => { const [a, b] = sides.get(key(q)) || []; return !a ? q : !b ? add(q, a, -back) : add(add(q, a, -back / Math.max(1 + dot(a, b), 0.13)), b, -back / Math.max(1 + dot(a, b), 0.13)); });
});
const trades = told.trades.map((t, i) => ({ name: t.name, on: t.on, seen: t.on ? 1 : 0, any: parts.some((p) => p.trade === i) }));
const nth = (name) => trades.findIndex((t) => t.name === name);
const SHELL = new Set(['Roof', 'Walls', 'Doors and windows', 'Floors', 'Foundation'].map(nth));   // what is glass when the house is seen through
// The things of the one division this copy is for. Seen through, the shell is glass; a wall, roof or floor this division
// has work on is a heavier glass in its own colour, so the work is picked out and what is behind it still shows.
const own = new Set(told.work), grouped_ = new Set([...own].map((path) => groups[path]).filter((g) => g !== undefined));
const mine = parts.filter((p) => p.kind !== 'rooms' && (own.has(p.path) || grouped_.has(p.group)));
if (mine.length) {
  mine.forEach((p) => { p.own = true; });
  // His trade on: a switch for inside work with nothing of this division in it starts off.
  trades.forEach((t, i) => { if (!SHELL.has(i) && !mine.some((p) => p.trade === i)) { t.on = false; t.seen = 0; } });
}
const glass = (p) => through && SHELL.has(p.trade);
const levels = doc.nodes.filter((n) => n.extras && n.extras.kind === 'levels').map((n) => ({ name: n.name, path: n.extras.path, at: n.extras.elevation_m || 0, on: true })).sort((a, b) => b.at - a.at);

// ---- Its faces and its edges, laid out for drawing ----
const STRIDE = 17, solid = [], lines = [], planes = new Map();
parts.forEach((p, id) => {
  const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9];
  p.points.forEach((q) => { for (let k = 0; k < 3; k++) { lo[k] = Math.min(lo[k], q[k]); hi[k] = Math.max(hi[k], q[k]); } });
  p.lo = lo; p.hi = hi; p.from = solid.length / STRIDE; p.lineFrom = lines.length / 5;
  const pattern = PATTERN[p.finish] || 0;
  const line = (a, b) => { lines.push(a[0], a[1], a[2], id, p.trade, b[0], b[1], b[2], id, p.trade); };
  if (!p.faces) { line(p.points[0], p.points[1]); p.count = 0; p.lineCount = 2; return; }
  // An opening's own frame: how far a place on its face is from the middle, and how far the edge is.
  let across = [1, 0, 0], ha = 0, hb = 0; const mid = [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2];
  if (pattern === 10 || pattern === 11) {
    let far = 0;
    for (const a of p.points) for (const b of p.points) if (Math.abs(a[1] - b[1]) < 1e-4) { const d = sub(b, a), l = Math.hypot(d[0], d[2]); if (l > far + 1e-4) { far = l; across = unit(d); } }
    // The longest level line of a box is its diagonal: the side is the longest that is square to another.
    let side = 0;
    for (let k = 0; k < p.faces.length; k += 3) for (let e = 0; e < 3; e++) { const a = p.points[p.faces[k + e]], b = p.points[p.faces[k + (e + 1) % 3]], c = p.points[p.faces[k + (e + 2) % 3]], d = sub(b, a); if (Math.abs(d[1]) < 1e-4 && (Math.abs(dot(d, sub(c, a))) < 1e-5 || Math.abs(dot(d, sub(c, b))) < 1e-5)) { const l = Math.hypot(d[0], d[2]); if (l > side) { side = l; across = unit(d); } } }
    ha = Math.max(...p.points.map((q) => Math.abs(dot(sub(q, mid), across)))); hb = (hi[1] - lo[1]) / 2;
  }
  p.frame = [mid, across, ha, hb, pattern];
});
// A face is cut at every corner of its neighbours that stands on its side, so that no crack of light shows between them.
const faceOf = (p, k) => { const t = [0, 1, 2].map((e) => p.points[p.faces[k + e]]), raw = cross(sub(t[1], t[0]), sub(t[2], t[0])); if (Math.hypot(raw[0], raw[1], raw[2]) < 1e-9) return null; const n = unit(raw); return { t, n, plane: [p.trade, p.finish, p.rgba, n.map((x) => Math.round(x * 100) + 0), Math.round(dot(n, t[0]) * 100)].join('|') }; };
parts.forEach((p) => { for (let k = 0; p.faces && k < p.faces.length; k += 3) { const f = faceOf(p, k); if (!f) continue; if (!planes.has(f.plane)) planes.set(f.plane, []); planes.get(f.plane).push(f); } });
const cornersOf = new Map(), alike = (p) => p.trade + '|' + p.finish; parts.forEach((p) => { if (!cornersOf.has(alike(p))) cornersOf.set(alike(p), new Map()); const seen = cornersOf.get(alike(p)); if (p.faces) p.points.forEach((q) => seen.set(q.map((x) => Math.round(x * 2000)).join(','), q)); });
const inside = (q, { t, n }) => { for (let e = 0; e < 3; e++) { const a = t[e], b = t[(e + 1) % 3]; if (dot(cross(sub(b, a), sub(q, a)), n) < -1e-6) return false; } return true; };
// The end of a piece that stands against the next piece's end is inside the wall: nobody sees it, and it would show as a line.
const against = (p, n, at) => { const list = planes.get([p.trade, p.finish, p.rgba, n.map((x) => Math.round(-x * 100) + 0), Math.round(-dot(n, at) * 100)].join('|')); return (q) => !!list && list.some((f) => inside(q, f)); };
const cut = (t, all, deep) => { for (let e = 0; e < 3 && deep < 40; e++) { const a = t[e], b = t[(e + 1) % 3], c = t[(e + 2) % 3], d = sub(b, a), l = Math.hypot(d[0], d[1], d[2]), w = unit(d), q = all.find((x) => { const v = sub(x, a), s = dot(v, w); return s > 1e-3 && s < l - 1e-3 && Math.abs(dot(v, v) - s * s) < 1e-7; }); if (q) return cut([a, q, c], all, deep + 1).concat(cut([q, b, c], all, deep + 1)); } return [t]; };
parts.forEach((p, id) => {
  if (!p.faces) return; const [mid, across, ha, hb, pattern] = p.frame; p.from = solid.length / STRIDE;
  const edges = new Map(); p.edges = edges; const key = (q) => q.map((x) => Math.round(x * 2000)).join(',');
  for (let k = 0; k < p.faces.length; k += 3) {
    const f = faceOf(p, k); if (!f) continue; const { n, plane } = f, box = [0, 1, 2].map((a) => [Math.min(...f.t.map((q) => q[a])) - 0.001, Math.max(...f.t.map((q) => q[a])) + 0.001]);
    const near = [...cornersOf.get(alike(p)).values()].filter((q) => q.every((x, a) => x >= box[a][0] && x <= box[a][1])), hidden = against(p, n, f.t[0]);
    for (const whole of cut(f.t, near, 0)) {
      const heart = [0, 1, 2].map((a) => (whole[0][a] + whole[1][a] + whole[2][a]) / 3), tried = [heart, ...whole.map((q) => add(q, sub(heart, q), 0.1))].filter(hidden).length; if (tried === 4) continue;
      const t = whole, seenAs = tried ? whole.map((q) => add(q, sub(heart, q), 0.06)) : whole, ink = p.tint ? p.tint[k / 3] : p.rgba;
    for (const q of seenAs) solid.push(q[0], q[1], q[2], n[0], n[1], n[2], ink[0], ink[1], ink[2], ink[3], pattern, p.trade, id, ha ? dot(sub(q, mid), across) : 0, ha ? q[1] - mid[1] : 0, ha, hb);
    if (!tried) for (let e = 0; e < 3; e++) { const a = t[e], b = t[(e + 1) % 3], ka = key(a), kb = key(b), kk = ka < kb ? ka + ';' + kb : kb + ';' + ka, was = edges.get(kk), face = { n, plane, far: t[(e + 2) % 3] }; if (was) was.n.push(face); else edges.set(kk, { a, b, n: [face] }); }
    }
  }
  p.count = solid.length / STRIDE - p.from;
});
// An edge is drawn where two faces turn and where a face ends, and not where the same finish runs on past it in the same
// plane: across the pieces a wall is cut into, or from one floor's siding to the next.
parts.forEach((p, id) => {
  if (!p.edges) return; p.lineFrom = lines.length / 5;
  p.edges.forEach((e) => {
    if (e.n.length > 1 && !e.n.some((f) => dot(f.n, e.n[0].n) < 0.94)) return;
    const along = sub(e.b, e.a), long = Math.hypot(along[0], along[1], along[2]), way = unit(along), cuts = [0, long];
    const past = e.n.map((f) => { const out = unit(cross(way, f.n)), k = dot(sub(f.far, e.a), out) > 0 ? -0.004 : 0.004; return { near: planes.get(f.plane), out, k }; });
    past.forEach(({ near }) => near.forEach(({ t }) => t.forEach((q) => { const d = sub(q, e.a), s = dot(d, way); if (s > 1e-3 && s < long - 1e-3 && Math.abs(dot(d, d) - s * s) < 1e-5) cuts.push(s); })));
    cuts.sort((a, b) => a - b); let from = null;
    for (let k = 0; k + 1 < cuts.length; k++) {
      if (cuts[k + 1] - cuts[k] < 1e-3) continue;
      const m = add(e.a, way, (cuts[k] + cuts[k + 1]) / 2), on = past.some(({ near, out, k }) => { const q = add(m, out, k); return near.some((f) => inside(q, f)); });
      if (!on && from === null) from = cuts[k];
      if (from !== null && (on || k + 2 === cuts.length)) { const a = add(e.a, way, from), b = add(e.a, way, on ? cuts[k] : cuts[k + 1]); lines.push(a[0], a[1], a[2], id, p.trade, b[0], b[1], b[2], id, p.trade); from = null; }
    }
  });
  p.lineCount = lines.length / 5 - p.lineFrom; p.edges = null;
});

// ---- What draws it ----
const program = (vertex, fragment) => {
  const p = gl.createProgram();
  for (const [kind, text] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) { const s = gl.createShader(kind); gl.shaderSource(s, '#version 300 es\nprecision highp float;precision highp int;precision highp sampler2DArrayShadow;precision highp sampler2DShadow;\n' + text); gl.compileShader(s); if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) || 'the house cannot be drawn'); gl.attachShader(p, s); }
  ['place', 'normal', 'color', 'kind', 'frame'].forEach((name, i) => gl.bindAttribLocation(p, i, name));
  gl.linkProgram(p); if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p) || 'the house cannot be drawn');
  const at = {}; for (let k = 0; k < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); k++) { const u = gl.getActiveUniform(p, k), name = u.name.replace('[0]', ''); at[name] = gl.getUniformLocation(p, u.name); }
  return { p, at };
};
const SKY = 16;
const LIGHT = `uniform sampler2DShadow sunMap;uniform sampler2DArrayShadow skyMap;uniform mat4 sunView;uniform mat4 skyView[${SKY}];uniform vec3 skyWay[${SKY}];uniform vec3 sunWay;uniform vec3 eye;
const vec3 HORIZON=vec3(.79,.84,.88),OVER=vec3(.24,.43,.71);
vec3 sky(vec3 d){float h=max(d.y,0.);return mix(HORIZON,OVER,1.-exp(-h*2.1));}
float grain(vec2 p){return fract(52.9829189*fract(dot(p,vec2(.06711056,.00583715))));}
float sunAt(vec3 w,vec3 n){vec4 q=sunView*vec4(w+n*.06,1.);vec3 s=q.xyz*.5+.5;if(any(lessThan(s,vec3(.003)))||any(greaterThan(s,vec3(.997))))return 1.;float a=grain(gl_FragCoord.xy)*6.2832,t=0.;
 for(int i=0;i<12;i++){float r=sqrt((float(i)+.5)/12.)*.0022,b=a+float(i)*2.39996;t+=texture(sunMap,vec3(s.xy+vec2(cos(b),sin(b))*r,s.z-.0006));}return t/12.;}
float skyAt(vec3 w,vec3 n){float got=0.,all=0.;float g=grain(gl_FragCoord.xy+17.)*6.2832;
 for(int i=0;i<${SKY};i++){float f=max(dot(n,skyWay[i]),0.);all+=f;if(f>0.){vec4 q=skyView[i]*vec4(w+n*.14,1.);vec3 s=q.xyz*.5+.5;if(any(lessThan(s,vec3(.003)))||any(greaterThan(s,vec3(.997)))){got+=f;continue;}float b=g+float(i)*2.4;got+=f*texture(skyMap,vec4(s.xy+vec2(cos(b),sin(b))*.0045,float(i),s.z-.0012));}}
 return all>0.?got/all:1.;}
vec3 lit(vec3 c,vec3 w,vec3 n,float gloss){float s=max(dot(n,sunWay),0.);if(s>0.)s*=sunAt(w,n);float open=skyAt(w,n);
 vec3 fill=mix(vec3(.34,.32,.29),mix(HORIZON,OVER,.42)*1.05,n.y*.5+.5);
 vec3 o=c*(fill*(open*.86+.14)*.92+vec3(1.,.92,.79)*s*2.05);
 vec3 h=normalize(sunWay+normalize(eye-w));return o+gloss*s*pow(max(dot(n,h),0.),40.)*vec3(1.,.95,.86);}
vec3 shown(vec3 c){c*=.86;c=(c*(c*1.9+.06))/(c*(c*1.75+.62)+.14);return pow(clamp(c,0.,1.),vec3(1./2.2));}
`;
let house, ground, edge, depth, air;
try {
  house = program(`layout(location=0) in vec3 place;layout(location=1) in vec3 normal;layout(location=2) in vec4 color;layout(location=3) in vec3 kind;layout(location=4) in vec4 frame;
uniform mat4 view;uniform float seen[12];out vec3 w,n;out vec4 c,f;flat out float m,id,s;
void main(){w=place;n=normal;c=color;f=frame;m=kind.x;s=seen[int(kind.y)];id=kind.z;gl_Position=view*vec4(place,1.);}`,
  LIGHT + `in vec3 w,n;in vec4 c,f;flat in float m,id,s;uniform float ghost,picked,picked2,over;out vec4 o;
float seam(float x,float every,float wide){float d=abs(fract(x/every-.5)-.5)*every,a=fwidth(x);return (1.-smoothstep(wide*.5,wide*.5+a,d))*clamp(1.5-a/every*2.2,0.,1.);}
float hash(vec2 p){return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453);}
void main(){vec3 N=normalize(n);vec3 V=normalize(eye-w);if(dot(N,V)<0.)N=-N;
 if(s<.999&&grain(gl_FragCoord.xy)>=s)discard;
 bool hit=abs(id-picked)<.5||abs(id-picked2)<.5;if(over>.5){if(!hit)discard;o=vec4(.16,.36,.95,1.)*.42;return;}
 int k=int(m+.5);vec3 a=c.rgb;float alpha=c.a,gloss=.04;vec3 u=abs(N.y)>.999?vec3(1,0,0):normalize(cross(vec3(0,1,0),N));vec3 up=cross(N,u);float x=dot(w,u),y=dot(w,up),far=clamp(1.6-length(fwidth(w))*9.,0.,1.);
 if(abs(N.y)<.5||k==8||k==9){
  if(k==1){float t=fract(w.y/.1524);a*=mix(1.,.93+.09*t,far);a*=1.-.34*seam(w.y,.1524,.012);}
  else if(k==2){a*=1.-.3*seam(x,.2032,.01);}
  else if(k==3){float b=seam(x,.4064,.064);a*=1.+.06*b;a*=1.-.3*(seam(x+.036,.4064,.01)+seam(x-.036,.4064,.01));}
  else if(k==4){float row=floor(w.y/.127);a*=mix(1.,.86+.24*hash(vec2(row,floor(x/.15+hash(vec2(row,3.))))),far);a*=1.-.35*seam(w.y,.127,.012);}
  else if(k==5||k==6||k==7){float hi=k==5?.0677:.2032,wi=k==5?.2032:.4064;if(k==7){hi=.17;wi=.34;}float row=floor(w.y/hi),off=mod(row,2.)*wi*.5;if(k==7)off+=hash(vec2(row,1.))*.2;float cell=floor((x+off)/wi);
   a*=mix(1.,(k==7?.72:.86)+(k==7?.5:.26)*hash(vec2(row,cell)),far);float j=max(seam(w.y,hi,.011),seam(x+off,wi,.011));a=mix(a,k==7?a*.55:vec3(.52,.49,.45),j*.75);}
  else if(k==8){float r=seam(x,.4064,.03);a*=1.+.28*r;a*=1.-.42*seam(x-.026,.4064,.02);gloss=.22;}
  else if(k==9){float row=floor(y/.14);a*=mix(1.,.84+.3*hash(vec2(row,floor(x/.3+hash(vec2(row,5.))))),far);a*=1.-.4*seam(y,.14,.014);}}
 if(k==12)a*=mix(1.,.95+.08*hash(floor(w.xz*9.+w.y*7.)),far*.5);
 if(ghost>1.5&&!hit){o=vec4(shown(a*(.62+.5*max(dot(N,sunWay),0.))),1.)*(k==10?.12:.36);return;}
 if(ghost>.5&&!hit){float t=(k==10?.07:.10)+.20*pow(1.-abs(dot(N,V)),3.);o=vec4(shown(c.rgb*(.62+.5*max(dot(N,sunWay),0.))),1.)*t;return;}
 if(k==10&&!hit){float e=min(f.z-abs(f.x),f.w-abs(f.y)),q=fwidth(e)+1e-5,bar=1.-smoothstep(.055,.055+q,e);if(f.w>.45){float r=abs(f.y);bar=max(bar,1.-smoothstep(.02,.02+q,r));}
  float face=pow(1.-abs(dot(N,V)),4.);vec3 seenIn=mix(vec3(.035,.05,.065),sky(reflect(-V,N))*.8,.2+.7*face);vec3 b=lit(vec3(.86,.85,.82),w,N,.05);o=vec4(shown(mix(seenIn+lit(vec3(.02),w,N,.5),b,bar)),mix(.86,1.,bar));}
 else{if(k==11&&abs(N.y)<.5){float e=min(f.z-abs(f.x),f.w-abs(f.y)),q=fwidth(e)+1e-5;a=mix(a,vec3(.82,.81,.78),1.-smoothstep(.05,.05+q,e));vec2 z=vec2(abs(abs(f.x)-f.z*.42),abs(mod(f.y+f.w,f.w*.98)-f.w*.49));float d=max(z.x-f.z*.27,z.y-f.w*.36);a*=1.-.35*(1.-smoothstep(.01,.01+q*1.5,abs(d)));}
  o=vec4(shown(lit(a,w,N,gloss)),alpha);}
 if(hit)o=vec4(mix(o.rgb,vec3(.16,.36,.95),.6),max(o.a,.8));
 o.rgb*=o.a;}`);
  ground = program(`layout(location=0) in vec3 place;uniform mat4 view;uniform vec3 middle;uniform float reach;out vec3 w;void main(){w=vec3(middle.x+place.x*reach,middle.y,middle.z+place.z*reach);gl_Position=view*vec4(w,1.);}`,
  LIGHT + `in vec3 w;uniform float reach,clear;uniform vec3 middle;out vec4 o;void main(){float d=length(w.xz-middle.xz)/reach;vec3 c=lit(vec3(.60,.575,.52),w,vec3(0,1,0),0.);vec3 V=normalize(w-eye);
 float a=clear*(eye.y<middle.y?.0:1.);float fade=1.-smoothstep(.12,.55,d);o=vec4(mix(vec3(.915,.932,.945),shown(c),fade),a);o.rgb*=o.a;}`);
  edge = program(`layout(location=0) in vec3 place;layout(location=1) in vec2 normal;uniform mat4 view;uniform float seen[12];uniform float lift;flat out float s,id;void main(){s=seen[int(normal.y)];id=normal.x;gl_Position=view*vec4(place,1.);gl_Position.z-=lift*gl_Position.w;}`,
  `flat in float s,id;uniform float strong,picked,picked2,over;out vec4 o;void main(){if(s<.5)discard;bool hit=abs(id-picked)<.5||abs(id-picked2)<.5;if(over>.5&&!hit)discard;o=hit?vec4(.10,.27,.76,1.):vec4(.10,.12,.15,strong);o.rgb*=o.a;}`);
  air = program(`layout(location=0) in vec3 place;uniform vec3 ahead,right,up;out vec3 d;void main(){d=ahead+right*place.x+up*place.z;gl_Position=vec4(place.x,place.z,1.,1.);}`,
  `in vec3 d;out vec4 o;void main(){float h=normalize(d).y;o=vec4(mix(vec3(.915,.932,.945),vec3(.53,.69,.86),1.-exp(-max(h,0.)*2.6)),1.);}`);
  depth = program(`layout(location=0) in vec3 place;layout(location=3) in vec3 kind;uniform mat4 view;void main(){gl_Position=view*vec4(place,1.);}`, `void main(){}`);
} catch (why) { return; }

const FIELDS = [[0, 3, 0], [1, 3, 3], [2, 4, 6], [3, 3, 10], [4, 4, 13]];
const holds = (list, fields, stride) => { const v = gl.createVertexArray(); gl.bindVertexArray(v); const b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(list), gl.STATIC_DRAW); for (const [at, size, from] of fields) { gl.enableVertexAttribArray(at); gl.vertexAttribPointer(at, size, gl.FLOAT, false, stride * 4, from * 4); } const order = gl.createBuffer(); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, order); gl.bindVertexArray(null); return { v, order }; };
const faces = holds(solid, FIELDS, STRIDE), wires = holds(lines, [[0, 3, 0], [1, 2, 3]], 5), yard = holds([-1, 0, -1, 1, 0, -1, 1, 0, 1, -1, 0, -1, 1, 0, 1, -1, 0, 1], [[0, 3, 0]], 3);

const shadow = (kind, size, layers) => { const t = gl.createTexture(); gl.bindTexture(kind, t); if (layers) gl.texStorage3D(kind, 1, gl.DEPTH_COMPONENT24, size, size, layers); else gl.texStorage2D(kind, 1, gl.DEPTH_COMPONENT24, size, size); for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE], [gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE], [gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL]]) gl.texParameteri(kind, k, v); return t; };
const SUN_SIZE = 2048, SKY_SIZE = 512, sunMap = shadow(gl.TEXTURE_2D, SUN_SIZE), skyMap = shadow(gl.TEXTURE_2D_ARRAY, SKY_SIZE, SKY), under = gl.createFramebuffer();

// ---- Where the house is, and the light on it ----
const boxOf = (list) => { const lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9]; list.forEach((p) => { for (let k = 0; k < 3; k++) { lo[k] = Math.min(lo[k], p.lo[k]); hi[k] = Math.max(hi[k], p.hi[k]); } }); return { lo, hi }; };
const all = boxOf(parts), GROUND = Math.min(0, all.hi[1]), standing = { lo: [all.lo[0], Math.max(all.lo[1], GROUND), all.lo[2]], hi: all.hi };
const middle = [(all.lo[0] + all.hi[0]) / 2, GROUND - 0.012, (all.lo[2] + all.hi[2]) / 2], size = Math.max(4, Math.hypot(...sub(all.hi, all.lo)) / 2), centre = [middle[0], (all.lo[1] + all.hi[1]) / 2, middle[2]];
const front = (() => { const door = parts.find((p) => p.kind === 'doors' && /front|entry/i.test(p.name)); if (!door) return 0; const d = [door.lo[0] + door.hi[0] - 2 * middle[0], door.lo[2] + door.hi[2] - 2 * middle[2]], w = [all.hi[0] - all.lo[0], all.hi[2] - all.lo[2]]; return Math.abs(d[0]) / w[0] > Math.abs(d[1]) / w[1] ? (d[0] > 0 ? Math.PI / 2 : -Math.PI / 2) : (d[1] > 0 ? 0 : Math.PI); })();
const times = (a, b) => { const o = new Float32Array(16); for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) { let s = 0; for (let k = 0; k < 4; k++) s += a[k * 4 + r] * b[c * 4 + k]; o[c * 4 + r] = s; } return o; };
const looking = (eye, at) => { const f = unit(sub(at, eye)), r = unit(cross(f, Math.abs(f[1]) > 0.999 ? [0, 0, -1] : [0, 1, 0])), u = cross(r, f); return new Float32Array([r[0], u[0], -f[0], 0, r[1], u[1], -f[1], 0, r[2], u[2], -f[2], 0, -dot(r, eye), -dot(u, eye), dot(f, eye), 1]); };
const flat = (r, d) => new Float32Array([1 / r, 0, 0, 0, 0, 1 / r, 0, 0, 0, 0, -1 / d, 0, 0, 0, 0, 1]);
const lightFrom = (way) => times(flat(size * 1.02, size * 2), looking(add(centre, way, 0.001), sub(centre, way)));
// The sun stands over the right shoulder of a person facing the front, so one side is in the light and the other in shade.
const sunAngle = front + 0.72, sunWay = unit([Math.sin(sunAngle) * 0.8, 0.74, Math.cos(sunAngle) * 0.8]), skyWay = [];
for (let k = 0; k < SKY; k++) { const y = 0.12 + 0.86 * (k + 0.5) / SKY, a = k * 2.39996 + 0.4, r = Math.sqrt(1 - y * y); skyWay.push([Math.cos(a) * r, y, Math.sin(a) * r]); }
const sunView = lightFrom(sunWay), skyViews = new Float32Array(16 * SKY); skyWay.forEach((w, k) => skyViews.set(lightFrom(w), k * 16));

// ---- What is on show ----
let showOpen = false, through = mine.length > 0, picked = [], stale = true; const count = { opaque: 0, clear: 0, ghost: 0, own: 0, lines: 0, faint: 0 };
const levelOn = (p) => { const l = levels.find((x) => x.path === p.levelPath); return !l || l.on; };
const onShow = (p) => trades[p.trade].on && levelOn(p);
const glassy = (p) => p.rgba[3] < 1;
function laid() {
  const list = { opaque: [], clear: [], ghost: [], own: [] }, wire = [], faint = [];
  parts.forEach((p) => {
    if (!(trades[p.trade].on || trades[p.trade].seen > 0.01) || !levelOn(p)) return;
    const ghost = glass(p), into = ghost ? (p.own ? list.own : list.ghost) : glassy(p) ? list.clear : list.opaque;
    for (let k = 0; k < p.count; k++) into.push(p.from + k);
    if (p.kind !== 'rooms') for (let k = 0; k < p.lineCount; k++) (ghost && !p.own ? faint : wire).push(p.lineFrom + k);
  });
  count.opaque = list.opaque.length; count.clear = list.clear.length; count.ghost = list.ghost.length; count.own = list.own.length; count.lines = wire.length; count.faint = faint.length;
  gl.bindVertexArray(faces.v); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint32Array(list.opaque.concat(list.clear, list.ghost, list.own)), gl.DYNAMIC_DRAW);
  gl.bindVertexArray(wires.v); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint32Array(wire.concat(faint)), gl.DYNAMIC_DRAW); gl.bindVertexArray(null);
  // The shade: from the sun once, and from sixteen ways of the sky for the soft dark under an eave and in a corner.
  gl.bindFramebuffer(gl.FRAMEBUFFER, under); gl.useProgram(depth.p); gl.bindVertexArray(faces.v); gl.enable(gl.DEPTH_TEST); gl.depthMask(true); gl.depthFunc(gl.LEQUAL); gl.disable(gl.BLEND); gl.enable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(1.5, 2);
  const cast = (view, side) => { gl.viewport(0, 0, side, side); gl.drawBuffers([gl.NONE]); gl.readBuffer(gl.NONE); gl.clear(gl.DEPTH_BUFFER_BIT); gl.uniformMatrix4fv(depth.at.view, false, view); if (count.opaque) gl.drawElements(gl.TRIANGLES, count.opaque, gl.UNSIGNED_INT, 0); };
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, sunMap, 0); cast(sunView, SUN_SIZE);
  for (let k = 0; k < SKY; k++) { gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, skyMap, 0, k); cast(skyViews.subarray(k * 16, k * 16 + 16), SKY_SIZE); }
  gl.disable(gl.POLYGON_OFFSET_FILL); gl.bindFramebuffer(gl.FRAMEBUFFER, null); stale = false;
}

// ---- The eye ----
const FOV = 0.56, TAN = Math.tan(FOV / 2), room = () => { const r = canvas.getBoundingClientRect(), w = r.width, h = r.height; return wide.matches ? { w, h, left: showOpen ? 310 : 24, right: 444, top: 96, bottom: 96 } : { w, h, left: 14, right: 14, top: 92, bottom: h - innerHeight * 0.64 + 78 }; };
const way = (c) => [Math.sin(c.yaw) * Math.cos(c.pitch), Math.sin(c.pitch), Math.cos(c.yaw) * Math.cos(c.pitch)];
// As near as the whole of a box stands in the part of the window no panel is over.
function framed(box, yaw, pitch, least) {
  const at = [(box.lo[0] + box.hi[0]) / 2, (box.lo[1] + box.hi[1]) / 2, (box.lo[2] + box.hi[2]) / 2], back = way({ yaw, pitch }), right = [Math.cos(yaw), 0, -Math.sin(yaw)], up = cross(back, right), v = room(), kx = TAN * Math.max(60, v.w - v.left - v.right) / v.h, ky = TAN * Math.max(60, v.h - v.top - v.bottom) / v.h; let dist = least;
  for (let i = 0; i < 8; i++) { const q = sub([i & 1 ? box.hi[0] : box.lo[0], i & 2 ? box.hi[1] : box.lo[1], i & 4 ? box.hi[2] : box.lo[2]], at), near = dot(q, back); dist = Math.max(dist, near + Math.abs(dot(q, right)) / kx, near + Math.abs(dot(q, up)) / ky); }
  return { at, yaw, pitch, dist: dist * 1.03 };
}
const HOME = () => framed(standing, front - 0.62, 0.36, 5);
let goal = HOME(), now = { ...goal, at: goal.at.slice() }, moved = false, spin = [0, 0];
const eyeOf = (c) => add(c.at, way(c), c.dist);
function lens(c) {
  const v = room(), aspect = v.w / v.h, near = Math.max(0.05, c.dist * 0.02), far = c.dist + size * 14, p = new Float32Array(16);
  p[0] = 1 / (TAN * aspect); p[5] = 1 / TAN; p[8] = (v.right - v.left) / v.w; p[9] = (v.top - v.bottom) / v.h; p[10] = (far + near) / (near - far); p[11] = -1; p[14] = 2 * far * near / (near - far);
  return p;
}
const viewOf = (c) => times(lens(c), looking(eyeOf(c), c.at));

// ---- A picture ----
let sharp = 1;
function draw() {
  const ratio = Math.min(devicePixelRatio || 1, 2) * sharp, w = Math.max(1, Math.round(canvas.clientWidth * ratio)), h = Math.max(1, Math.round(canvas.clientHeight * ratio));
  if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
  if (stale) laid();
  const view = viewOf(now), eye = eyeOf(now), seen = new Float32Array(12); trades.forEach((t, i) => { seen[i] = t.seen; });
  gl.viewport(0, 0, w, h); gl.clearColor(0.902, 0.925, 0.945, 1); gl.depthMask(true); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); gl.enable(gl.DEPTH_TEST); gl.depthFunc(gl.LEQUAL); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  const light = (p) => { gl.useProgram(p.p); gl.uniformMatrix4fv(p.at.view, false, view); gl.uniformMatrix4fv(p.at.sunView, false, sunView); gl.uniformMatrix4fv(p.at.skyView, false, skyViews); gl.uniform3fv(p.at.skyWay, skyWay.flat()); gl.uniform3fv(p.at.sunWay, sunWay); gl.uniform3fv(p.at.eye, eye); gl.uniform1i(p.at.sunMap, 0); gl.uniform1i(p.at.skyMap, 1); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, sunMap); gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D_ARRAY, skyMap); };
  const yardDrawn = (clear) => { light(ground); gl.uniform3fv(ground.at.middle, middle); gl.uniform1f(ground.at.reach, size * 12); gl.uniform1f(ground.at.clear, clear); gl.bindVertexArray(yard.v); gl.enable(gl.BLEND); gl.drawArrays(gl.TRIANGLES, 0, 6); };
  const lensed = lens(now), back = way(now), right = [Math.cos(now.yaw), 0, -Math.sin(now.yaw)], up = cross(back, right); gl.useProgram(air.p); gl.uniform3fv(air.at.right, right.map((x) => x / lensed[0])); gl.uniform3fv(air.at.up, up.map((x) => x / lensed[5]));
  gl.uniform3fv(air.at.ahead, add(add([-back[0], -back[1], -back[2]], right, lensed[8] / lensed[0]), up, lensed[9] / lensed[5])); gl.disable(gl.DEPTH_TEST); gl.disable(gl.BLEND); gl.bindVertexArray(yard.v); gl.drawArrays(gl.TRIANGLES, 0, 6); gl.enable(gl.DEPTH_TEST);
  if (!through) yardDrawn(1);
  light(house); gl.uniform1fv(house.at.seen, seen); gl.uniform1f(house.at.picked, picked.length ? picked[0] : -9); gl.uniform1f(house.at.picked2, picked.length > 1 ? picked[1] : -9); gl.uniform1f(house.at.ghost, 0); gl.uniform1f(house.at.over, 0);
  gl.bindVertexArray(faces.v); gl.disable(gl.BLEND); gl.enable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(1, 1); if (count.opaque) gl.drawElements(gl.TRIANGLES, count.opaque, gl.UNSIGNED_INT, 0); gl.disable(gl.POLYGON_OFFSET_FILL);
  gl.enable(gl.BLEND); if (count.clear) gl.drawElements(gl.TRIANGLES, count.clear, gl.UNSIGNED_INT, count.opaque * 4);
  const wire = (from, n, strong, over) => { if (!n) return; gl.useProgram(edge.p); gl.uniformMatrix4fv(edge.at.view, false, view); gl.uniform1fv(edge.at.seen, seen); gl.uniform1f(edge.at.strong, strong); gl.uniform1f(edge.at.lift, 0.00004); gl.uniform1f(edge.at.over, over); gl.uniform1f(edge.at.picked, picked.length ? picked[0] : -9); gl.uniform1f(edge.at.picked2, picked.length > 1 ? picked[1] : -9); gl.bindVertexArray(wires.v); gl.drawElements(gl.LINES, n, gl.UNSIGNED_INT, from * 4); };
  gl.depthMask(false);
  const fine = Math.max(0.10, Math.min(0.42, 9 / now.dist)); wire(0, count.lines, fine, 0);
  if (through) { yardDrawn(0.55); light(house); gl.uniform1f(house.at.ghost, 1); gl.bindVertexArray(faces.v); if (count.ghost) gl.drawElements(gl.TRIANGLES, count.ghost, gl.UNSIGNED_INT, (count.opaque + count.clear) * 4); wire(count.lines, count.faint, 0.20, 0); if (count.own) { light(house); gl.uniform1f(house.at.ghost, 2); gl.bindVertexArray(faces.v); gl.drawElements(gl.TRIANGLES, count.own, gl.UNSIGNED_INT, (count.opaque + count.clear + count.ghost) * 4); } }
  // What was picked is seen through whatever stands before it.
  if (picked.length) { gl.disable(gl.DEPTH_TEST); light(house); gl.uniform1f(house.at.ghost, 0); gl.uniform1f(house.at.over, 1); gl.bindVertexArray(faces.v); gl.drawElements(gl.TRIANGLES, count.opaque + count.clear + count.ghost + count.own, gl.UNSIGNED_INT, 0); wire(0, count.lines + count.faint, 1, 1); gl.enable(gl.DEPTH_TEST); }
  gl.depthMask(true); gl.bindVertexArray(null);
  // A ring round it on the picture, so that a small thing is found at once.
  const ring = el('ring'); if (!picked.length) { ring.hidden = true; return; }
  const spot = boxOf(picked.map((i) => parts[i])), span = [0, 1, 2, 3, 4, 5, 6, 7].map((i) => { const q = [i & 1 ? spot.hi[0] : spot.lo[0], i & 2 ? spot.hi[1] : spot.lo[1], i & 4 ? spot.hi[2] : spot.lo[2], 1], at = [0, 1, 3].map((row) => q.reduce((t, x, c) => t + x * view[c * 4 + row], 0)); return [(at[0] / at[2] + 1) / 2 * canvas.clientWidth, (1 - at[1] / at[2]) / 2 * canvas.clientHeight, at[2]]; });
  if (span.some((q) => q[2] <= 0)) { ring.hidden = true; return; }
  const x0 = Math.min(...span.map((q) => q[0])), x1 = Math.max(...span.map((q) => q[0])), y0 = Math.min(...span.map((q) => q[1])), y1 = Math.max(...span.map((q) => q[1])), wideOf = Math.max(x1 - x0, y1 - y0);
  ring.hidden = wideOf > 90; const side = Math.max(34, wideOf + 18); ring.style.width = ring.style.height = side + 'px'; ring.style.transform = `translate(${(x0 + x1 - side) / 2}px, ${(y0 + y1 - side) / 2}px)`;
}

// ---- Moving: everything eases, and nothing is drawn while nothing moves ----
let running = false, last = 0, slow = 0;
const wake = () => { if (!running) { running = true; last = 0; say('moving'); requestAnimationFrame(step); } };
function step(t) {
  const dt = last ? Math.min(0.05, (t - last) / 1000) : 0.016, real = last ? t - last : 0; last = t;
  if (!held.size) { goal.yaw += spin[0] * dt; goal.pitch += spin[1] * dt; spin = spin.map((s) => Math.abs(s) < 0.02 ? 0 : s * Math.exp(-dt * 4.5)); }
  goal.pitch = Math.max(-0.12, Math.min(1.52, goal.pitch));
  const k = calm.matches ? 1 : 1 - Math.exp(-dt * (held.size ? 26 : 7)); let off = 0;
  for (const f of ['yaw', 'pitch']) { const d = goal[f] - now[f]; now[f] += d * k; off = Math.max(off, Math.abs(d)); }
  const z = Math.log(goal.dist / now.dist); now.dist *= Math.exp(z * k); off = Math.max(off, Math.abs(z)); for (let i = 0; i < 3; i++) { const d = goal.at[i] - now.at[i]; now.at[i] += d * k; off = Math.max(off, Math.abs(d) / now.dist * 2); }
  trades.forEach((s) => { const to = s.on ? 1 : 0, d = to - s.seen; if (!d) return; s.seen = calm.matches || Math.abs(d) < 0.02 ? to : s.seen + Math.sign(d) * Math.min(Math.abs(d), dt * 5); if (s.seen === to && !to) stale = true; off = 1; });
  // A slow device draws fewer points while the house moves and all of them when it stops.
  slow = real > 45 ? Math.min(8, slow + 1) : Math.max(0, slow - 1); if (slow > 5) sharp = 0.6;
  const still = off < 0.0006 && !spin[0] && !spin[1] && !held.size; if (still) { sharp = 1; now = { ...goal, at: goal.at.slice() }; }
  draw(); if (still) { running = false; say('still'); } else requestAnimationFrame(step);
}
const go = (to) => { spin = [0, 0]; let turn = (to.yaw - now.yaw) % 6.283185; if (turn > Math.PI) turn -= 6.283185; if (turn < -Math.PI) turn += 6.283185; goal = { ...to, at: to.at.slice(), yaw: now.yaw + turn }; wake(); };
const home = () => { moved = false; go(HOME()); };

// ---- What is under a finger ----
function ray(x, y) {
  const r = canvas.getBoundingClientRect(), p = lens(now), back = way(now), right = [Math.cos(now.yaw), 0, -Math.sin(now.yaw)], up = cross(back, right), nx = (x - r.left) / r.width * 2 - 1, ny = 1 - (y - r.top) / r.height * 2;
  return { from: eyeOf(now), to: unit(add(add([-back[0], -back[1], -back[2]], right, (nx + p[8]) / p[0]), up, (ny + p[9]) / p[5])) };
}
function under_(x, y) {
  const { from, to } = ray(x, y); let best = null;
  parts.forEach((p, id) => {
    if (!onShow(p) || !p.count || glass(p) || p.kind === 'rooms') return;
    for (let k = p.from; k < p.from + p.count; k += 3) {
      const a = solid.slice(k * STRIDE, k * STRIDE + 3), e1 = sub(solid.slice((k + 1) * STRIDE, (k + 1) * STRIDE + 3), a), e2 = sub(solid.slice((k + 2) * STRIDE, (k + 2) * STRIDE + 3), a), h = cross(to, e2), d = dot(e1, h); if (Math.abs(d) < 1e-12) continue;
      const s = sub(from, a), u = dot(s, h) / d; if (u < 0 || u > 1) continue; const q = cross(s, e1), v = dot(to, q) / d; if (v < 0 || u + v > 1) continue; const t = dot(e2, q) / d; if (t > 0.01 && (!best || t < best.t)) best = { t, id };
    }
  });
  if (!best && to[1] < -0.001) { const t = (GROUND - from[1]) / to[1]; if (t > 0 && t < size * 6) return { t, id: -1, at: add(from, to, t) }; }
  return best && { ...best, at: add(from, to, best.t) };
}

// ---- A thing picked, in the house or in a list ----
const ONE = { walls: 'Wall', footings: 'Footing', 'pad footings': 'Pad footing', doors: 'Door', windows: 'Window', floors: 'Floor', rooms: 'Room', 'roof planes': 'Roof plane', ducts: 'Duct', pipes: 'Pipe', conduits: 'Conduit', cables: 'Cable', beams: 'Beam', posts: 'Post', fittings: 'Fitting', furnishings: 'Furnishing', fixtures: 'Fixture', 'pieces of equipment': 'Equipment' };
const rows = [...document.querySelectorAll('[data-at]')], partsAt = (row) => row.dataset.at.split(' ').flatMap((path) => { const own = parts.findIndex((p) => p.path === path); if (own >= 0) return [own]; const g = groups[path]; return g === undefined ? [] : parts.map((p, i) => (p.group === g && p.kind !== 'rooms' ? i : -1)).filter((i) => i >= 0); });
let from = null;
function pick(ids, row) {
  rows.forEach((r) => r.classList.toggle('on', r === row)); picked = ids.length <= 2 ? ids : [];
  const box = el('thing'); box.hidden = !ids.length; from = row || null;
  if (ids.length) {
    const p = parts[ids[0]], many = ids.length > 2; box.querySelector('b').textContent = row ? (row.querySelector('.where') && row.closest('.placed, .line') ? row.querySelector('.where') : row.querySelector('.what')).textContent : p.name;
    box.querySelector('span').textContent = [many ? '' : ONE[p.kind] || '', p.level].filter(Boolean).join(', ');
    if (!row) from = rows.find((r) => r.dataset.at.split(' ')[0] === p.path) || rows.find((r) => r.dataset.at.split(' ').includes(p.path)) || null;
    el('in-list').hidden = !from; if (!row && from) from.classList.add('on');
  }
  wake();
}
function flyTo(row) {
  const ids = partsAt(row); if (!ids.length) return;
  ids.forEach((i) => { trades[parts[i].trade].on = true; const l = levels.find((x) => x.path === parts[i].levelPath); if (l) l.on = true; });
  if (ids.length <= 2 && ids.some((i) => !SHELL.has(parts[i].trade)) && !through) seeThrough(true);
  stale = true; switches(); if (showOpen && !wide.matches) openShow(false); moved = true; pick(ids, row);
  const b = boxOf(ids.map((i) => parts[i])), mid = [(b.lo[0] + b.hi[0]) / 2, 0, (b.lo[2] + b.hi[2]) / 2], out = [mid[0] - middle[0], mid[2] - middle[2]];
  // From the side of the house it is on, so that it is not looked at through the whole of it.
  const yaw = Math.hypot(out[0], out[1]) > size * 0.12 ? Math.atan2(out[0], out[1]) + 0.35 : now.yaw; go(framed(b, yaw, 0.55, Math.max(9, size * 1.7)));
  if (!wide.matches) scrollTo({ top: 0, behavior: calm.matches ? 'auto' : 'smooth' });
}
rows.forEach((row) => { if (!partsAt(row).length) return; row.classList.add('go'); row.tabIndex = 0; row.setAttribute('role', 'button'); row.addEventListener('click', () => { if (!String(getSelection())) flyTo(row); }); row.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); flyTo(row); } }); });
el('let-go').addEventListener('click', () => pick([], null));
el('in-list').addEventListener('click', () => { if (!from) return; for (let d = from.closest('details'); d; d = d.parentElement.closest('details')) d.open = true; from.scrollIntoView({ block: 'center', behavior: calm.matches ? 'auto' : 'smooth' }); });

// ---- The switches ----
const show = el('show');
function openShow(on) { showOpen = on; show.hidden = !on; root.classList.toggle('show-open', on); el('open-show').setAttribute('aria-expanded', on); if (!wide.matches) { if (on) scrollTo({ top: 0 }); } else if (!moved) go(HOME()); }
// The key to the colours of the runs: what is in this house, shown while the runs can be seen.
const key = el('key');
told.lines.forEach((l, k) => { if (!parts.some((p) => p.line === k)) return; const s = document.createElement('span'), b = document.createElement('b'); b.style.background = `rgb(${l.rgb})`; s.dataset.line = k; s.append(b, l.name); key.append(s); });
const keyed = () => { [...key.children].forEach((s) => { s.hidden = !parts.some((p) => p.line === +s.dataset.line && onShow(p)); }); key.hidden = !through || [...key.children].every((s) => s.hidden); };
function seeThrough(on) { through = on; stale = true; el('through').setAttribute('aria-pressed', on); keyed(); wake(); }
const buttons = [];
const switchOf = (thing, name, after) => { const b = document.createElement('button'); b.type = 'button'; b.setAttribute('role', 'switch'); b.textContent = name; b.addEventListener('click', () => { thing.on = !thing.on; stale = true; if (picked.some((i) => !onShow(parts[i]))) pick([], null); switches(); wake(); }); show.append(b); buttons.push([b, thing]); void after; };
const switches = () => { buttons.forEach(([b, t]) => b.setAttribute('aria-checked', t.on)); keyed(); };
trades.forEach((t) => { if (t.any) switchOf(t, t.name); });
if (levels.length > 1) { const h = document.createElement('h2'); h.textContent = 'Levels'; show.append(h); levels.forEach((l) => { const name = l.name.charAt(0).toUpperCase() + l.name.slice(1); switchOf(l, trades.some((t) => t.any && t.name.toLowerCase() === name.toLowerCase()) ? name + ' level' : name); }); }
switches();
el('open-show').addEventListener('click', () => openShow(!showOpen)); el('through').addEventListener('click', () => seeThrough(!through)); el('whole').addEventListener('click', () => { pick([], null); home(); });

// ---- The hand ----
const held = new Map(); let pinch = null, down = null, tapped = null, trail = [];
const pan = (dx, dy) => { const k = 2 * TAN * goal.dist / canvas.clientHeight, back = way(goal), right = [Math.cos(goal.yaw), 0, -Math.sin(goal.yaw)], up = cross(back, right); goal.at = add(add(goal.at, right, -dx * k), up, dy * k); keep(); };
const keep = () => { for (let i = 0; i < 3; i++) goal.at[i] = Math.max(all.lo[i] - size, Math.min(all.hi[i] + size, goal.at[i])); goal.dist = Math.max(1.2, Math.min(size * 9, goal.dist)); };
const zoom = (by, x, y) => { const was = goal.dist, hit = under_(x, y); goal.dist *= by; keep(); const k = goal.dist / was; if (hit && by < 1) goal.at = add(hit.at, sub(goal.at, hit.at), k); keep(); moved = true; wake(); };
const two = () => { const [a, b] = [...held.values()]; return { d: Math.hypot(a.x - b.x, a.y - b.y) || 1, x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 }; };
canvas.addEventListener('pointerdown', (e) => { canvas.setPointerCapture(e.pointerId); held.set(e.pointerId, { x: e.clientX, y: e.clientY }); spin = [0, 0]; trail = []; down = held.size === 1 ? { x: e.clientX, y: e.clientY, t: e.timeStamp, far: false } : null; pinch = held.size === 2 ? two() : null; });
canvas.addEventListener('pointermove', (e) => {
  const was = held.get(e.pointerId); if (!was) return; const dx = e.clientX - was.x, dy = e.clientY - was.y; held.set(e.pointerId, { x: e.clientX, y: e.clientY });
  if (down && Math.hypot(e.clientX - down.x, e.clientY - down.y) > 7) down.far = true;
  if (held.size === 1 && (!down || down.far)) { if (e.shiftKey || e.buttons & 6) pan(dx, dy); else { goal.yaw -= dx * 0.0062; goal.pitch += dy * 0.0052; trail.push([e.timeStamp, dx, dy]); trail = trail.filter((p) => e.timeStamp - p[0] < 90); } moved = true; wake(); }
  if (held.size === 2 && pinch) { const n = two(); goal.dist *= pinch.d / n.d; pan(n.x - pinch.x, n.y - pinch.y); pinch = n; moved = true; wake(); }
});
const up = (e) => {
  if (!held.delete(e.pointerId)) return; pinch = null;
  if (e.type === 'pointerup' && down && !down.far && e.timeStamp - down.t < 500) {
    const near = tapped && e.timeStamp - tapped.t < 380 && Math.hypot(e.clientX - tapped.x, e.clientY - tapped.y) < 30;
    if (near) { tapped = null; pick([], null); home(); } else { tapped = { x: e.clientX, y: e.clientY, t: e.timeStamp }; const hit = under_(e.clientX, e.clientY); pick(hit && hit.id >= 0 ? [hit.id] : [], null); }
  } else if (trail.length > 1 && !calm.matches) { const span = Math.max(16, trail[trail.length - 1][0] - trail[0][0]) / 1000, sum = trail.reduce((s, p) => [s[0] + p[1], s[1] + p[2]], [0, 0]); if (e.timeStamp - trail[trail.length - 1][0] < 60) spin = [Math.max(-5, Math.min(5, -sum[0] * 0.0062 / span)), Math.max(-3, Math.min(3, sum[1] * 0.0052 / span))]; }
  trail = []; down = null; wake();
};
canvas.addEventListener('pointerup', up); canvas.addEventListener('pointercancel', up); canvas.addEventListener('contextmenu', (e) => e.preventDefault());
canvas.addEventListener('wheel', (e) => { e.preventDefault(); zoom(Math.exp(Math.max(-90, Math.min(90, e.deltaY * (e.deltaMode ? 30 : 1))) * (e.ctrlKey ? 0.011 : 0.0028)), e.clientX, e.clientY); }, { passive: false });
canvas.addEventListener('keydown', (e) => { const turn = { ArrowLeft: [-0.2, 0], ArrowRight: [0.2, 0], ArrowUp: [0, 0.12], ArrowDown: [0, -0.12] }[e.key]; if (turn) { goal.yaw += turn[0]; goal.pitch += turn[1]; moved = true; } else if (e.key === '+' || e.key === '=') { goal.dist *= 0.8; keep(); moved = true; } else if (e.key === '-') { goal.dist *= 1.25; keep(); moved = true; } else if (e.key === 'Home' || e.key === '0') home(); else return; e.preventDefault(); wake(); });
document.addEventListener('keydown', (e) => { if (e.key !== 'Escape') return; if (showOpen) openShow(false); else pick([], null); });
new ResizeObserver(() => { if (!moved) { goal = HOME(); now = { ...goal, at: goal.at.slice() }; } wake(); }).observe(canvas);
canvas.addEventListener('webglcontextlost', () => { root.classList.remove('has-house'); el('tools').hidden = true; el('thing').hidden = true; });

try { draw(); if (gl.getError()) throw new Error('not drawn'); } catch (why) { return; }
root.classList.add('has-house'); el('tools').hidden = false; el('through').setAttribute('aria-pressed', through); keyed(); void main; wake();
})();
