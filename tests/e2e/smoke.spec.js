import { expect, test } from '@playwright/test';

test('loads, renders the wheel, and a spin yields a result via the WASM core', async ({ page }) => {
  const errors = [];
  page.on('console', (m) => m.type() === 'error' && errors.push(`console: ${m.text()}`));
  page.on('pageerror', (e) => errors.push(`pageerror: ${e.message}`));
  const wasmResponses = [];
  page.on('response', (r) => r.url().endsWith('.wasm') && wasmResponses.push(r));

  await page.goto('/');
  await expect(page.locator('body')).toHaveAttribute('data-wheel-ready', 'true', {
    timeout: 30_000,
  });

  // The WASM module was fetched from the Rust server with the right MIME type.
  expect(wasmResponses).toHaveLength(1);
  expect(wasmResponses[0].status()).toBe(200);
  expect(wasmResponses[0].headers()['content-type']).toBe('application/wasm');

  // Canvas exists, has size, and is not a flat colour (a flat PNG compresses to a few KB).
  const canvas = page.locator('#c');
  const box = await canvas.boundingBox();
  expect(box.width).toBeGreaterThan(100);
  expect(box.height).toBeGreaterThan(100);
  await page.waitForTimeout(500);
  const shot = await page.screenshot();
  expect(shot.length).toBeGreaterThan(20_000);
  if (process.env.E2E_SCREENSHOT) await page.screenshot({ path: process.env.E2E_SCREENSHOT });
  await expect(page.locator('#webglFallback')).toHaveAttribute('data-visible', 'false');

  // Spin: the winner label must come from the configured segments (Rust-defined config).
  const labels = [
    'Haunted House',
    'Pumpkin Patch',
    "Witch's Brew",
    'Ghost Town',
    'Blood Moon',
    'Candy Corn',
    'Black Cat',
    'Graveyard',
  ];
  await page.locator('#spinButton').click();
  await expect(page.locator('#spinButton')).toBeDisabled();
  await expect(page.locator('#winnerOverlay')).toHaveClass(/show/, { timeout: 60_000 });
  const winner = (await page.locator('#winnerSegmentName').textContent()).trim();
  expect(labels).toContain(winner);

  // Result was recorded in history by the Rust-built payload.
  const history = await page.evaluate(() =>
    JSON.parse(globalThis.localStorage.getItem('wheel.spinHistory.v1')),
  );
  expect(history[0].label).toBe(winner);

  await page.locator('#spinAgainButton').click();
  expect(errors).toEqual([]);
});

test('a shared-result link is decoded by the WASM core and shown', async ({ page }) => {
  const payload = { v: 1, winner: 'Black Cat', segments: ['Black Cat', 'Graveyard'] };
  const token = Buffer.from(JSON.stringify(payload)).toString('base64url');
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  await page.goto(`/#spin=${token}`);
  await expect(page.locator('#winnerOverlay')).toHaveClass(/show/, { timeout: 30_000 });
  await expect(page.locator('#winnerSegmentName')).toHaveText('Black Cat');
  expect(errors).toEqual([]);
});
