// A party's page opens on that party's work, as it is seen (demos/page.md, q1, q2, q5, q6, q8 to q10). Run by demos/page.sh.
const { chromium } = require('playwright');
const path = require('path');
const [, , from, to] = process.argv;
let fails = 0;
const check = (point, ok, said) => { console.log(`${ok ? 'PASS' : 'FAIL'} ${point}: ${said}`); if (!ok) fails++; };
const desk = { viewport: { width: 1440, height: 900 } }, phone = { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2 }, narrow = { viewport: { width: 1000, height: 700 } };
const still = (page) => page.waitForFunction(() => document.documentElement.dataset.house === 'still', null, { timeout: 90000 }).then(() => page.waitForTimeout(400));
const open = async (browser, size, name, opts = {}) => {
  const context = await browser.newContext({ ...size, reducedMotion: 'reduce', ...opts }), page = await context.newPage(), asked = [], wrong = [];
  page.on('request', (r) => { if (!/^(file|data|blob):/.test(r.url())) asked.push(r.url()); });
  page.on('pageerror', (e) => wrong.push(e.message)); page.on('console', (m) => { if (m.type() === 'error') wrong.push(m.text()); });
  if (opts.offline) await context.setOffline(true);
  await page.goto('file://' + path.resolve(from, `${name}.html`));
  if (opts.javaScriptEnabled !== false) await still(page); else await page.waitForTimeout(1500);
  return { context, page, asked, wrong };
};
const switches = (page) => page.evaluate(() => [...document.querySelectorAll('#show [role=switch]')].map((b) => [b.textContent, b.getAttribute('aria-checked') === 'true']));
// How much of a picture is water blue, hot red or waste green, counted by the browser.
const hues = (page, shot) => page.evaluate(async (d) => { const s = atob(d), u = Uint8Array.from(s, (c) => c.charCodeAt(0)); const i = await createImageBitmap(new Blob([u], { type: 'image/png' })); const c = new OffscreenCanvas(i.width, i.height), x = c.getContext('2d'); x.drawImage(i, 0, 0); const p = x.getImageData(0, 0, i.width, i.height).data; const n = { cold: 0, hot: 0, waste: 0 }; for (let k = 0; k < p.length; k += 4) { const [r, g, b] = [p[k], p[k + 1], p[k + 2]]; if (b > 140 && b - r > 90 && b - g > 40) n.cold++; if (r > 120 && r - g > 80 && r - b > 70) n.hot++; if (g > 70 && g - r > 45 && g - b > 15) n.waste++; } return n; }, shot.toString('base64'));
const covered = (page) => page.evaluate(() => [...document.querySelectorAll('button, #show [role=switch]')].filter((b) => { const r = b.getBoundingClientRect(), x = r.x + r.width / 2, y = r.y + r.height / 2; if (!r.width || x < 0 || y < 0 || x > innerWidth || y > innerHeight) return false; const list = b.closest('#show'); if (list) { const l = list.getBoundingClientRect(); if (y < l.top || y > l.bottom) return false; } const hit = document.elementFromPoint(x, y); return hit !== b && !b.contains(hit); }).map((b) => b.textContent.trim() || b.getAttribute('aria-label')));
const point = async (name, what) => { try { await what(); } catch (e) { check(name, false, e.message.split('\n')[0]); } };

(async () => {
  const browser = await chromium.launch();
  await point('q1', async () => {
    for (const [name, work] of [['h-sub15', true], ['h-owner', false], ['h-architect', false], ['h-subcontractor', false], ['h-sub16', 'wiring']]) {
      const { context, page, asked, wrong } = await open(browser, desk, name);
      const through = await page.locator('#through').getAttribute('aria-pressed'), all = await switches(page), on = Object.fromEntries(all);
      const off = all.filter(([, v]) => !v).map(([n]) => n);
      if (work === 'wiring') check('q1', through === 'true' && on.Electrical && off.includes('Plumbing') && off.includes('HVAC'), `${name}: seen through ${through}, off: ${off}`);
      else if (work) check('q1', through === 'true' && on.Plumbing && on.HVAC && !asked.length && !wrong.length, `${name}: seen through ${through}, off: ${off}; errors ${wrong.slice(0, 2)}`);
      else check('q1', through === 'false' && off.join() === 'Rooms', `${name}: seen through ${through}, off: ${off}`);
      const n = all.map(([x]) => x.toLowerCase()); check('q5', new Set(n).size === n.length, `${name}: switches ${all.map(([x]) => x).join(', ')}`);
      await page.screenshot({ path: `${to}/469p-${name}-desk.png` });
      if (name === 'h-sub15' || name === 'h-owner') {
        const c = await hues(page, await page.screenshot({ clip: { x: 0, y: 130, width: 990, height: 680 } }));
        check('q1', work ? c.cold > 150 && c.hot > 40 && c.waste > 25 : c.cold + c.hot < 100, `${name} as it opens: ${c.cold} dots of cold water blue, ${c.hot} of hot red, ${c.waste} of waste green`);
        if (work) {
          const key = await page.evaluate(() => { const k = document.getElementById('key'); return k && !k.hidden && k.offsetWidth ? [...k.querySelectorAll('span')].filter((s) => !s.hidden).map((s) => [s.textContent, getComputedStyle(s.querySelector('b')).backgroundColor]) : []; });
          // Wiring and Conduit were on it until contract 499P, by the one conduit elbow priced under division 15; nothing electrical is on it now.
          check('q2', ['Cold water', 'Hot water', 'Waste', 'Vent'].every((w) => key.some(([n]) => n === w)) && !key.some(([n]) => n === 'Wiring' || n === 'Conduit') && new Set(key.map(([, c]) => c)).size === key.length, `the key reads ${key.map(([n]) => n)}`);
        }
      }
      await context.close();
    }
  });
  await point('q1', async () => { const { context, page } = await open(browser, phone, 'h-sub15'); await page.screenshot({ path: `${to}/469p-h-sub15-phone.png` }); await context.close(); });
  // Divisions whose work is the shell itself: seen through all the same, with that work picked out.
  await point('q1', async () => {
    const shots = {}, keys = {};
    for (const n of ['h-owner', 'h-sub6', 'h-sub7']) {
      const { context, page } = await open(browser, desk, n);
      shots[n] = await page.screenshot({ clip: { x: 150, y: 260, width: 720, height: 520 } });
      keys[n] = await page.evaluate(() => [...document.querySelectorAll('#key span')].filter((s) => !s.hidden && s.offsetWidth).map((s) => s.textContent));
      await page.screenshot({ path: `${to}/469p-${n}-desk.png` });
      if (n === 'h-sub6') { await page.locator('#through').click(); await still(page); shots.closed = await page.screenshot({ clip: { x: 150, y: 260, width: 720, height: 520 } }); }
      await context.close();
    }
    const { context, page } = await open(browser, desk, 'h-owner');
    const differ = (a, b) => page.evaluate(async ([a, b]) => { const px = async (d) => { const s = atob(d), i = await createImageBitmap(new Blob([Uint8Array.from(s, (c) => c.charCodeAt(0))], { type: 'image/png' })); const c = new OffscreenCanvas(i.width, i.height), x = c.getContext('2d'); x.drawImage(i, 0, 0); return x.getImageData(0, 0, i.width, i.height).data; }; const p = await px(a), q = await px(b); let n = 0; for (let k = 0; k < p.length; k += 4) if (Math.abs(p[k] - q[k]) + Math.abs(p[k + 1] - q[k + 1]) + Math.abs(p[k + 2] - q[k + 2]) > 24) n++; return n / (p.length / 4); }, [a.toString('base64'), b.toString('base64')]);
    for (const n of ['h-sub6', 'h-sub7']) { const d = await differ(shots['h-owner'], shots[n]); check('q1', d > 0.15, `${n} opens seen through: ${(d * 100).toFixed(1)} % of the picture differs from the closed house`); check('q2', !keys[n].length, `${n}: no run is on, and the key reads ${keys[n]}`); }
    const d = await differ(shots['h-sub6'], shots.closed); check('q1', d > 0.15, `h-sub6 with See through pressed off: ${(d * 100).toFixed(1)} % differs`);
    await context.close();
  });
  await point('q6', async () => {
    for (const name of ['h-sub15', 'h-architect']) {
      const { context, page } = await open(browser, narrow, name);
      await page.getByRole('button', { name: 'Show', exact: true }).click(); await still(page);
      let c = await covered(page); check('q6', !c.length, `${name} at 1000 x 700, Show open: covered: ${c}`);
      const row = page.locator('main .row.go').first(); await row.evaluate((r) => { for (let d = r.closest('details'); d; d = d.parentElement.closest('details')) d.open = true; }); await row.click(); await still(page);
      await page.getByRole('button', { name: 'Show', exact: true }).click(); await still(page);
      c = await covered(page); check('q6', !c.length && (await page.locator('#thing').isVisible()), `${name} at 1000 x 700, Show open and a thing picked: covered: ${c}`);
      await page.screenshot({ path: `${to}/469p-${name}-1000.png` });
      await context.close();
    }
  });
  await point('q8', async () => {
    for (const [size, label] of [[phone, 'phone'], [desk, 'desk']]) {
      const { context, page } = await open(browser, size, 'long-owner');
      const got = await page.evaluate(() => { const h = document.querySelector('h1'), r = h.getBoundingClientRect(); const title = document.title; return { wide: document.documentElement.scrollWidth - innerWidth, bottom: r.bottom / innerHeight, whole: document.querySelector('main').textContent.includes(title), letters: title.length }; });
      check('q8', got.letters === 300 && got.wide <= 0 && got.bottom < 0.16 && got.whole, `${label}: ${got.letters} letters, ${got.wide} over the side, the heading ends ${(got.bottom * 100).toFixed(0)} % down, the whole title in the list: ${got.whole}`);
      await page.screenshot({ path: `${to}/469p-long-${label}.png` }); await context.close();
    }
  });
  await point('q9', async () => {
    const { context, page } = await open(browser, phone, 'h-owner', { javaScriptEnabled: false });
    const line = page.locator('#off');
    check('q9', (await line.isVisible()) && (await line.textContent()) === 'To see the house in 3D, turn scripts on.' && !(await page.locator('#cannot').isVisible()), `scripts off: the line shows ${await line.isVisible()}, the old one ${await page.locator('#cannot').isVisible()}`);
    await page.screenshot({ path: `${to}/469p-no-scripts.png` }); await context.close();
  });
  await point('q10', async () => {
    const { context, page, asked, wrong } = await open(browser, phone, 'h-sub15', { offline: true });
    check('q10', !asked.length && !wrong.length && (await page.evaluate(() => document.documentElement.classList.contains('has-house'))), `network off: drawn, ${asked.length} asked for, ${wrong.length} errors`);
    await context.close();
  });
  await browser.close();
  process.exit(fails ? 1 : 0);
})();
