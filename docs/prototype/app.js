/* Lazboring interactive prototype — all state lives in memory (S). */
'use strict';

/* ---------- helpers ---------- */
const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => [...r.querySelectorAll(s)];
const esc = s => String(s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const fmt = n => Math.round(n).toLocaleString('en-US');
const ic = (n, s = '', st = '') => `<i class="ic ${s} i-${n}"${st ? ` style="${st}"` : ''}></i>`;
const A = (a, d = '') => `data-a="${a}" ${d} role="button" tabindex="0"`;
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
let uid = 100;

const NOW = new Date();
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const DAYS = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];
const dateLabel = () => `${DAYS[NOW.getDay()]} · ${NOW.getDate()} ${MONTHS[NOW.getMonth()]}`;
const addDays = (d, n) => { const x = new Date(d); x.setDate(x.getDate() + n); return x; };
const dFmt = d => `${d.getDate()} ${MONTHS[d.getMonth()]} ${d.getFullYear()}`;
const fmtTime = m => { m = ((m % 1440) + 1440) % 1440; const h = Math.floor(m / 60), mm = m % 60; return `${h % 12 || 12}:${String(mm).padStart(2, '0')} ${h < 12 ? 'AM' : 'PM'}`; };

/* ---------- accent colours ---------- */
const ACCENTS = {
  Ember: ['#d9702d', '#c4601f', '#e07a38', '#e8854a'],
  Ocean: ['#3b8fd9', '#2c78bd', '#4a9de3', '#68b1ee'],
  Moss: ['#3fae7c', '#2f9468', '#4dbd8a', '#6fd0a2'],
  Rose: ['#d9577a', '#c24467', '#e2668a', '#ec82a0'],
  Violet: ['#8d6be0', '#7653c9', '#9d7ee8', '#b59cf0']
};
function applyAccent(name) {
  const [a, ad, al, all] = ACCENTS[name], r = document.documentElement.style;
  r.setProperty('--a', a); r.setProperty('--ad', ad); r.setProperty('--al', al); r.setProperty('--all', all);
  r.setProperty('--ar', [1, 3, 5].map(i => parseInt(a.slice(i, i + 2), 16)).join(','));
}

/* ---------- state ---------- */
function initialState() {
  return {
    view: { name: 'splash' }, stack: [], tab: 'home',
    user: { name: 'Sam' },
    goalsTab: 'active', targetsTab: 'today', statsRange: 'month', statsSel: null,
    prefs: { reminders: true, haptics: true, sync: false, strict: true },
    accent: 'Ember', defLen: 30,
    stepGoal: 8000, height: 172, steps: 6482, counting: true, reached: false,
    bikeKm: 12.4, floors: 14, riding: false, rideKm: 0, rideSec: 0,
    best: 21, daysDone: 47, won: 2,
    challenges: [
      { id: 1, name: '30-day discipline', len: 30, day: 12, streak: 12, doneToday: false, tone: 'acc',
        rules: [{ t: 'Wake up before 6:30', done: true }, { t: 'Cold shower', done: true }, { t: 'Read for 30 minutes', done: true }, { t: 'No sugar today', done: false }, { auto: 'steps', done: false }] },
      { id: 2, name: 'No sugar', len: 14, day: 9, streak: 9, doneToday: true, tone: 'ok', rules: [{ t: 'No added sugar', done: true }] },
      { id: 3, name: 'Read 20 pages', len: 60, day: 5, streak: 5, doneToday: false, tone: 'acc', rules: [{ t: 'Read 20 pages', done: false }] }
    ],
    journal: [{ mood: 'Focused', text: 'Felt sharp after the cold shower. Skipped the late snack without thinking about it.', when: 'Yesterday' }],
    targets: [
      { id: 1, name: 'Morning run', cat: 'Fitness', min: 390, done: true, when: 'today' },
      { id: 2, name: 'Plan the week', cat: 'Work', min: 480, done: true, when: 'today' },
      { id: 3, name: 'Deep work block', cat: 'Work', min: 600, done: false, when: 'today' },
      { id: 4, name: 'Call Mom', cat: 'Personal', min: 1080, done: false, when: 'today' },
      { id: 5, name: 'Evening stretch', cat: 'Fitness', min: 1290, done: false, when: 'today' },
      { id: 6, name: 'Dentist appointment', cat: 'Personal', min: 960, done: false, when: 'up', label: 'Tomorrow' },
      { id: 7, name: 'Long bike ride', cat: 'Fitness', min: 420, done: false, when: 'up', label: 'Saturday' },
      { id: 8, name: 'Weekly review', cat: 'Work', min: 540, done: false, when: 'up', label: 'Sunday' },
      { id: 9, name: 'Meal prep', cat: 'Personal', min: 1020, done: true, when: 'past', label: 'Yesterday' },
      { id: 10, name: 'Inbox zero', cat: 'Work', min: 900, done: true, when: 'past', label: 'Yesterday' }
    ],
    reminders: [
      { id: 1, min: 390, msg: 'Wake up and start your rules', on: true },
      { id: 2, min: 780, msg: 'Midday check-in', on: true },
      { id: 3, min: 1080, msg: 'Evening walk', on: false },
      { id: 4, min: 1290, msg: "Finish today's rules before midnight", on: true }
    ],
    auth: { id: '', user: '', email: '', pw: '', keep: true, plan: 1, show: false, err: {} },
    sheet: null, sheetState: {}
  };
}
let S = initialState();
const feat = () => S.challenges[0];
const isDone = r => r.auto ? S.steps >= S.stepGoal : r.done;
const ruleText = r => r.auto ? `Walk ${fmt(S.stepGoal)} steps` : r.t;
const doneCount = c => c.rules.filter(isDone).length;
const allDone = c => c.rules.length > 0 && doneCount(c) === c.rules.length;
const stride = () => S.height * 0.415 / 100000; // km per step
const walkKm = () => S.steps * stride();
const MS_NAMES = { 7: 'First week', 14: 'Two weeks', 21: 'Three weeks', 30: 'Thirty days', 60: 'Two months', 90: 'Ninety days' };
function milestones(c) {
  const m = [7, 14, 21, 30, 60, 90].filter(x => x < c.len);
  m.push(c.len);
  return m.map(d => ({ d, name: d === c.len ? 'Finish line' : MS_NAMES[d] }));
}

/* ---------- ui bits ---------- */
function ring(pct, size, thick, color = 'var(--all)', glow = true, inner = '', id = '') {
  const p = clamp(pct, 0, 100);
  const m = `radial-gradient(farthest-side, transparent calc(100% - ${thick + 1}px), #000 calc(100% - ${thick}px))`;
  return `<div style="position:relative;width:${size}px;height:${size}px;flex:none"><div ${id ? `id="${id}"` : ''} style="position:absolute;inset:0;border-radius:50%;background:conic-gradient(${color} 0 ${p}%, rgba(255,255,255,.08) 0);-webkit-mask:${m};mask:${m}${glow ? ';filter:drop-shadow(0 0 8px rgba(var(--ar),.42))' : ''}"></div>${inner}</div>`;
}
const header = (title, left, right) => `<div class="row" style="gap:10px;padding:4px 0 6px">${left}<div class="sp" style="text-align:center;font-size:17px;font-weight:600">${esc(title)}</div>${right}</div>`;
const backBtn = `<div class="ibtn" ${A('back')} aria-label="Back">${ic('back')}</div>`;
const tog = (on, a, d = '') => `<div class="tog${on ? ' on' : ''}" ${A(a, d)} aria-pressed="${on}"></div>`;
const chk = (on, a, d, st = '') => `<div class="chk${on ? ' on' : ''}" ${A(a, d)} style="${st}">${ic('ok', 's16')}</div>`;
const seg = (items, cur, a) => `<div class="seg">${items.map(([k, l]) => `<span class="${k === cur ? 'on' : ''}" ${A(a, `data-v="${k}"`)}>${l}</span>`).join('')}</div>`;
const strike = 'color:#8a8a90;text-decoration:line-through;text-decoration-color:rgba(138,138,144,.5)';

/* ---------- screens ---------- */
const V = {};

V.splash = () => `<div class="splash"><div class="logo"><img class="wordmark" src="wordmark.png" alt="lazboring"><div class="row" style="gap:14px"><span class="ln"></span><span style="font-size:10.5px;font-weight:600;letter-spacing:.42em;color:#b4b4b9;padding-left:.42em">DISCIPLINE TRACKER</span><span class="ln"></span></div></div></div>`;

const FEAT = [['list', 'Daily rules', ''], ['fire', 'Streaks', 'color:var(--al)'], ['shield', 'Strict mode', '']];
const PLANS = [['7', 'days'], ['30', 'days'], ['90', 'days'], ['∞', 'Lifetime']];
const TYPOS = { 'gmial.com': 'gmail.com', 'gamil.com': 'gmail.com', 'gmail.con': 'gmail.com', 'hotmial.com': 'hotmail.com', 'yaho.com': 'yahoo.com', 'outlok.com': 'outlook.com' };
const suggestFor = v => { const m = /^(.+)@(.+)$/.exec(v.trim().toLowerCase()); return m && TYPOS[m[2]] ? m[1] + '@' + TYPOS[m[2]] : ''; };
const strength = p => !p ? 0 : Math.max(1, Math.min(4, (p.length >= 8) + (/[a-z]/.test(p) && /[A-Z]/.test(p)) + /\d/.test(p) + (/[^A-Za-z0-9]/.test(p) || p.length >= 12)));
function field(k, title, hint, icon, type = 'text') {
  const a = S.auth, e = a.err[k];
  return `<div class="fg"><div class="lbl" style="letter-spacing:.1em">${title}</div><div class="field${e ? ' bad' : ''}" id="f-${k}">${ic(icon, 's18', 'color:#85858b')}<input data-f="${k}" id="in-${k}" type="${type}" placeholder="${hint}" value="${esc(a[k])}" autocomplete="off" autocapitalize="none" spellcheck="false">${k === 'pw' ? `<span class="mut sm" ${A('showPw')} id="pwEye" style="font-weight:600;padding:6px 2px">${a.show ? 'Hide' : 'Show'}</span>` : ''}</div>${e ? `<div class="bad sm" style="margin:2px 2px 0">${e}</div>` : ''}${k === 'email' || k === 'id' ? `<div id="sug-${k}">${sugHTML(k)}</div>` : ''}</div>`;
}
const sugHTML = k => { const s = suggestFor(S.auth[k]); return s ? `<a class="lnk sm" ${A('suggest', `data-k="${k}" data-v="${esc(s)}"`)}>Did you mean ${esc(s)}?</a>` : ''; };
V.login = () => {
  const m = S.loginMode || 'login', a = S.auth, st = strength(a.pw), plan = a.plan;
  const lines = `<span class="ln"></span>`;
  return `<div class="scr lg"><div class="lg-bg"></div><div class="lg-in">
  <img class="wordmark" src="wordmark.png" alt="lazboring">
  <div class="row" style="justify-content:center;gap:14px;margin-top:10px"><span class="ln"></span><span style="font-size:10.5px;font-weight:600;letter-spacing:.42em;color:#b4b4b9;padding-left:.42em">DISCIPLINE TRACKER</span><span class="ln"></span></div>
  ${m === 'login' ? `<div class="feats">${FEAT.map(([i, t, c], k) => `${k ? '<i class="vl"></i>' : ''}<div>${ic(i, 's20', c || 'color:#d0d0d4')}<span>${t}</span></div>`).join('')}</div>` : ''}
  <div class="glass"><div class="glass-top"></div>
  <div style="text-align:center"><h1 style="font-size:${m === 'login' ? 30 : 25}px;font-weight:700;letter-spacing:-.02em;line-height:1.15">${m === 'login' ? 'Welcome back.' : m === 'signup' ? 'Start your challenge.' : 'Reset your password.'}</h1>
  <div style="color:#b8b8bd;font-size:14px;margin-top:6px">${m === 'login' ? 'Log in to keep your streak alive.' : m === 'signup' ? 'Create your account. It takes under a minute.' : 'Enter your email and we’ll send a reset link.'}</div></div>
  ${m !== 'reset' ? `<div class="stack" style="gap:9px"><div class="row" style="justify-content:center;gap:14px"><span class="ln acc2"></span><span style="font-size:16px;font-weight:800;color:#f2f2f3">Choose your commitment</span><span class="ln acc2"></span></div>
  <div class="well plan"><i class="hl" style="transform:translateX(${plan * 100}%)"></i>${PLANS.map(([n, l], i) => `<div class="${i === plan ? 'on' : ''}" ${A('plan', `data-v="${i}"`)} aria-label="${l === 'Lifetime' ? 'Lifetime' : n + ' days'}"><b style="font-size:${i === 3 ? 20 : 17}px">${n}</b><small>${l}</small></div>`).join('')}</div></div>
  <div class="seg2"><i style="transform:translateX(${m === 'signup' ? 100 : 0}%)"></i><span class="${m === 'login' ? 'on' : ''}" ${A('loginMode', 'data-v="login"')}>Log in</span><span class="${m === 'signup' ? 'on' : ''}" ${A('loginMode', 'data-v="signup"')}>Create account</span></div>` : ''}
  ${m === 'login' ? field('id', 'Email or username', 'you@example.com', 'mail') : ''}
  ${m === 'signup' ? field('user', 'Username', 'yourname', 'user') : ''}
  ${m !== 'login' ? field('email', 'Email', 'you@example.com', 'mail') : ''}
  ${m !== 'reset' ? field('pw', 'Password', m === 'signup' ? 'Create a password' : 'Enter your password', 'lock', a.show ? 'text' : 'password') : ''}
  ${m === 'signup' ? `<div class="stack" style="gap:6px"><div class="row" style="gap:6px">${[0, 1, 2, 3].map(k => `<i class="sbar" data-k="${k}" style="background:${k >= st ? '#2a2a2e' : ['', '#e07a8e', '#ffc27a', 'var(--al)', '#52b78e'][st]}"></i>`).join('')}<span class="mut sm" id="stTxt" style="width:56px;text-align:right">${['', 'Weak', 'Fair', 'Good', 'Strong'][st]}</span></div><div style="color:#b8b8bd;font-size:12.5px">At least 8 characters.</div></div>` : ''}
  ${m === 'login' ? `<div class="row" style="height:28px"><div class="row sp" ${A('keep')} style="gap:10px"><div class="keep${a.keep ? ' on' : ''}">${ic('ok', 's16')}</div><span style="font-size:14px;color:#d0d0d4">Keep me logged in</span></div><a class="lnk" ${A('loginMode', 'data-v="reset"')} style="font-size:14px">Forgot password?</a></div>` : ''}
  <button class="btn go" ${A('authSubmit')}>${m === 'login' ? 'Log in' : m === 'signup' ? 'Create account' : 'Send reset link'}${ic('arrow', 's18')}</button>
  ${m === 'reset' ? `<a class="lnk" ${A('loginMode', 'data-v="login"')} style="text-align:center;font-size:14px">Back to log in</a>` : `<div class="row" style="gap:14px"><i class="fade-l"></i><span style="color:#b8b8bd;font-size:13px">or</span><i class="fade-r"></i></div>
  <div class="row" style="gap:10px"><button class="soc" ${A('google')}><b class="gdot">G</b>Google</button><button class="soc" ${A('guest')}>${ic('user', 's20')}Guest</button></div>`}
  ${m !== 'signup' ? `<div class="runline"><i class="base"></i><i class="fill"></i>${[0, 1, 2].map(k => `<i class="node" style="left:${k * 50}%"></i>`).join('')}<i class="runner"></i></div>` : ''}
  <div style="text-align:center;font-size:12px;color:#b8b8bd;line-height:1.7">By continuing, you agree to lazboring’s<br><a class="lnk" style="color:#d0d0d4" ${A('legal', 'data-v="terms"')}>Terms</a> and <a class="lnk" style="color:#d0d0d4" ${A('legal', 'data-v="privacy"')}>Privacy Policy</a></div>
  </div></div></div>`;
};

V.home = () => {
  const c = feat();
  const pct = c ? Math.round(c.day / c.len * 100) : 0;
  const sp = Math.round(clamp(S.steps / S.stepGoal * 100, 0, 100));
  const left = Math.max(0, S.stepGoal - S.steps);
  let h = `<div class="scr"><div class="pad stack" style="padding-top:20px;padding-bottom:130px;gap:12px">
  <div class="row" style="gap:10px;padding:4px 0 6px"><div class="sp"><div class="eyebrow">${dateLabel()}</div><h1 class="h1" style="margin-top:6px">${greeting()}, ${esc(S.user.name)}</h1></div>
  <div class="ibtn" ${A('openReminders')} aria-label="Reminders">${ic('bell', 's20')}</div><div class="av" ${A('tab', 'data-v="profile"')}>${esc(S.user.name.charAt(0).toUpperCase() || 'S')}</div></div>`;
  if (c) {
    h += `<div class="panel hot row" ${A('openDetail', `data-id="${c.id}"`)} style="gap:16px;padding:18px">
    ${ring(pct, 104, 9, 'var(--all)', true, `<div style="position:absolute;inset:0;display:flex;flex-direction:column;align-items:center;justify-content:center"><div class="num" style="font-size:34px;font-weight:700;letter-spacing:-.03em;line-height:1">${c.day}</div><div class="mut sm" style="margin-top:2px">of ${c.len} days</div></div>`)}
    <div class="sp stack" style="gap:6px"><div class="row" style="gap:8px"><div class="h2 sp">${esc(c.name)}</div><span class="tag">Builder</span></div>
    <div class="mut sm">${S.prefs.strict ? 'Strict mode · one missed rule restarts Day 1' : 'Flexible mode · a missed day keeps your streak'}</div>
    <div class="bar" style="margin-top:6px"><i style="width:${pct}%"></i></div><div class="row mut sm num"><span class="sp">${pct}% done</span><span>${c.len - c.day} days left</span></div></div></div>`;
  } else {
    h += `<div class="panel hot stack" style="align-items:center;text-align:center;gap:10px;padding:26px 18px"><div class="h2">No active challenge</div><div class="mut md">Start one and your rules, streak and milestones appear here.</div><button class="btn sm" style="width:auto;padding:0 22px" ${A('sheet', 'data-v="newChallenge"')}>${ic('plus', 's18')}Start a challenge</button></div>`;
  }
  /* step counter */
  h += `<div class="panel stack" style="gap:14px"><div class="row"><div class="h2 sp">Step counter</div>
  <span class="dot" id="liveDot" style="background:${S.counting ? '#52b78e' : '#8a8a90'};box-shadow:0 0 0 4px ${S.counting ? 'rgba(82,183,142,.18)' : 'rgba(138,138,144,.15)'}"></span>
  <span class="sm" id="liveTxt" style="margin-left:8px;font-weight:600;color:${S.counting ? '#52b78e' : '#a1a1a6'}">${S.counting ? 'Counting live' : 'Paused'}</span></div>
  <div class="row" style="gap:18px">
  <div ${A('sheet', 'data-v="stepGoal"')}>${ring(sp, 132, 12, 'var(--all)', true, `<div style="position:absolute;inset:0;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:2px">${ic('walk', 's20 acc')}<div class="num" id="stepNum" style="font-size:27px;font-weight:700;letter-spacing:-.02em">${fmt(S.steps)}</div><div class="sm acc">of ${fmt(S.stepGoal)} · edit</div></div>`, 'stepRing')}</div>
  <div class="sp stack" style="gap:12px">
  <div class="row" style="gap:10px"><div class="ibtn" style="width:34px;height:34px;color:#52b78e">${ic('walk', 's18')}</div><div><div class="mut sm">Walk</div><div class="num" id="walkKm" style="font-weight:600;font-size:15px">${walkKm().toFixed(1)} km</div></div></div>
  <div class="row" style="gap:10px"><div class="ibtn" style="width:34px;height:34px;color:var(--al)">${ic('cyc', 's18')}</div><div><div class="mut sm">Bike</div><div class="num" id="bikeKm" style="font-weight:600;font-size:15px">${(S.bikeKm + S.rideKm).toFixed(1)} km</div></div></div>
  <div class="row" style="gap:10px"><div class="ibtn" style="width:34px;height:34px;color:#8fa6c4">${ic('stairs', 's18')}</div><div><div class="mut sm">Stairs</div><div class="num" id="floorsN" style="font-weight:600;font-size:15px">${S.floors} floors</div></div></div></div></div>
  <div class="row md num"><span class="acc sp" id="stepPct" style="font-weight:600">${sp}% of goal</span><span class="mut" id="stepLeft">${left ? fmt(left) + ' steps to go' : 'Goal reached 🎉'}</span></div>
  <button class="btn" ${A('toggleCount')}>${ic(S.counting ? 'pause' : 'play', 's18')}${S.counting ? 'Pause counting' : 'Resume counting'}</button>
  <div class="row" style="gap:8px"><div class="chip sp${S.riding ? ' on' : ''}" ${A('ride')} id="rideBtn" style="height:40px;border-radius:14px">${ic('cyc', 's18')}${rideLabel()}</div>
  <div class="chip" ${A('floor', 'data-d="-1"')} style="height:40px;width:46px;border-radius:14px" aria-label="Remove floor">−</div><div class="chip on" ${A('floor', 'data-d="1"')} style="height:40px;border-radius:14px">+ Floor</div></div>
  <p class="mut sm" style="line-height:1.5;margin:0">Steps come from your phone's motion sensor while the app is open (simulated in this prototype). Walk distance uses a ${(S.height * 0.415).toFixed(0)} cm stride. Bike distance is measured by GPS. Stairs are logged by hand.</p>
  <div class="row" ${A('sheet', 'data-v="height"')}><span class="acc md" style="font-weight:600">Set height · ${S.height} cm</span><span class="sp"></span>${ic('ch', 's16 mut')}</div></div>`;
  if (c) {
    const next = milestones(c).filter(m => m.d > c.day).slice(0, 3);
    if (next.length) h += `<div class="panel stack" style="gap:14px"><div class="row"><div class="h2 sp">Next milestones</div><span class="mut sm">${next.length} ahead</span></div>${next.map(m => `<div class="stack" style="gap:8px"><div class="row md"><span class="sp lab" style="font-weight:500">Day ${m.d} · ${m.name}</span><span class="mut num">${m.d - c.day} days left</span></div><div class="bar"><i style="width:${Math.round(c.day / m.d * 100)}%"></i></div></div>`).join('')}</div>`;
    const tile = (l, v, u, icon) => `<div class="panel" style="padding:14px;height:100px;position:relative"><div class="mut sm">${l}</div><div class="row num" style="position:absolute;left:14px;bottom:12px;align-items:baseline;gap:4px"><span style="font-size:30px;font-weight:700;letter-spacing:-.03em">${v}</span><span class="mut md">${u}</span></div>${icon}</div>`;
    h += `<div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px">
    ${tile('Current streak', c.streak, 'days', ic('fire', 's20 acc', 'position:absolute;right:14px;top:14px'))}
    ${tile('Best streak', Math.max(S.best, c.streak), 'days', ic('trophy', 's20', 'position:absolute;right:14px;top:14px;color:#e0b252'))}
    ${tile('Completion', 94, '%', ic('ok', 's20 ok', 'position:absolute;right:14px;top:14px'))}
    ${tile('Days left', c.len - c.day, 'days', ic('cal', 's20', 'position:absolute;right:14px;top:14px;color:#8fa6c4'))}</div>`;
    h += `<div class="panel warn row" style="gap:12px;padding:14px 16px"><div class="ibtn" style="color:#e07a8e;background:rgba(224,122,142,.1);border-color:rgba(224,122,142,.3)">${ic('clk', 's20')}</div>
    <div class="sp"><div style="font-weight:600;font-size:14px">Today ends in</div><div class="mut sm">${S.prefs.strict ? 'Strict mode: a missed rule restarts Day 1' : 'Flexible mode: missed days keep your streak'}</div></div><div class="num bad" id="countdown" style="font-weight:700;font-size:16px">${countdown()}</div></div>`;
    h += `<div class="panel stack" style="gap:4px"><div class="row" style="margin-bottom:6px"><div class="h2 sp">Today's rules</div><span class="mut md num">${doneCount(c)} of ${c.rules.length}</span></div>
    <div class="bar" style="margin-bottom:8px"><i style="width:${c.rules.length ? doneCount(c) / c.rules.length * 100 : 0}%"></i></div>
    ${c.rules.length ? c.rules.map((r, i) => `${i ? '<div class="hair"></div>' : ''}<div class="row" ${A('toggleRule', `data-id="${c.id}" data-i="${i}"`)} style="gap:12px;height:46px"><div class="chk${isDone(r) ? ' on' : ''}">${ic('ok', 's16')}</div><span class="sp" style="font-size:15px;${isDone(r) ? strike : ''}">${esc(ruleText(r))}</span></div>`).join('') : '<div class="empty">No rules yet. Add some in the challenge.</div>'}
    <div style="height:10px"></div>${completeBtn(c)}</div>`;
  }
  h += `<div class="panel stack" style="gap:10px"><div class="row"><div class="h2 sp">Discipline trend</div><span class="row acc md" ${A('tab', 'data-v="stats"')} style="font-weight:600;gap:2px">Details${ic('ch', 's16')}</span></div>
  <svg viewBox="0 0 330 120" width="100%" style="display:block" role="img" aria-label="Discipline score rising over the last 12 days"><defs><linearGradient id="ga" x1="0" y1="0" x2="0" y2="1"><stop offset="0" style="stop-color:var(--al);stop-opacity:.5"/><stop offset="1" style="stop-color:var(--al);stop-opacity:0"/></linearGradient></defs>
  <g stroke="rgba(255,255,255,.06)"><path d="M0 20H330M0 60H330M0 100H330"/></g>
  <path d="M0 78 L30 70 L60 74 L90 56 L120 60 L150 46 L180 52 L210 38 L240 42 L270 30 L300 34 L330 22 L330 120 L0 120Z" fill="url(#ga)"/>
  <path d="M0 78 L30 70 L60 74 L90 56 L120 60 L150 46 L180 52 L210 38 L240 42 L270 30 L300 34 L330 22" fill="none" style="stroke:var(--all)" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M270 30V120" style="stroke:var(--al);opacity:.5" stroke-dasharray="3 3"/><circle cx="270" cy="30" r="5" style="fill:var(--all)" stroke="#141416" stroke-width="2.5"/></svg>
  <div class="mut sm" style="text-align:center">Dec 15 · score 88</div></div>`;
  const j = S.journal[0];
  h += `<div class="panel stack" style="gap:12px"><div class="row"><div class="h2 sp">Journal</div><span class="acc md" ${A('sheet', 'data-v="journal"')} style="font-weight:600">+ Write</span></div>
  ${j ? `<div class="well" style="padding:12px 14px"><div class="md lab" style="line-height:1.5">${esc(j.text || '(No note)')}</div><div class="mut sm" style="margin-top:6px">${j.when} · ${j.mood}</div></div>` : '<div class="well empty">No entries yet. Tap “+ Write” to add your first one.</div>'}</div>`;
  return h + '</div></div>';
};

function greeting() { const h = new Date().getHours(); return h < 12 ? 'Good morning' : h < 18 ? 'Good afternoon' : 'Good evening'; }
function countdown() {
  const n = new Date(), e = new Date(n); e.setHours(24, 0, 0, 0);
  let s = Math.floor((e - n) / 1000); const p = x => String(x).padStart(2, '0');
  return `${p(Math.floor(s / 3600))}:${p(Math.floor(s % 3600 / 60))}:${p(s % 60)}`;
}
function rideLabel() { if (!S.riding) return 'Start bike ride'; const m = Math.floor(S.rideSec / 60), s = S.rideSec % 60; return `Stop ride · ${S.rideKm.toFixed(2)} km · ${m}:${String(s).padStart(2, '0')}`; }
function completeBtn(c) {
  if (c.doneToday) return `<button class="btn off" ${A('toast', 'data-m="Day complete. Untick a rule to undo."')}>${ic('ok', 's18')}Day complete · see you tomorrow</button>`;
  if (allDone(c)) return `<button class="btn" ${A('completeDay', `data-id="${c.id}"`)}>${ic('ok', 's18')}Complete day ${c.day + 1}</button>`;
  return `<button class="btn off" ${A('toast', `data-m="${c.rules.length ? c.rules.length - doneCount(c) + ' rule(s) left today' : 'Add a rule first'}"`)}>Finish all rules to complete the day</button>`;
}

V.goals = () => {
  const act = S.goalsTab === 'active', c = feat();
  let h = `<div class="scr"><div class="pad stack" style="padding-top:20px;padding-bottom:130px">
  <div class="row" style="gap:10px;padding:4px 0 6px"><div class="sp"><div class="eyebrow">${act ? 'Your challenges' : 'Find your next one'}</div><h1 class="h1" style="margin-top:6px">Goals</h1></div><div class="ibtn acc" ${A('sheet', 'data-v="newChallenge"')} aria-label="New challenge">${ic('plus', 's20')}</div></div>
  ${seg([['active', 'Active'], ['explore', 'Explore']], S.goalsTab, 'goalsTab')}`;
  if (act) {
    if (!S.challenges.length) return h + `<div class="panel hot stack" style="align-items:center;text-align:center;gap:10px;padding:28px 18px;margin-top:6px"><div class="h2">No active challenges</div><div class="mut md">Pick one from Explore or create your own.</div><button class="btn sm" style="width:auto;padding:0 22px" ${A('sheet', 'data-v="newChallenge"')}>${ic('plus', 's18')}New challenge</button></div></div></div>`;
    const pct = Math.round(c.day / c.len * 100);
    h += `<div class="panel hot row" ${A('openDetail', `data-id="${c.id}"`)} style="gap:14px;padding:18px;margin-top:4px"><div class="sp stack" style="gap:6px"><div class="eyebrow acc">Featured</div><div style="font-size:22px;font-weight:700;letter-spacing:-.02em">${esc(c.name)}</div><div class="mut md">${S.prefs.strict ? 'Strict mode' : 'Flexible mode'} · ${c.len - c.day} days left</div><div class="bar" style="margin-top:8px"><i style="width:${pct}%"></i></div></div>
    ${ring(pct, 84, 9, 'var(--all)', true, `<div class="num acc" style="position:absolute;inset:0;display:grid;place-items:center;font-weight:700;font-size:16px">${pct}%</div>`)}</div>
    <div class="h2" style="padding:8px 2px 0">All active</div>`;
    S.challenges.forEach(x => {
      const p = Math.round(x.day / x.len * 100), col = x.tone === 'ok' ? '#52b78e' : 'var(--all)';
      h += `<div class="panel row" ${A('openDetail', `data-id="${x.id}"`)} style="gap:14px;padding:14px">${ring(p, 48, 5, col, false, ic('fire', 's18 ' + (x.tone === 'ok' ? 'ok' : 'acc'), 'position:absolute;left:15px;top:15px'))}
      <div class="sp stack" style="gap:8px"><div class="row"><span class="sp" style="font-size:15px;font-weight:600">${esc(x.name)}</span><span class="mut sm">Day ${x.day} of ${x.len}</span></div><div class="bar"><i style="width:${p}%;${x.tone === 'ok' ? 'background:#52b78e' : ''}"></i></div></div>
      <div class="chip${x.doneToday ? ' on' : ''}" ${A('chipCheck', `data-id="${x.id}"`)} style="height:36px;min-width:48px" aria-label="Check in today">${x.doneToday ? ic('ok', 's16') : '+1'}</div></div>`;
    });
    h += `<div class="panel row" ${A('sheet', 'data-v="newChallenge"')} style="gap:14px;padding:14px;border-style:dashed;background:none;box-shadow:none"><div class="ibtn acc">${ic('plus', 's20')}</div><div class="sp"><div style="font-size:15px;font-weight:600">Start a new challenge</div><div class="mut sm">14, 30 or 60 days</div></div>${ic('ch', 's16 mut')}</div>`;
  } else {
    h += `<div class="mut md" style="padding:4px 2px 0">Popular challenges, built for steady habits.</div>`;
    CATALOG.forEach((k, i) => {
      const joined = S.challenges.some(x => x.name === k.n);
      h += `<div class="panel row" style="gap:14px;padding:14px"><div class="ibtn${joined ? '' : ' acc'}" style="width:44px;height:44px;${joined ? 'color:#52b78e' : ''}">${ic(k.ic)}</div><div class="sp"><div style="font-size:15px;font-weight:600">${k.n}</div><div class="mut sm">${k.d}</div></div>
      ${joined ? `<div class="chip" ${A('goalsTab', 'data-v="active"')}>${ic('ok', 's16 ok')}Joined</div>` : `<div class="chip on" ${A('join', `data-i="${i}"`)}>Join</div>`}</div>`;
    });
  }
  return h + '</div></div>';
};
const CATALOG = [
  { n: 'Wake up early', d: 'Rise before 6:30 every day', ic: 'flag', len: 30, rule: 'Wake up before 6:30' },
  { n: 'Digital detox', d: 'No social media until noon', ic: 'flag', len: 14, rule: 'No social media before noon' },
  { n: '10,000 steps', d: 'Hit the step goal daily', ic: 'walk', len: 30, rule: 'Walk 10,000 steps' },
  { n: 'No sugar', d: 'Cut added sugar for 14 days', ic: 'flag', len: 14, rule: 'No added sugar' },
  { n: 'Read every day', d: 'At least 20 pages, no skips', ic: 'flag', len: 60, rule: 'Read 20 pages' }
];

V.targets = () => {
  const today = S.targets.filter(t => t.when === 'today').sort((a, b) => a.min - b.min);
  const pct = today.length ? Math.round(today.filter(t => t.done).length / today.length * 100) : 0;
  let list;
  if (S.targetsTab === 'today') list = today;
  else if (S.targetsTab === 'up') list = S.targets.filter(t => t.when === 'up' && !t.done).sort((a, b) => a.min - b.min);
  else list = S.targets.filter(t => t.done || t.when === 'past');
  const rows = list.map(t => `<div class="panel row" style="gap:12px;padding:12px 14px"><div class="chk${t.done ? ' on' : ''}" ${A('toggleTarget', `data-id="${t.id}"`)} style="width:28px;height:28px;border-radius:10px">${ic('ok', 's16')}</div>
  <div class="sp"><div style="font-size:15px;font-weight:600;${t.done ? strike : ''}">${esc(t.name)}</div><div class="mut sm">${t.cat} · ${t.label && t.when !== 'today' ? t.label + ' · ' : ''}${fmtTime(t.min)}</div></div><div class="ibtn" ${A('delTarget', `data-id="${t.id}"`)} style="width:36px;height:36px" aria-label="Delete">${ic('tr', 's18')}</div></div>`).join('');
  const msg = { today: 'Nothing planned for today. Add a target below.', up: 'No upcoming targets.', done: 'Completed targets will show up here.' }[S.targetsTab];
  return `<div class="scr"><div class="pad stack" style="padding-top:20px;padding-bottom:130px"><div class="row" style="gap:10px;padding:4px 0 6px"><div class="sp"><div class="eyebrow">${dateLabel()}</div><h1 class="h1" style="margin-top:6px">Targets</h1></div>
  ${ring(pct, 56, 7, 'var(--all)', false, `<div class="num" style="position:absolute;inset:0;display:grid;place-items:center;font-size:13px;font-weight:700">${pct}%</div>`)}</div>
  ${seg([['today', 'Today'], ['up', 'Upcoming'], ['done', 'Done']], S.targetsTab, 'targetsTab')}
  <div class="stack" style="gap:12px;margin-top:4px">${rows || `<div class="panel empty">${msg}</div>`}</div>
  <button class="btn" ${A('sheet', 'data-v="newTarget"')} style="margin-top:6px">${ic('plus', 's18')}Add target</button></div></div>`;
};

/* stats data (seeded so it stays stable) */
function rng(seed) { return () => { seed |= 0; seed = seed + 0x6D2B79F5 | 0; let t = Math.imul(seed ^ seed >>> 15, 1 | seed); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; }
const STATS = (() => {
  const r = rng(7), out = {};
  const mk = (n, miss) => Array.from({ length: n }, (_, i) => { const m = r() < miss; return { score: m ? 40 + Math.round(r() * 20) : Math.min(100, 76 + Math.round(i / n * 14 + r() * 10)), ok: !m }; });
  out.week = mk(7, .1); out.month = mk(18, .17); out.d90 = mk(90, .2);
  return out;
})();
V.stats = () => {
  const rg = S.statsRange, data = STATS[rg === '90' ? 'd90' : rg];
  const n0 = data.length, bars = rg === '90' ? Array.from({ length: 30 }, (_, i) => { const s = data.slice(i * 3, i * 3 + 3); return { score: Math.round(s.reduce((a, b) => a + b.score, 0) / 3), idx: i * 3 }; }) : data.map((d, i) => ({ score: d.score, idx: i }));
  const sel = S.statsSel != null && S.statsSel < bars.length ? S.statsSel : bars.length - 1;
  const avg = Math.round(bars.reduce((a, b) => a + b.score, 0) / bars.length), done = data.filter(d => d.ok).length, comp = Math.round(done / n0 * 100);
  const W = 298, bw = Math.min(14, W / bars.length - 2), step = W / bars.length;
  const dayOf = idx => addDays(NOW, -(n0 - 1 - idx));
  const bx = i => 32 + i * step + (step - bw) / 2;
  let svg = `<svg viewBox="0 0 330 170" width="100%" style="display:block" role="img" aria-label="Daily discipline score"><g fill="#85858b" font-size="10" font-family="Inter,sans-serif"><text x="0" y="14">100</text><text x="0" y="74">50</text><text x="0" y="134">0</text></g><g stroke="rgba(255,255,255,.06)"><path d="M28 10H330M28 70H330M28 130H330"/></g>`;
  bars.forEach((b, i) => { const h = b.score * 1.2; svg += `<rect x="${bx(i).toFixed(1)}" y="${(130 - h).toFixed(1)}" width="${bw.toFixed(1)}" height="${h.toFixed(1)}" rx="3" style="fill:${i === sel ? 'var(--all)' : 'rgba(var(--ar),.34)'}"/><rect class="chart-hit" ${A('selBar', `data-i="${i}"`)} x="${(32 + i * step).toFixed(1)}" y="10" width="${step.toFixed(1)}" height="125" fill="transparent"/>`; });
  const sb = bars[sel], sd = dayOf(sb.idx), tx = clamp(bx(sel) + bw / 2, 58, 302);
  svg += `<rect x="${tx - 36}" y="-2" width="72" height="22" rx="9" fill="#ededee"/><text x="${tx}" y="13" text-anchor="middle" font-size="11" font-weight="700" fill="#0b0b0c" font-family="Inter,sans-serif">${MONTHS[sd.getMonth()]} ${sd.getDate()} · ${sb.score}</text>
  <g fill="#85858b" font-size="10" font-family="Inter,sans-serif"><text x="28" y="152">${(d => MONTHS[d.getMonth()] + ' ' + d.getDate())(dayOf(0))}</text><text x="330" y="152" text-anchor="end">Today</text></g></svg>`;
  /* map */
  const cols = rg === 'week' ? 7 : 10, total = rg === 'week' ? 7 : rg === 'month' ? 30 : 90;
  const first = 0; let cells = '';
  for (let i = 0; i < total; i++) {
    const di = i - first, base = 'aspect-ratio:1;border-radius:6px;';
    if (di < 0) cells += `<i style="${base}background:rgba(255,255,255,.06)"></i>`;
    else if (di < n0 - 1) cells += `<i style="${base}background:${data[di].ok ? '#2c7a5c' : '#4a2a30'}"></i>`;
    else if (di === n0 - 1) cells += `<i style="${base}box-shadow:inset 0 0 0 1.5px var(--al)"></i>`;
    else cells += `<i style="${base}background:rgba(255,255,255,.06)"></i>`;
  }
  const bestDay = (() => { const t = Array(7).fill(0), c = Array(7).fill(0); data.forEach((d, i) => { const w = dayOf(i).getDay(); t[w] += d.score; c[w]++; }); let b = 0, bv = -1; t.forEach((v, w) => { if (c[w] && v / c[w] > bv) { bv = v / c[w]; b = w; } }); return DAYS[b]; })();
  const rulesTot = n0 * 5, rulesDone = Math.round(rulesTot * comp / 100);
  const range = { week: `${dayOf(0).getDate()}–${NOW.getDate()} ${MONTHS[NOW.getMonth()]}`, month: `${MONTHS[NOW.getMonth()]} ${NOW.getFullYear()}`, '90': `${MONTHS[dayOf(0).getMonth()]} ${dayOf(0).getDate()} – ${MONTHS[NOW.getMonth()]} ${NOW.getDate()}` }[rg];
  const stile = (v, l) => `<div class="panel" style="padding:12px"><div class="num acc" style="font-size:24px;font-weight:700;letter-spacing:-.02em">${v}</div><div class="mut sm">${l}</div></div>`;
  const well = (l, v, num) => `<div class="well" style="padding:12px"><div class="mut sm">${l}</div><div class="${num ? 'num' : ''}" style="font-size:17px;font-weight:600;margin-top:4px">${v}</div></div>`;
  return `<div class="scr"><div class="pad stack" style="padding-top:20px;padding-bottom:130px"><div class="row" style="gap:10px;padding:4px 0 6px"><div class="sp"><div class="eyebrow">Your numbers</div><h1 class="h1" style="margin-top:6px">Stats</h1></div><span class="mut md">${range}</span></div>
  ${seg([['week', 'Week'], ['month', 'Month'], ['90', '90 days']], rg, 'statsRange')}
  <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:10px;margin-top:4px">${stile(feat() ? feat().streak : 0, 'Day streak')}${stile(avg, 'Avg score')}${stile(comp + '%', 'Completion')}</div>
  <div class="panel stack" style="gap:14px"><div class="row"><div class="h2 sp">Discipline score</div><span class="mut sm">avg ${avg} · tap a bar</span></div>${svg}</div>
  <div class="panel stack" style="gap:12px"><div class="row"><div class="h2 sp">Consistency map</div><span class="mut sm">${done} of ${n0} days</span></div><div style="display:grid;grid-template-columns:repeat(${cols},minmax(0,1fr));gap:6px">${cells}</div>
  <div class="row sm mut" style="gap:14px"><span class="row" style="gap:6px"><i class="dot" style="background:#2c7a5c;border-radius:3px"></i>Done</span><span class="row" style="gap:6px"><i class="dot" style="background:#4a2a30;border-radius:3px"></i>Missed</span><span class="row" style="gap:6px"><i class="dot" style="box-shadow:inset 0 0 0 1.5px var(--al);border-radius:3px"></i>Today</span></div></div>
  <div class="panel stack" style="gap:12px"><div class="h2">Insights</div><div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px">${well('Best day', bestDay)}${well('Hardest rule', 'No sugar')}${well('Avg steps', fmt(7600 + avg * 4), 1)}${well('Rules done', `${rulesDone} / ${rulesTot}`, 1)}</div></div></div></div>`;
};

V.profile = () => {
  const c = feat(), best = Math.max(S.best, ...S.challenges.map(x => x.streak), 0);
  const badge = (d, on) => `<div class="stack" style="gap:8px;align-items:center;${on ? '' : 'opacity:.5'}"><div class="num" style="width:58px;height:58px;border-radius:50%;display:grid;place-items:center;font-size:19px;font-weight:700;${on ? 'color:var(--al);background:rgba(var(--ar),.14);box-shadow:inset 0 0 0 2px var(--a),0 0 16px rgba(var(--ar),.28)' : 'color:#a1a1a6;box-shadow:inset 0 0 0 2px #3a3a40'}">${d}</div><div class="mut sm">${d} days</div></div>`;
  const B = [7, 14, 30, 90], unl = B.filter(d => best >= d).length;
  const well = (l, v, s) => `<div class="well" style="padding:12px"><div class="mut sm">${l}</div><div class="num" style="font-size:18px;font-weight:600;margin-top:4px">${v}</div><div class="acc sm num">${s}</div></div>`;
  const tot = 305998 + S.steps, dist = 217.3 + walkKm(), bike = 73.9 + S.bikeKm + S.rideKm, fl = 234 + S.floors;
  return `<div class="scr"><div class="pad stack" style="padding-top:20px;padding-bottom:130px">${header('Profile', `<div class="ibtn" ${A('tab', 'data-v="home"')} aria-label="Back">${ic('back')}</div>`, `<div class="ibtn" ${A('openSettings')} aria-label="Settings">${ic('gear', 's20')}</div>`)}
  <div class="panel hot row" style="gap:14px;padding:18px"><div class="av" style="width:64px;height:64px;font-size:26px;box-shadow:inset 0 1px 0 rgba(255,255,255,.25),0 0 0 4px rgba(var(--ar),.18)">${esc(S.user.name.charAt(0).toUpperCase() || 'S')}</div><div class="sp"><div style="font-size:20px;font-weight:700;letter-spacing:-.02em">${esc(S.user.name)}</div><div class="mut md">Guest · data stays on this phone</div></div><div class="ibtn" ${A('sheet', 'data-v="editName"')} aria-label="Edit name">${ic('edit', 's18')}</div></div>
  <div class="panel stack" style="gap:12px"><div class="h2">Achievements</div><div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:10px">${[[best, 'Best streak'], [S.daysDone, 'Days done'], [S.won, 'Challenges won']].map(([v, l]) => `<div class="well" style="padding:14px 8px;text-align:center"><div class="num acc" style="font-size:26px;font-weight:700;letter-spacing:-.02em">${v}</div><div class="mut sm">${l}</div></div>`).join('')}</div></div>
  <div class="panel stack" style="gap:14px"><div class="row"><div class="h2 sp">Badges</div><span class="mut sm">${unl} of 4 unlocked</span></div><div style="display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:8px;text-align:center">${B.map(d => badge(d, best >= d)).join('')}</div></div>
  <div class="panel stack" style="gap:12px"><div class="row"><div class="h2 sp">All time</div><span class="mut sm">Since 2 Nov 2026</span></div><div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px">${well('Total steps', fmt(tot), 'avg 7,940 / day')}${well('Distance walked', dist.toFixed(1) + ' km', '+' + walkKm().toFixed(1) + ' km today')}${well('Bike rides', bike.toFixed(1) + ' km', '7 rides')}${well('Floors climbed', fl, S.floors + ' today')}</div></div>
  <div class="panel row" ${A('sheet', 'data-v="share'+'"')} style="gap:12px;padding:14px 16px">${ic('sh', 's20 acc')}<span class="sp" style="font-size:15px;font-weight:600">Share progress</span>${ic('ch', 's16 mut')}</div>
  <div class="panel row" ${A('logout')} style="gap:12px;padding:14px 16px">${ic('out', 's20 bad')}<span class="sp bad" style="font-size:15px;font-weight:600">Log out</span></div></div></div>`;
};

V.detail = () => {
  const c = S.challenges.find(x => x.id === S.view.id);
  if (!c) return `<div class="scr"><div class="pad stack" style="padding-top:20px">${header('Challenge', backBtn, '<div style="width:40px"></div>')}<div class="panel empty">This challenge no longer exists.</div></div></div>`;
  const pct = Math.round(c.day / c.len * 100), start = addDays(NOW, -c.day), end = addDays(start, c.len - 1);
  const ms = milestones(c), nextIdx = ms.findIndex(m => m.d > c.day);
  return `<div class="scr"><div class="pad stack" style="padding-top:20px;padding-bottom:40px">${header(c.name, backBtn, '<div style="width:40px"></div>')}
  <div class="panel hot stack" style="gap:16px;align-items:stretch;padding:20px 16px"><div style="margin:0 auto">${ring(pct, 184, 15, 'var(--all)', true, `<div style="position:absolute;inset:0;display:flex;flex-direction:column;align-items:center;justify-content:center"><div class="num" style="font-size:50px;font-weight:700;letter-spacing:-.04em;line-height:1">${c.day}</div><div class="mut md" style="margin-top:4px">of ${c.len} days</div></div>`)}</div>
  <div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px"><div class="well" style="padding:10px 12px"><div class="mut sm">Started</div><div class="num" style="font-size:14px;font-weight:600;margin-top:2px">${dFmt(start)}</div></div><div class="well" style="padding:10px 12px"><div class="mut sm">Ends</div><div class="num" style="font-size:14px;font-weight:600;margin-top:2px">${dFmt(end)}</div></div></div></div>
  <div class="panel stack" style="gap:0"><div class="h2" style="margin-bottom:14px">Milestones</div>${ms.map((m, i) => { const d = m.d <= c.day, nx = i === nextIdx; return `<div class="row" style="gap:14px;height:52px;position:relative"><div class="chk${d ? ' on' : ''}" style="border-radius:50%;cursor:default;${nx ? 'border-color:var(--al);box-shadow:0 0 0 4px rgba(var(--ar),.16)' : ''}">${ic('ok', 's16')}</div><span class="sp" style="font-size:15px;${nx ? 'font-weight:600' : d ? '' : 'color:#a1a1a6'}">Day ${m.d} · ${m.name}</span>${d ? '<span class="mut md">Done</span>' : `<span class="${nx ? 'acc' : 'mut'} md">in ${m.d - c.day} days</span>`}${i < ms.length - 1 ? `<i style="position:absolute;left:12px;top:38px;width:2px;height:28px;background:${d ? 'rgba(var(--ar),.5)' : 'rgba(255,255,255,.1)'}"></i>` : ''}</div>`; }).join('')}</div>
  <div class="panel stack" style="gap:4px"><div class="row" style="margin-bottom:8px"><div class="h2 sp">Daily rules</div><span class="mut sm num">${doneCount(c)} of ${c.rules.length} today</span></div>
  ${c.rules.length ? c.rules.map((r, i) => `${i ? '<div class="hair"></div>' : ''}<div class="row" style="gap:12px;height:46px"><div class="chk${isDone(r) ? ' on' : ''}" ${A('toggleRule', `data-id="${c.id}" data-i="${i}"`)}>${ic('ok', 's16')}</div><span class="sp" ${A('toggleRule', `data-id="${c.id}" data-i="${i}"`)} style="font-size:15px;${isDone(r) ? 'color:#8a8a90' : ''}">${esc(ruleText(r))}</span><span ${A('delRule', `data-id="${c.id}" data-i="${i}"`)} style="padding:8px" aria-label="Remove rule">${ic('x', 's16 mut')}</span></div>`).join('') : '<div class="empty">No rules yet. Add your first one below.</div>'}
  <div class="row" style="gap:10px;margin-top:12px"><div class="field sp" style="height:46px;font-size:15px"><input id="newRule" placeholder="Add a rule…" maxlength="60" autocomplete="off"></div><div class="ibtn acc" ${A('addRule', `data-id="${c.id}"`)} style="width:46px;height:46px" aria-label="Add rule">${ic('plus', 's20')}</div></div></div>
  ${completeBtn(c)}<button class="btn danger" ${A('sheet', `data-v="abandon" data-id="${c.id}"`)}>Abandon challenge</button></div></div>`;
};

V.settings = () => {
  const row = (l, right, a, d = '', cls = '') => `<div class="row" ${a ? A(a, d) : ''} style="height:56px;gap:10px"><span class="sp ${cls}" style="font-size:15px;font-weight:500">${l}</span>${right}</div>`;
  const ch = ic('ch', 's16 mut'), grp = rows => `<div class="panel stack" style="gap:0;padding:0 16px">${rows.join('<div class="hair"></div>')}</div>`, lbl = t => `<div class="lbl" style="padding:10px 4px 0">${t}</div>`;
  const step = (n, t, s) => `<div class="row" style="gap:14px;align-items:flex-start"><span class="acc num" style="width:22px;height:22px;border-radius:50%;display:grid;place-items:center;font-size:12px;font-weight:800;background:rgba(var(--ar),.14);flex:none">${n}</span><div class="sp"><div style="font-size:14px;font-weight:600">${t}</div><div class="mut sm">${s}</div></div></div>`;
  const P = S.prefs, len = feat() ? feat().len : S.defLen;
  return `<div class="scr"><div class="pad stack" style="padding-top:20px;padding-bottom:40px">${header('Settings', backBtn, '<div style="width:40px"></div>')}
  <div class="lbl" style="padding:6px 4px 0">How your days work</div><div class="panel stack" style="gap:16px">${step(1, 'Set your daily rules', 'Keep them short and clear')}${step(2, 'Check them off before midnight', 'Each full day adds to your streak')}${step(3, `Finish all ${len} days`, `Reach Day ${len} to win the challenge`)}</div>
  ${lbl('Preferences')}${grp([row('Reminders', tog(P.reminders, 'pref', 'data-k="reminders"')), row('Haptics', tog(P.haptics, 'pref', 'data-k="haptics"')), row('Sync', tog(P.sync, 'pref', 'data-k="sync"')), row('Strict mode', tog(P.strict, 'pref', 'data-k="strict"')),
  row('Accent colour', `<i class="dot" style="width:14px;height:14px;background:var(--a);box-shadow:0 0 0 3px rgba(var(--ar),.25)"></i><span class="mut md">${S.accent}</span>${ch}`, 'sheet', 'data-v="accent"'), row('Challenge length', `<span class="mut md">${S.defLen} days</span>${ch}`, 'sheet', 'data-v="length"')])}
  ${lbl('Activity')}${grp([row('Daily step goal', `<span class="mut md num">${fmt(S.stepGoal)}</span>${ch}`, 'sheet', 'data-v="stepGoal"'), row('Height', `<span class="mut md num">${S.height} cm</span>${ch}`, 'sheet', 'data-v="height"'), row('Manage reminders', ch, 'openReminders')])}
  ${lbl('Data')}${grp([row('Export data', ch, 'export'), row('Reset challenge', ch, 'sheet', 'data-v="reset"', 'bad')])}
  ${lbl('About')}${grp([row('Privacy', ch, 'legal', 'data-v="privacy"'), row('Terms', ch, 'legal', 'data-v="terms"'), row('Version', '<span class="mut md num">1.0.0</span>')])}
  ${lbl('Prototype tools')}<div class="panel stack" style="gap:10px">${demoButtons('btn ghost sm')}</div></div></div>`;
};
function demoButtons(cls) {
  return [['demoComplete', 'Complete today', 'Ticks every rule and finishes the day'], ['demoNewDay', 'Start a new day', 'Missed day → streak rule applies'], ['demoReset', 'Reset demo', 'Back to the starting data']].map(([a, t, s]) => cls.includes('dbtn') ? `<button class="${cls}" ${A(a)}>${t}<small>${s}</small></button>` : `<button class="${cls}" ${A(a)}>${t}</button>`).join('');
}

V.reminders = () => `<div class="scr"><div class="pad stack" style="padding-top:20px;padding-bottom:40px">${header('Reminders', backBtn, `<div class="ibtn acc" ${A('sheet', 'data-v="addReminder"')} aria-label="Add reminder">${ic('plus', 's20')}</div>`)}
  <div class="mut md" style="padding:2px 4px 4px">${S.prefs.reminders ? 'Gentle nudges to keep your streak alive.' : 'Reminders are turned off in Settings.'}</div>
  ${S.reminders.length ? [...S.reminders].sort((a, b) => a.min - b.min).map(r => `<div class="panel row" style="gap:14px;padding:14px 16px;${S.prefs.reminders ? '' : 'opacity:.55'}"><div class="ibtn${r.on ? ' acc' : ''}" style="width:44px;height:44px">${ic('bell', 's20')}</div><div class="sp"><div class="num" style="font-size:24px;font-weight:700;letter-spacing:-.02em;${r.on ? '' : 'color:#a1a1a6'}">${fmtTime(r.min)}</div><div class="mut sm">${esc(r.msg)}</div></div>${tog(r.on, 'togRem', `data-id="${r.id}"`)}<span ${A('delRem', `data-id="${r.id}"`)} style="margin-left:4px;padding:8px" aria-label="Delete">${ic('x', 's16 mut')}</span></div>`).join('') : '<div class="panel empty">No reminders yet. Tap + to add one.</div>'}</div></div>`;

/* ---------- sheets ---------- */
const sheetTop = (title, closable = true) => `<div class="grabzone" id="grabzone"><div class="grab"></div></div><div class="row"><div class="sp" style="font-size:20px;font-weight:700;letter-spacing:-.02em">${title}</div>${closable ? `<div class="ibtn" ${A('closeSheet')} style="width:34px;height:34px" aria-label="Close">${ic('x', 's16')}</div>` : ''}</div>`;
const chips = (g, items, cur, extra = '') => `<div class="row" style="gap:8px">${items.map(([v, l]) => `<span class="chip${String(v) === String(cur) ? ' on' : ''} ${extra}" ${A('chip', `data-g="${g}" data-v="${v}"`)}>${l}</span>`).join('')}</div>`;
const stepper = (k, label, val, d, big) => big ? `<div class="well row" style="height:84px;padding:0 14px;gap:10px"><div class="ibtn" ${A('step', `data-k="${k}" data-d="-1"`)} style="width:48px;height:48px;font-size:24px">−</div><div class="sp num" style="text-align:center;font-size:36px;font-weight:700;letter-spacing:-.03em"><span data-bind="${k}">${val}</span><span class="mut" style="font-size:16px;font-weight:500;margin-left:4px">${label}</span></div><div class="ibtn" ${A('step', `data-k="${k}" data-d="1"`)} style="width:48px;height:48px;font-size:24px">+</div></div>`
  : `<div class="well row" style="height:56px;padding:0 10px 0 16px;gap:10px"><span class="sp lab" style="font-size:14px">${label}</span><div class="ibtn" ${A('step', `data-k="${k}" data-d="-1"`)} style="width:36px;height:36px;font-size:18px">−</div><span class="num" data-bind="${k}" style="min-width:78px;text-align:center;font-size:16px;font-weight:700">${val}</span><div class="ibtn" ${A('step', `data-k="${k}" data-d="1"`)} style="width:36px;height:36px;font-size:18px">+</div></div>`;
const MOODS = ['Tough', 'Okay', 'Focused', 'Great'];
const LEGAL = {
  privacy: ['Privacy', 'Lazboring keeps everything on your phone. Guest mode never sends challenges, journal entries or steps anywhere.<br><br>Sensor and GPS readings are used only to count steps and rides while the app is open.'],
  terms: ['Terms', 'Lazboring is a personal discipline tracker provided as is. Streaks and scores are motivational tools, not medical or professional advice.<br><br>You are responsible for the goals you set.']
};
function sheetHTML(name, p) {
  const st = S.sheetState;
  switch (name) {
    case 'newChallenge': st.len = st.len || S.defLen; st.name = ''; return `${sheetTop('New challenge')}<div class="stack" style="gap:8px"><div class="lbl">Name</div><div class="field" id="fName"><input id="inName" maxlength="40" placeholder="Challenge name" autocomplete="off"></div></div><div class="stack" style="gap:8px"><div class="lbl">Length</div>${chips('len', [[14, '14 days'], [30, '30 days'], [60, '60 days']], st.len)}</div><button class="btn" ${A('sheetSave')} style="margin-top:4px">Create challenge</button>`;
    case 'newTarget': st.cat = 'Fitness'; st.min = 390; return `${sheetTop('New target')}<div class="stack" style="gap:8px"><div class="lbl">Name</div><div class="field" id="fName"><input id="inName" maxlength="40" placeholder="Target name" autocomplete="off"></div></div><div class="stack" style="gap:8px"><div class="lbl">Category</div>${chips('cat', [['Fitness', 'Fitness'], ['Work', 'Work'], ['Personal', 'Personal']], 'Fitness')}</div><div class="stack" style="gap:8px"><div class="lbl">Time</div>${stepper('min', 'Starts at', fmtTime(st.min))}</div><button class="btn" ${A('sheetSave')} style="margin-top:4px">Save target</button>`;
    case 'addReminder': st.min = 1290; return `${sheetTop('Add reminder')}<div class="stack" style="gap:8px"><div class="lbl">Message</div><div class="field" id="fName"><input id="inName" maxlength="50" placeholder="What should we remind you?" autocomplete="off"></div></div><div class="stack" style="gap:8px"><div class="lbl">Time</div>${stepper('min', 'Remind at', fmtTime(st.min))}</div><button class="btn" ${A('sheetSave')} style="margin-top:4px">Save reminder</button>`;
    case 'journal': st.mood = 'Focused'; return `${sheetTop(`Journal · Day ${feat() ? feat().day : 1}`)}<div class="stack" style="gap:8px"><div class="lbl">Mood</div><div class="row" style="gap:8px">${MOODS.map(m => `<span class="chip sp${m === 'Focused' ? ' on' : ''}" ${A('chip', `data-g="mood" data-v="${m}"`)}>${m}</span>`).join('')}</div></div><div class="stack" style="gap:8px"><div class="lbl">Notes</div><div class="field" style="height:112px;align-items:flex-start;padding-top:14px;font-size:15px"><textarea id="inText" maxlength="400" placeholder="How did today go?"></textarea></div></div><button class="btn" ${A('sheetSave')} style="margin-top:4px">Save entry</button>`;
    case 'height': st.cm = S.height; return `${sheetTop('Your height')}${stepper('cm', 'cm', st.cm, 0, true)}<p class="mut md" style="line-height:1.5;margin:0">Used to estimate your stride length (height × 0.415) so walking distance is accurate.</p><button class="btn" ${A('sheetSave')}>Save</button>`;
    case 'stepGoal': st.goal = S.stepGoal; return `${sheetTop('Daily step goal')}${stepper('goal', 'steps', fmt(st.goal), 0, true)}<p class="mut md" style="line-height:1.5;margin:0">The “Walk steps” rule is ticked automatically when you reach your goal.</p><button class="btn" ${A('sheetSave')}>Save</button>`;
    case 'abandon': { const c = S.challenges.find(x => x.id === +p.id); st.id = +p.id; return `${sheetTop('Abandon challenge?')}<div class="panel warn row" style="gap:12px;padding:14px"><div class="ibtn" style="color:#e07a8e;background:rgba(224,122,142,.1);border-color:rgba(224,122,142,.3)">${ic('fire', 's20')}</div><div class="sp"><div style="font-weight:600;font-size:14px">You will lose a ${c.streak}-day streak</div><div class="mut sm">Your history stays, but progress restarts.</div></div></div><p class="mut md" style="line-height:1.5;margin:0">Abandoning ends “${esc(c.name)}” at Day ${c.day} of ${c.len}. You can start a new challenge any time.</p><button class="btn danger" ${A('sheetSave')}>Yes, abandon</button><button class="btn ghost" ${A('closeSheet')}>Keep going</button>`; }
    case 'reset': return `${sheetTop('Reset challenge?')}<p class="mut md" style="line-height:1.5;margin:0">${feat() ? `“${esc(feat().name)}” goes back to Day 1 and today's rules are unticked.` : 'There is no active challenge to reset.'}</p><button class="btn danger" ${A('sheetSave')}>Reset to Day 1</button><button class="btn ghost" ${A('closeSheet')}>Cancel</button>`;
    case 'share': { const c = feat(); return `${sheetTop('Share progress')}<div class="panel hot stack" style="gap:4px;align-items:center;padding:22px 16px;background:radial-gradient(70% 90% at 50% 0%,rgba(var(--ar),.28),rgba(10,10,12,.9) 75%)"><div class="eyebrow acc" style="letter-spacing:.24em">Lazboring</div><div class="num" style="font-size:56px;font-weight:700;letter-spacing:-.04em;line-height:1.05">Day ${c ? c.day : 0}</div><div class="mut md">${c ? esc(c.name) + ' · ' + c.streak + '-day streak' : 'No active challenge'}</div></div><button class="btn" ${A('sheetSave')}>${ic('sh', 's18')}Share or copy</button>`; }
    case 'milestone': return `<div class="grabzone" id="grabzone"><div class="grab"></div></div><div class="stack" style="gap:14px;align-items:center;text-align:center;padding-top:0"><div style="width:76px;height:76px;border-radius:50%;display:grid;place-items:center;color:${p.bad ? '#e07a8e' : 'var(--al)'};background:${p.bad ? 'rgba(224,122,142,.12)' : 'rgba(var(--ar),.14)'};box-shadow:inset 0 0 0 2px ${p.bad ? '#e07a8e' : 'var(--a)'},0 0 28px ${p.bad ? 'rgba(224,122,142,.3)' : 'rgba(var(--ar),.4)'}">${ic(p.bad ? 'fire' : 'trophy', 's26')}</div><div style="font-size:24px;font-weight:700;letter-spacing:-.02em">${esc(p.title)}</div><p class="mut md" style="line-height:1.5;max-width:280px;margin:0">${esc(p.text)}</p><button class="btn" ${A('sheetSave')} style="margin-top:6px">${p.btn}</button></div>`;
    case 'accent': return `${sheetTop('Accent colour')}<div class="row" style="gap:14px;justify-content:space-between">${Object.entries(ACCENTS).map(([n, c]) => `<div class="stack" style="align-items:center;gap:6px"><button class="swatch${n === S.accent ? ' on' : ''}" ${A('setAccent', `data-v="${n}"`)} style="background:${c[0]};color:${c[0]}" aria-label="${n}"></button><span class="mut sm">${n}</span></div>`).join('')}</div>`;
    case 'length': st.len = S.defLen; return `${sheetTop('Challenge length')}<p class="mut md" style="line-height:1.5;margin:0">Default length for new challenges.</p>${chips('len', [[14, '14 days'], [30, '30 days'], [60, '60 days']], st.len)}<button class="btn" ${A('sheetSave')}>Save</button>`;
    case 'legal': return `${sheetTop(LEGAL[p.v][0])}<div class="legal md lab">${LEGAL[p.v][1]}</div><button class="btn ghost" ${A('closeSheet')}>Got it</button>`;
    case 'editName': return `${sheetTop('Your name')}<div class="field" id="fName"><input id="inName" maxlength="20" value="${esc(S.user.name)}" placeholder="Name" autocomplete="off"></div><button class="btn" ${A('sheetSave')}>Save</button>`;
  }
  return '';
}
function openSheet(name, p = {}) {
  S.sheetState = {}; S.sheet = name; S.sheetParams = p;
  const host = $('#sheetHost');
  host.classList.remove('closing'); host.classList.add('open');
  host.innerHTML = `<div class="scrim" ${A('closeSheet')}></div><div class="sheet stack" style="gap:16px">${sheetHTML(name, p)}</div>`;
  setupGrab();
  const f = $('#inName', host) || $('#inText', host); if (f) setTimeout(() => f.focus({ preventScroll: true }), 340);
}
function closeSheet(cb) {
  const host = $('#sheetHost'); if (!S.sheet) return;
  host.classList.add('closing'); S.sheet = null;
  setTimeout(() => { if (!S.sheet) { host.classList.remove('open', 'closing'); host.innerHTML = ''; } cb && cb(); }, 220);
}
function setupGrab() {
  const z = $('#grabzone'), sh = $('#sheetHost .sheet'); if (!z) return;
  let y0 = null, dy = 0;
  z.addEventListener('pointerdown', e => { y0 = e.clientY; dy = 0; z.setPointerCapture(e.pointerId); sh.style.animation = 'none'; sh.style.transition = 'none'; });
  z.addEventListener('pointermove', e => { if (y0 == null) return; dy = Math.max(0, e.clientY - y0) / scale(); sh.style.transform = `translateY(${dy}px)`; });
  const end = () => { if (y0 == null) return; y0 = null; sh.style.transition = 'transform .25s'; if (dy > 90) closeSheet(); else sh.style.transform = ''; };
  z.addEventListener('pointerup', end); z.addEventListener('pointercancel', end);
}
function bad(id) { const f = $(id); if (!f) return; f.classList.remove('bad'); void f.offsetWidth; f.classList.add('bad'); const i = $('input,textarea', f); if (i) i.focus(); }
function sheetSave() {
  const st = S.sheetState, n = S.sheet, p = S.sheetParams || {};
  const val = () => ($('#inName') ? $('#inName').value.trim() : '');
  switch (n) {
    case 'newChallenge': { const v = val(); if (!v) { bad('#fName'); return toast('Give your challenge a name'); }
      S.challenges.push({ id: ++uid, name: v, len: +st.len, day: 1, streak: 0, doneToday: false, tone: 'acc', rules: [{ t: v, done: false }] });
      S.goalsTab = 'active'; closeSheet(); tab('goals'); return toast(`“${v}” created`); }
    case 'newTarget': { const v = val(); if (!v) { bad('#fName'); return toast('Give your target a name'); }
      S.targets.push({ id: ++uid, name: v, cat: st.cat, min: st.min, done: false, when: 'today' }); S.targetsTab = 'today'; closeSheet(); tab('targets'); return toast('Target added'); }
    case 'addReminder': { const v = val(); if (!v) { bad('#fName'); return toast('Write a short message'); }
      S.reminders.push({ id: ++uid, min: st.min, msg: v, on: true }); closeSheet(); render(); return toast(`Reminder set for ${fmtTime(st.min)}`); }
    case 'journal': { const t = ($('#inText').value || '').trim(); S.journal.unshift({ mood: st.mood, text: t, when: 'Today' }); closeSheet(); render(); return toast('Journal entry saved'); }
    case 'height': S.height = st.cm; closeSheet(); render(); return toast(`Height set to ${st.cm} cm`);
    case 'stepGoal': S.stepGoal = st.goal; S.reached = S.steps >= S.stepGoal; closeSheet(); render(); return toast(`Step goal: ${fmt(st.goal)}`);
    case 'abandon': { S.challenges = S.challenges.filter(x => x.id !== st.id); closeSheet(); back(true); return toast('Challenge abandoned'); }
    case 'reset': { const c = feat(); if (c) { resetChallenge(c); } closeSheet(); render(); return toast('Challenge reset to Day 1'); }
    case 'share': { const c = feat(), t = c ? `Day ${c.day} of ${c.len} · ${c.name} · ${c.streak}-day streak. Tracked with lazboring.` : 'Tracking my discipline with lazboring.'; copy(t, 'Progress copied. Paste it anywhere'); return closeSheet(); }
    case 'milestone': { const was = p; closeSheet(() => { if (was.bad) { resetChallenge(S.challenges.find(x => x.id === was.cid)); render(); toast('Fresh start. Day 1'); } }); return; }
    case 'length': S.defLen = st.len; closeSheet(); render(); return toast(`New challenges default to ${st.len} days`);
    case 'editName': { const v = val(); if (!v) { bad('#fName'); return toast('Name can’t be empty'); } S.user.name = v; closeSheet(); render(); return toast('Name updated'); }
  }
}
function resetChallenge(c) { c.day = 1; c.streak = 0; c.doneToday = false; c.rules.forEach(r => { if (!r.auto) r.done = false; }); }
function copy(text, ok) {
  const done = () => toast(ok);
  const fallback = () => { try { const t = document.createElement('textarea'); t.value = text; t.style.cssText = 'position:fixed;opacity:0'; document.body.appendChild(t); t.select(); const r = document.execCommand('copy'); t.remove(); r ? done() : toast('Copy was blocked here. Select the text manually'); } catch (e) { toast('Copy was blocked here'); } };
  try { navigator.clipboard.writeText(text).then(done, fallback); } catch (e) { fallback(); }
}

/* ---------- navigation & render ---------- */
const TABS = [['home', 'Home', 'home'], ['goals', 'Goals', 'flag'], ['targets', 'Targets', 'list'], ['stats', 'Stats', 'stats'], ['profile', 'Profile', 'user']];
const scrollMem = {};
let lastKey = '';
function render(anim) {
  const v = S.view, vp = $('#vp'), view = $('#view');
  const key = v.name + (v.id || '');
  if (lastKey) scrollMem[lastKey] = vp.scrollTop;
  view.innerHTML = V[v.name]();
  const el = view.firstElementChild; if (el && anim) el.classList.add('anim-' + anim);
  vp.scrollTop = key === lastKey || anim === 'pop' ? (scrollMem[key] || 0) : 0;
  lastKey = key;
  const isTab = TABS.some(t => t[0] === v.name);
  $('#tabs').classList.toggle('hide', !isTab);
  $('#tabs').innerHTML = TABS.map(([k, l, i]) => `<div class="${k === v.name ? 'on' : ''}" ${A('tab', `data-v="${k}"`)}>${ic(i)}${l}</div>`).join('');
  $('#status').classList.toggle('clear', v.name === 'splash');
}
function tab(name) { S.stack = []; S.view = { name }; S.tab = name; render('fade'); }
function push(view) { S.stack.push(S.view); S.view = view; render('push'); }
function back(force) { if (!S.stack.length) return tab('home'); S.view = S.stack.pop(); render('pop'); }
let tT;
function toast(m) { const t = $('#toast'); t.textContent = m; t.classList.add('show'); clearTimeout(tT); tT = setTimeout(() => t.classList.remove('show'), 2300); }
function buzz() { if (S.prefs.haptics) try { navigator.vibrate && navigator.vibrate(8); } catch (e) { } }

/* ---------- game logic ---------- */
function checkIn(c) {
  if (c.doneToday) return;
  c.doneToday = true; c.day = Math.min(c.len, c.day + 1); c.streak++; S.daysDone++; S.best = Math.max(S.best, c.streak);
  const ms = milestones(c).find(m => m.d === c.day);
  if (c.day >= c.len) { S.won++; setTimeout(() => openSheet('milestone', { title: 'Challenge complete', text: `You finished “${c.name}”. That's real discipline.`, btn: 'Celebrate' }), 350); }
  else if (ms) setTimeout(() => openSheet('milestone', { title: ms.name === 'Thirty days' ? 'Thirty days strong' : `${ms.name} strong`.replace('First week strong', 'First week done'), text: `You reached Day ${c.day} without missing a rule. Keep the streak going.`, btn: 'Celebrate' }), 350);
}
function undoCheckIn(c) { if (!c.doneToday) return; c.doneToday = false; c.day = Math.max(0, c.day - 1); c.streak = Math.max(0, c.streak - 1); S.daysDone = Math.max(0, S.daysDone - 1); }
function newDay() {
  const c = feat(); if (!c) return toast('No active challenge');
  if (!c.doneToday) {
    if (S.prefs.strict) return openSheet('milestone', { bad: 1, cid: c.id, title: 'Streak reset', text: `A rule was missed on Day ${c.day}. Strict mode restarts “${c.name}” from Day 1.`, btn: 'Restart now' });
    toast('Missed day · flexible mode keeps your streak');
  }
  S.challenges.forEach(x => { x.doneToday = false; x.rules.forEach(r => { if (!r.auto) r.done = false; }); });
  S.steps = 0; S.reached = false; render(); toast('A new day begins');
}

/* ---------- actions ---------- */
function act(a, d, el) {
  buzz();
  switch (a) {
    case 'tab': return tab(d.v);
    case 'back': return back();
    case 'openDetail': return push({ name: 'detail', id: +d.id });
    case 'openSettings': return push({ name: 'settings' });
    case 'openReminders': return push({ name: 'reminders' });
    case 'goalsTab': S.goalsTab = d.v; return render();
    case 'targetsTab': S.targetsTab = d.v; return render();
    case 'statsRange': S.statsRange = d.v; S.statsSel = null; return render();
    case 'selBar': S.statsSel = +d.i; return render();
    case 'sheet': return openSheet(d.v, d);
    case 'closeSheet': return closeSheet();
    case 'sheetSave': return sheetSave();
    case 'chip': { S.sheetState[d.g] = isNaN(d.v) ? d.v : +d.v; $$('[data-g="' + d.g + '"]', el.parentElement).forEach(x => x.classList.toggle('on', x === el)); return; }
    case 'step': {
      const k = d.k, st = S.sheetState, dd = +d.d;
      if (k === 'min') { st.min = ((st.min + dd * 30) % 1440 + 1440) % 1440; $('[data-bind=min]').textContent = fmtTime(st.min); }
      if (k === 'cm') { st.cm = clamp(st.cm + dd, 120, 220); $('[data-bind=cm]').textContent = st.cm; }
      if (k === 'goal') { st.goal = clamp(st.goal + dd * 500, 1000, 30000); $('[data-bind=goal]').textContent = fmt(st.goal); }
      return;
    }
    case 'toast': return toast(d.m);
    case 'toggleRule': { const c = S.challenges.find(x => x.id === +d.id), r = c.rules[+d.i]; if (r.auto) return toast('Counted automatically from your steps'); r.done = !r.done; if (c.doneToday && !allDone(c)) undoCheckIn(c); return render(); }
    case 'completeDay': { const c = S.challenges.find(x => x.id === +d.id); checkIn(c); render(); return toast('Day complete. Nice work'); }
    case 'chipCheck': { const c = S.challenges.find(x => x.id === +d.id); if (c.doneToday) { undoCheckIn(c); c.rules.forEach(r => { if (!r.auto) r.done = false; }); toast('Check-in undone'); } else { c.rules.forEach(r => { if (!r.auto) r.done = true; }); checkIn(c); toast('Checked in for today'); } return render(); }
    case 'addRule': { const i = $('#newRule'), v = i.value.trim(); if (!v) { i.parentElement.classList.add('bad'); i.focus(); setTimeout(() => i.parentElement.classList.remove('bad'), 400); return; } const c = S.challenges.find(x => x.id === +d.id); c.rules.push({ t: v, done: false }); if (c.doneToday) undoCheckIn(c); render(); return setTimeout(() => $('#newRule') && $('#newRule').focus(), 30); }
    case 'delRule': { const c = S.challenges.find(x => x.id === +d.id); c.rules.splice(+d.i, 1); if (c.doneToday && !allDone(c)) undoCheckIn(c); return render(); }
    case 'join': { const k = CATALOG[+d.i]; S.challenges.push({ id: ++uid, name: k.n, len: k.len, day: 1, streak: 0, doneToday: false, tone: 'acc', rules: [{ t: k.rule, done: false }] }); render(); return toast(`Joined “${k.n}”`); }
    case 'toggleTarget': { const t = S.targets.find(x => x.id === +d.id); t.done = !t.done; return render(); }
    case 'delTarget': S.targets = S.targets.filter(x => x.id !== +d.id); render(); return toast('Target removed');
    case 'togRem': { const r = S.reminders.find(x => x.id === +d.id); r.on = !r.on; render(); return toast(r.on ? `Reminder on · ${fmtTime(r.min)}` : 'Reminder off'); }
    case 'delRem': S.reminders = S.reminders.filter(x => x.id !== +d.id); render(); return toast('Reminder deleted');
    case 'pref': { const k = d.k; if (k === 'sync') return toast('Sync needs an account. Guest data stays on this phone'); S.prefs[k] = !S.prefs[k]; render(); return toast(`${{ reminders: 'Reminders', haptics: 'Haptics', strict: 'Strict mode' }[k]} ${S.prefs[k] ? 'on' : 'off'}`); }
    case 'setAccent': S.accent = d.v; applyAccent(d.v); closeSheet(); render(); return toast(`Accent: ${d.v}`);
    case 'legal': return openSheet('legal', { v: d.v });
    case 'export': return copy(JSON.stringify({ app: 'lazboring', exported: NOW.toISOString(), user: S.user.name, challenges: S.challenges.map(c => ({ name: c.name, day: c.day, length: c.len, streak: c.streak })), targets: S.targets.length, journal: S.journal }, null, 2), 'Data copied as JSON');
    case 'toggleCount': S.counting = !S.counting; render(); return toast(S.counting ? 'Counting resumed' : 'Counting paused');
    case 'ride': if (S.riding) { S.bikeKm += S.rideKm; toast(`Ride saved · ${S.rideKm.toFixed(2)} km`); S.riding = false; S.rideKm = 0; S.rideSec = 0; } else { S.riding = true; toast('Ride started. GPS simulated'); } return render();
    case 'floor': S.floors = Math.max(0, S.floors + (+d.d)); return updateLive();
    case 'logout': S.loginMode = 'login'; S.stack = []; S.view = { name: 'login' }; render('fade'); return toast('Logged out');
    case 'loginMode': S.loginMode = d.v; S.auth.err = {}; return render();
    case 'plan': S.auth.plan = +d.v; return render();
    case 'keep': S.auth.keep = !S.auth.keep; return render();
    case 'showPw': { S.auth.show = !S.auth.show; const i = $('#in-pw'); i.type = S.auth.show ? 'text' : 'password'; $('#pwEye').textContent = S.auth.show ? 'Hide' : 'Show'; return; }
    case 'suggest': S.auth[d.k] = d.v; return render();
    case 'authSubmit': {
      const a = S.auth, m = S.loginMode || 'login', er = {}, mail = /^\S+@\S+\.\S+$/;
      if (m === 'login') { if (!a.id.trim()) er.id = 'Enter your email or username'; else if (a.id.includes('@') && !mail.test(a.id.trim())) er.id = 'That email doesn’t look right'; if (!a.pw) er.pw = 'Enter your password'; }
      if (m === 'signup') { if (!/^[A-Za-z0-9_]{3,20}$/.test(a.user)) er.user = '3–20 letters, numbers or underscores'; if (!mail.test(a.email.trim())) er.email = 'That email doesn’t look right'; if (a.pw.length < 8) er.pw = 'Use at least 8 characters'; }
      if (m === 'reset' && !mail.test(a.email.trim())) er.email = 'Enter the email you signed up with';
      a.err = er; if (Object.keys(er).length) { render(); const k = Object.keys(er)[0], f = $('#in-' + k); f && f.focus(); return toast('Check the highlighted field'); }
      return toast(m === 'reset' ? 'Reset links work once Firebase is connected' : 'Email accounts arrive with Firebase. Continue as Guest for now');
    }
    case 'google': return toast('Google login arrives with Firebase. Try Guest for now');
    case 'guest': applyPlan(); S.view = { name: 'home' }; render('fade'); return toast('Welcome. Guest data stays on this phone');
    case 'demoComplete': { const c = feat(); if (!c) return toast('No active challenge'); if (c.doneToday) return toast('Today is already complete'); c.rules.forEach(r => { if (!r.auto) r.done = true; }); S.steps = Math.max(S.steps, S.stepGoal); checkIn(c); render(); return toast('Day completed'); }
    case 'demoNewDay': return newDay();
    case 'demoReset': S = initialState(); S.view = { name: 'home' }; applyAccent('Ember'); closeSheet(); lastKey = ''; render('fade'); return toast('Demo reset');
  }
}

function applyPlan() {
  const p = S.auth.plan, c = feat(); if (!c || p === 1) return;
  const len = [7, 30, 90, 365][p]; c.len = len; c.name = p === 3 ? 'Lifetime discipline' : `${len}-day discipline`;
  c.day = Math.min(c.day, len - 1); c.streak = Math.min(c.streak, c.day);
}
/* live ticking */
function updateLive() {
  const set = (id, t) => { const e = document.getElementById(id); if (e && e.textContent !== t) e.textContent = t; };
  set('stepNum', fmt(S.steps)); set('walkKm', walkKm().toFixed(1) + ' km'); set('bikeKm', (S.bikeKm + S.rideKm).toFixed(1) + ' km'); set('floorsN', S.floors + ' floors');
  const sp = Math.round(clamp(S.steps / S.stepGoal * 100, 0, 100)), left = Math.max(0, S.stepGoal - S.steps);
  set('stepPct', sp + '% of goal'); set('stepLeft', left ? fmt(left) + ' steps to go' : 'Goal reached 🎉'); set('countdown', countdown());
  const r = document.getElementById('stepRing'); if (r) r.style.background = `conic-gradient(var(--all) 0 ${sp}%, rgba(255,255,255,.08) 0)`;
  const rb = document.getElementById('rideBtn'); if (rb) rb.innerHTML = ic('cyc', 's18') + rideLabel();
}
function tick() {
  if (S.counting && S.view.name !== 'splash' && S.view.name !== 'login') { S.steps += 1 + Math.floor(Math.random() * 3); }
  if (S.riding) { S.rideSec++; S.rideKm += 0.0045; }
  if (S.steps >= S.stepGoal && !S.reached) { S.reached = true; toast('Step goal reached 🎉'); if (['home', 'detail'].includes(S.view.name)) render(); }
  if (S.view.name === 'home') updateLive();
  const n = new Date(); $('#clock').textContent = `${n.getHours() % 12 || 12}:${String(n.getMinutes()).padStart(2, '0')}`;
}

/* ---------- layout / boot ---------- */
let sc = 1; const scale = () => sc;
function fit() {
  const bare = innerWidth < 520, body = document.body;
  body.classList.toggle('bare', bare);
  const ph = $('#phone'), pw = $('#pw');
  if (bare) { sc = 1; pw.style.width = pw.style.height = ''; ph.style.transform = ''; return; }
  sc = Math.min(1, (innerHeight - 24) / 868, (innerWidth - 24) / 414);
  ph.style.transform = `scale(${sc})`; pw.style.width = 414 * sc + 'px'; pw.style.height = 868 * sc + 'px';
}
function boot() {
  $('#side').innerHTML = `<h1>Lazboring</h1><p>Interactive prototype of the redesigned app. Everything inside the phone is clickable and scrolls.</p>
  <div class="box"><b>Try this</b><ul><li>Tick today's rules, then “Complete day”</li><li>Pause counting or start a bike ride</li><li>Open a challenge, add or remove rules</li><li>Tap bars in Stats, switch Week / Month</li><li>Settings → accent colour and toggles</li></ul></div>
  <div class="box"><b>Demo controls</b>${demoButtons('dbtn')}</div>`;
  applyAccent('Ember'); fit(); addEventListener('resize', fit);
  document.addEventListener('click', e => { const el = e.target.closest('[data-a]'); if (!el || !el.closest('#screen,#side')) return; act(el.dataset.a, el.dataset, el); });
  document.addEventListener('keydown', e => {
    if (e.key === 'Enter' || e.key === ' ') { const el = e.target.closest && e.target.closest('[data-a]'); if (el && !/INPUT|TEXTAREA/.test(e.target.tagName)) { e.preventDefault(); return act(el.dataset.a, el.dataset, el); } }
    if (e.key === 'Enter' && e.target.dataset && e.target.dataset.f) { e.preventDefault(); return act('authSubmit', {}, e.target); }
    if (e.key === 'Enter' && e.target.id === 'inName' && S.sheet) { e.preventDefault(); sheetSave(); }
    if (e.key === 'Enter' && e.target.id === 'newRule') { e.preventDefault(); const b = $('[data-a=addRule]'); b && act('addRule', b.dataset, b); }
    if (e.key === 'Escape' && S.sheet) closeSheet();
  });
  document.addEventListener('input', e => {
    const k = e.target.dataset && e.target.dataset.f; if (!k) return;
    S.auth[k] = e.target.value; if (S.auth.err[k]) { delete S.auth.err[k]; const f = $('#f-' + k); f && f.classList.remove('bad'); }
    if (k === 'pw' && (S.loginMode === 'signup')) { const st = strength(e.target.value); $$('.sbar').forEach((b, i) => b.style.background = i >= st ? '#2a2a2e' : ['', '#e07a8e', '#ffc27a', 'var(--al)', '#52b78e'][st]); $('#stTxt').textContent = ['', 'Weak', 'Fair', 'Good', 'Strong'][st]; }
    if (k === 'email' || k === 'id') { const sg = $('#sug-' + k); if (sg) sg.innerHTML = sugHTML(k); }
  });
  render();
  setTimeout(() => { if (S.view.name === 'splash') { S.view = { name: 'login' }; render('fade'); } }, 1500);
  setInterval(tick, 1000); tick();
  window.__S = () => S; // handy for debugging in the console
}
boot();
