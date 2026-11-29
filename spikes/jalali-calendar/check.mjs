// Render + interaction check for the exported Jalali calendar spike.
// Runs without a long-lived server: a throwaway http server is opened and
// closed inside this script, and Chromium is driven by playwright-core.
import { createServer } from 'node:http';
import { readFile, stat } from 'node:fs/promises';
import { existsSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { chromium } from 'playwright-core';

const ROOT = path.join(process.cwd(), 'out');
const PERSIAN_DIGITS = '۰۱۲۳۴۵۶۷۸۹';

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.txt': 'text/plain; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.woff2': 'font/woff2',
  '.png': 'image/png',
  '.ico': 'image/x-icon',
};

function findChromium() {
  const base = path.join(process.env.HOME ?? '', '.cache/ms-playwright');
  const dirs = readdirSync(base)
    .filter((name) => name.startsWith('chromium-'))
    .sort()
    .reverse();
  for (const dir of dirs) {
    for (const sub of readdirSync(path.join(base, dir))) {
      const exe = path.join(base, dir, sub, 'chrome');
      if (existsSync(exe)) return exe;
    }
  }
  throw new Error('no chromium binary found under ~/.cache/ms-playwright');
}

async function resolveTarget(urlPath) {
  const clean = decodeURIComponent(urlPath.split('?')[0] ?? '/');
  let filePath = path.join(ROOT, clean);
  if (!filePath.startsWith(ROOT)) return null;
  try {
    const info = await stat(filePath);
    if (info.isDirectory()) filePath = path.join(filePath, 'index.html');
  } catch {
    filePath = path.join(ROOT, 'index.html');
  }
  return filePath;
}

const server = createServer(async (req, res) => {
  const filePath = await resolveTarget(req.url ?? '/');
  if (!filePath) {
    res.writeHead(403).end('forbidden');
    return;
  }
  try {
    const body = await readFile(filePath);
    const ext = path.extname(filePath);
    res.writeHead(200, { 'content-type': MIME[ext] ?? 'application/octet-stream' });
    res.end(body);
  } catch {
    res.writeHead(404).end('not found');
  }
});

function toLatin(text) {
  return [...text]
    .map((ch) => {
      const index = PERSIAN_DIGITS.indexOf(ch);
      return index === -1 ? ch : String(index);
    })
    .join('');
}

function hasPersianDigits(text) {
  return /[۰-۹]/.test(text);
}

async function visibleDayNumbers(page) {
  const texts = await page.$$eval(
    '.rdp-day:not([data-outside]) .rdp-day_button',
    (els) => els.map((el) => el.textContent ?? ''),
  );
  return texts.map((text) => Number(toLatin(text.trim()))).filter((n) => !Number.isNaN(n));
}

async function focusedDay(page) {
  return page.evaluate(() => {
    const el = document.activeElement;
    if (!(el instanceof HTMLElement)) return null;
    const cell = el.closest('[data-day]');
    return {
      text: (el.textContent ?? '').trim(),
      dataDay: cell instanceof HTMLElement ? (cell.dataset.day ?? null) : null,
      role: el.getAttribute('role'),
    };
  });
}

async function waitCaptionChanged(page, previous) {
  await page.waitForFunction(
    (prev) => {
      const el = document.querySelector('.rdp-caption_label');
      return el !== null && (el.textContent ?? '').trim() !== prev;
    },
    previous,
    { timeout: 5000 },
  );
}

async function main() {
  const results = [];
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const address = server.address();
  if (address === null || typeof address === 'string') throw new Error('no server port');
  const url = `http://127.0.0.1:${address.port}/index.html`;

  const browser = await chromium.launch({
    executablePath: findChromium(),
    args: ['--no-sandbox', '--disable-dev-shm-usage'],
  });

  try {
    const page = await browser.newPage({ locale: 'fa-IR', viewport: { width: 900, height: 800 } });
    const consoleErrors = [];
    page.on('console', (msg) => {
      if (msg.type() === 'error') consoleErrors.push(msg.text());
    });
    await page.goto(url, { waitUntil: 'load' });
    await page.waitForSelector('.rdp-root [data-day]', { timeout: 15000 });

    const caption = (await page.locator('.rdp-caption_label').first().innerText()).trim();
    const headers = (await page.locator('th.rdp-weekday').allInnerTexts()).map((t) => t.trim());
    const firstHeaders = headers.slice(0, 7);
    const selectedText = (await page.locator('#selected-date').innerText()).trim();
    const bodyText = await page.locator('body').innerText();
    const columns = await page.$$eval('.rdp-month_grid tr', (rows) =>
      Math.max(...rows.map((row) => row.children.length)),
    );
    const rowCount = await page.locator('.rdp-month_grid tbody tr').count();

    results.push(['caption', caption]);
    results.push(['headers', firstHeaders.join(' | ')]);
    results.push(['header count', String(headers.length)]);
    results.push(['selected line', selectedText]);
    results.push(['persian digits in body', String(hasPersianDigits(bodyText))]);
    const latinDigitSample = toLatin(selectedText).match(/\d+/g)?.join(',') ?? 'none';
    results.push(['selected line digits (latin)', latinDigitSample]);
    results.push(['grid max columns', String(columns)]);
    results.push(['grid rows', String(rowCount)]);

    await page.screenshot({ path: 'shot.png', fullPage: true });
    results.push(['shot', path.join(process.cwd(), 'shot.png')]);

    // --- navigate to Esfand 1403 (11 Jalali months after Farvardin 1403) ---
    let current = caption;
    for (let i = 0; i < 11; i += 1) {
      await page.locator('button.rdp-button_next').click();
      await waitCaptionChanged(page, current);
      current = (await page.locator('.rdp-caption_label').first().innerText()).trim();
    }
    const esfandCaption = current;
    const esfandDays = await visibleDayNumbers(page);
    const maxDay = esfandDays.length > 0 ? Math.max(...esfandDays) : null;
    results.push(['esfand caption', esfandCaption]);
    results.push(['esfand max day', String(maxDay)]);
    results.push(['esfand day count', String(esfandDays.length)]);

    // --- RTL arrow keys ---
    const startButton = page.locator('.rdp-day:not([data-outside]) .rdp-day_button').nth(14);
    const startText = (await startButton.innerText()).trim();
    await startButton.click();
    await page.waitForTimeout(150);
    const beforeFocus = await focusedDay(page);

    await page.keyboard.press('ArrowRight');
    await page.waitForTimeout(200);
    const afterRight = await focusedDay(page);

    await page.keyboard.press('ArrowLeft');
    await page.waitForTimeout(200);
    const afterLeft = await focusedDay(page);

    results.push(['day clicked', startText]);
    results.push(['focus before arrows', JSON.stringify(beforeFocus)]);
    results.push(['after ArrowRight', JSON.stringify(afterRight)]);
    results.push(['after ArrowLeft', JSON.stringify(afterLeft)]);
    results.push(['console errors', consoleErrors.length === 0 ? 'none' : consoleErrors.join(' ~ ')]);

    for (const [label, value] of results) console.log(`${label}: ${value}`);
  } finally {
    await browser.close();
    await new Promise((resolve) => server.close(resolve));
  }
}

main().catch((error) => {
  console.error('CHECK FAILED:', error instanceof Error ? error.message : String(error));
  process.exit(1);
});
