// The pages opened in a browser from their files (demos/page.md, b1 to b6). Run by demos/page.sh: node look.cjs <pages> <pictures>
const { chromium } = require('playwright');
const path = require('path');
const [, , from, to] = process.argv;
let fails = 0;
const check = (point, ok, said) => { console.log(`${ok ? 'PASS' : 'FAIL'} ${point}: ${said}`); if (!ok) fails++; };

// The colours in the middle of the house's part of the picture, and how far two pictures differ, counted by the browser itself.
const counted = (page, a, b) => page.evaluate(async ([a, b]) => {
  const px = async (d) => { const i = await createImageBitmap(await (await (async () => { const s = atob(d), u = new Uint8Array(s.length); for (let k = 0; k < s.length; k++) u[k] = s.charCodeAt(k); return new Blob([u], { type: 'image/png' }); })())); const c = new OffscreenCanvas(i.width, i.height), x = c.getContext('2d'); x.drawImage(i, 0, 0); return x.getImageData(0, 0, i.width, i.height).data; };
  const p = await px(a), q = b ? await px(b) : p, seen = new Set(); let differ = 0;
  for (let k = 0; k < p.length; k += 4) { seen.add(p[k] << 16 | p[k + 1] << 8 | p[k + 2]); if (Math.abs(p[k] - q[k]) + Math.abs(p[k + 1] - q[k + 1]) + Math.abs(p[k + 2] - q[k + 2]) > 24) differ++; }
  return { colours: seen.size, differ: differ / (p.length / 4) };
}, [a, b]);

// The least that red stands over blue in a picture: cedar is far over, a bare floor's edge is not.
const leastRed = (page, a) => page.evaluate(async (d) => { const s = atob(d), u = Uint8Array.from(s, (c) => c.charCodeAt(0)), i = await createImageBitmap(new Blob([u], { type: 'image/png' })), x = new OffscreenCanvas(i.width, i.height).getContext('2d'); x.drawImage(i, 0, 0); const p = x.getImageData(0, 0, i.width, i.height).data; let least = 255; for (let k = 0; k < p.length; k += 4) least = Math.min(least, p[k] - p[k + 2]); return least; }, a);

const SIZES = { phone: { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2 }, desk: { viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 } };
const still = (page) => page.waitForFunction(() => document.documentElement.dataset.house === 'still', null, { timeout: 60000 });

async function one(browser, size, who) {
  // Where the drag is tried the house moves as it moves for a person; elsewhere it goes at once, as a device set to less motion has it.
  const context = await browser.newContext({ ...SIZES[size], reducedMotion: who === 'owner' ? 'no-preference' : 'reduce' }), page = await context.newPage(), asked = [], wrong = [];
  page.on('request', (r) => { if (!r.url().startsWith('file:') && !r.url().startsWith('data:') && !r.url().startsWith('blob:')) asked.push(r.url()); });
  page.on('pageerror', (e) => wrong.push(e.message)); page.on('console', (m) => { if (m.type() === 'error') wrong.push(m.text()); });
  await page.goto('file://' + path.resolve(from, `h-${who}.html`)); await still(page);
  await page.screenshot({ path: `${to}/${who}-${size}.png` });
  const clip = size === 'phone' ? { x: 45, y: 180, width: 300, height: 260 } : { x: 380, y: 250, width: 520, height: 400 };
  const shot = async () => { await still(page); return (await page.screenshot({ clip })).toString('base64'); };
  const first = await shot(), n = await counted(page, first);
  check('b1', n.colours > 200 && !asked.length && !wrong.length, `${who}, ${size}: ${n.colours} colours in the middle of the house, ${asked.length} asked for, ${wrong.length} errors ${wrong.slice(0, 2)}`);
  if (who === 'owner' && size === 'desk') {
    // Two strips of the front wall, between its windows, across the height the second floor is at: cedar from top to bottom.
    const strips = []; for (const x of [400, 540]) strips.push(await leastRed(page, (await page.screenshot({ clip: { x, y: 560, width: 4, height: 80 } })).toString('base64')));
    check('b6', strips.every((least) => least > 60), `the siding runs whole past the second floor: the palest of two strips is ${strips.join(' and ')} redder than blue (35 and 42 where the floor's edge showed as a band)`);
  }
  if (who === 'owner') {
    const roof = page.getByRole('switch', { name: 'Roof' });
    if (!(await roof.isVisible())) await page.getByRole('button', { name: 'Show', exact: true }).click();
    await page.waitForTimeout(150); const shown = await shot();   // the house as it stands beside the open list, so that only the roof is counted
    await page.screenshot({ path: `${to}/${who}-${size}-show.png` });
    await roof.click(); await page.waitForTimeout(150);
    const off = await shot(), d = await counted(page, shown, off);
    check('b2', (await roof.getAttribute('aria-checked')) === 'false' && d.differ > 0.03, `${who}, ${size}: Roof reads off, and ${(d.differ * 100).toFixed(1)} % of the picture differs`);
    await page.screenshot({ path: `${to}/${who}-${size}-roof-off.png` });
    await roof.click(); await page.waitForTimeout(150);
    if (size === 'phone') await page.getByRole('button', { name: 'Show', exact: true }).click();
    await still(page);
    const box = { x: clip.x + clip.width / 2, y: clip.y + clip.height / 2 }, before = await shot();
    await page.mouse.move(box.x, box.y); await page.mouse.down(); for (let k = 1; k <= 8; k++) await page.mouse.move(box.x + k * 14, box.y); await page.mouse.up();
    await page.waitForTimeout(150); const turned = await counted(page, before, await shot());
    await page.mouse.dblclick(box.x, box.y); await page.waitForTimeout(150); const back = await counted(page, before, await shot());
    check('b4', turned.differ > 0.05 && back.differ < 0.02, `${who}, ${size}: a drag turns it (${(turned.differ * 100).toFixed(1)} % differs), a double tap brings it back (${(back.differ * 100).toFixed(1)} %)`);
  }
  // The homeowner's page has no row of a thing: the builder's list to verify is not on it (call 469 point 3).
  if (who !== 'supplier' && who !== 'owner') {
    const row = page.locator('[data-row][data-at]:not([data-at=""])').filter({ hasText: who === 'subcontractor' ? 'Piping' : who === 'pm' ? 'heat pump' : 'air handler' }).first();
    await row.evaluate((r) => { for (let d = r.closest('details'); d; d = d.parentElement.closest('details')) d.open = true; });
    await row.scrollIntoViewIfNeeded(); await row.click(); await page.waitForTimeout(150); await still(page);
    const name = await page.locator('#thing b').textContent();
    check('b3', (await page.locator('#thing').isVisible()) && name.length > 2, `${who}, ${size}: a row tapped, the house turns to "${name}"`);
    await page.waitForTimeout(400); await page.screenshot({ path: `${to}/${who}-${size}-thing.png` });
  }
  await page.evaluate(() => document.querySelector('main').scrollIntoView()); await page.waitForTimeout(400);
  await page.screenshot({ path: `${to}/${who}-${size}-list.png` });
  await context.close();
}

(async () => {
  const browser = await chromium.launch();
  // Two at a time: the pictures are drawn here without a graphics card.
  const todo = ['owner', 'architect', 'supplier', 'subcontractor', 'pm'].flatMap((who) => [[who, 'phone'], [who, 'desk']]);
  const next = async () => { for (let t = todo.shift(); t; t = todo.shift()) await one(browser, t[1], t[0]).catch((e) => check('b1', false, `${t[0]}, ${t[1]}: ${e.message.split('\n')[0]}`)); };
  await Promise.all([next(), next()]);
  await browser.close();
  const blind = await chromium.launch({ args: ['--disable-gpu', '--disable-3d-apis'] });
  const page = await blind.newPage(SIZES.phone);
  await page.goto('file://' + path.resolve(from, 'h-supplier.html')).catch(() => {}); await page.waitForTimeout(1800);
  const said = await page.locator('#cannot').isVisible().catch(() => false), rows = await page.locator('[data-row="quote"]').count();
  check('b5', said && rows === 42, `where nothing can be drawn it is said (${said ? await page.locator('#cannot').textContent() : 'not said'}), and ${rows} rows read`);
  await page.screenshot({ path: `${to}/supplier-phone-no-3d.png` }).catch(() => {});
  await blind.close();
  process.exit(fails ? 1 : 0);
})();
