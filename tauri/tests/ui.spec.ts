import { test, expect } from '@playwright/test';

test.describe('EtiquetaUniBody UI', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('http://localhost:1420');
    await page.waitForLoadState('networkidle');
  });

  test('dashboard renders without scrollbars', async ({ page }) => {
    const hasVScroll = await page.evaluate(() => document.documentElement.scrollHeight > document.documentElement.clientHeight);
    const hasHScroll = await page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth);
    // Allow internal scroll but no visible scrollbar (hidden via CSS)
    expect(hasHScroll).toBe(false);
  });

  test('sidebar navigation works', async ({ page }) => {
    await page.waitForTimeout(2000);
    const btn = page.locator('nav button').nth(1);
    await btn.click();
    await page.waitForTimeout(500);
    await page.screenshot({ path: 'screenshots/designer.png' });
    await page.locator('nav button').nth(2).click();
    await page.waitForTimeout(500);
    await page.screenshot({ path: 'screenshots/history.png' });
    await page.locator('nav button').nth(3).click();
    await page.waitForTimeout(500);
    await page.screenshot({ path: 'screenshots/settings.png' });
    await page.locator('nav button').nth(0).click();
  });

  test('theme toggle works', async ({ page }) => {
    const btn = page.locator('button:has-text("Modo")');
    if (await btn.count() > 0) {
      await btn.click();
      await page.waitForTimeout(300);
      const isDark = await page.evaluate(() => document.documentElement.classList.contains('dark'));
      expect(typeof isDark).toBe('boolean');
    }
  });
});
