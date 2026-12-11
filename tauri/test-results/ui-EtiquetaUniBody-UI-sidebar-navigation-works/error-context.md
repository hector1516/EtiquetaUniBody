# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: ui.spec.ts >> EtiquetaUniBody UI >> sidebar navigation works
- Location: tests\ui.spec.ts:16:3

# Error details

```
Test timeout of 30000ms exceeded.
```

```
Error: locator.click: Test timeout of 30000ms exceeded.
Call log:
  - waiting for locator('nav button').nth(1)

```

# Page snapshot

```yaml
- generic [ref=e3]:
  - generic [ref=e4]: "[plugin:vite:esbuild] The service is no longer running"
  - generic [ref=e5]: D:/OpenCodeProyects/ECCSAProyects/Hussmann EtiquetaUnibody/tauri/src/App.tsx
  - generic [ref=e6]: at D:\OpenCodeProyects\ECCSAProyects\Hussmann EtiquetaUnibody\tauri\node_modules\esbuild\lib\main.js:737:38 at sendRequest (D:\OpenCodeProyects\ECCSAProyects\Hussmann EtiquetaUnibody\tauri\node_modules\esbuild\lib\main.js:618:36) at start (D:\OpenCodeProyects\ECCSAProyects\Hussmann EtiquetaUnibody\tauri\node_modules\esbuild\lib\main.js:736:9) at Object.transform2 [as transform] (D:\OpenCodeProyects\ECCSAProyects\Hussmann EtiquetaUnibody\tauri\node_modules\esbuild\lib\main.js:797:5) at D:\OpenCodeProyects\ECCSAProyects\Hussmann EtiquetaUnibody\tauri\node_modules\esbuild\lib\main.js:2040:77 at new Promise (<anonymous>) at Object.transform (D:\OpenCodeProyects\ECCSAProyects\Hussmann EtiquetaUnibody\tauri\node_modules\esbuild\lib\main.js:2040:36) at transform (D:\OpenCodeProyects\ECCSAProyects\Hussmann EtiquetaUnibody\tauri\node_modules\esbuild\lib\main.js:1875:62) at transformWithEsbuild (file:///D:/OpenCodeProyects/ECCSAProyects/Hussmann%20EtiquetaUnibody/tauri/node_modules/vite/dist/node/chunks/dep-BK3b2jBa.js:19232:26) at async TransformPluginContext.transform (file:///D:/OpenCodeProyects/ECCSAProyects/Hussmann%20EtiquetaUnibody/tauri/node_modules/vite/dist/node/chunks/dep-BK3b2jBa.js:19297:24) at async PluginContainer.transform (file:///D:/OpenCodeProyects/ECCSAProyects/Hussmann%20EtiquetaUnibody/tauri/node_modules/vite/dist/node/chunks/dep-BK3b2jBa.js:49099:18) at async loadAndTransform (file:///D:/OpenCodeProyects/ECCSAProyects/Hussmann%20EtiquetaUnibody/tauri/node_modules/vite/dist/node/chunks/dep-BK3b2jBa.js:51978:27) at async viteTransformMiddleware (file:///D:/OpenCodeProyects/ECCSAProyects/Hussmann%20EtiquetaUnibody/tauri/node_modules/vite/dist/node/chunks/dep-BK3b2jBa.js:62106:24
  - generic [ref=e7]:
    - text: Click outside, press Esc key, or fix the code to dismiss.You can also disable this overlay by setting
    - code [ref=e8]: server.hmr.overlay
    - text: to
    - code [ref=e9]: "false"
    - text: in
    - code [ref=e10]: vite.config.ts
    - text: .
```

# Test source

```ts
  1  | import { test, expect } from '@playwright/test';
  2  | 
  3  | test.describe('EtiquetaUniBody UI', () => {
  4  |   test.beforeEach(async ({ page }) => {
  5  |     await page.goto('http://localhost:1420');
  6  |     await page.waitForLoadState('networkidle');
  7  |   });
  8  | 
  9  |   test('dashboard renders without scrollbars', async ({ page }) => {
  10 |     const hasVScroll = await page.evaluate(() => document.documentElement.scrollHeight > document.documentElement.clientHeight);
  11 |     const hasHScroll = await page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth);
  12 |     // Allow internal scroll but no visible scrollbar (hidden via CSS)
  13 |     expect(hasHScroll).toBe(false);
  14 |   });
  15 | 
  16 |   test('sidebar navigation works', async ({ page }) => {
  17 |     await page.waitForTimeout(2000);
  18 |     const btn = page.locator('nav button').nth(1);
> 19 |     await btn.click();
     |               ^ Error: locator.click: Test timeout of 30000ms exceeded.
  20 |     await page.waitForTimeout(500);
  21 |     await page.screenshot({ path: 'screenshots/designer.png' });
  22 |     await page.locator('nav button').nth(2).click();
  23 |     await page.waitForTimeout(500);
  24 |     await page.screenshot({ path: 'screenshots/history.png' });
  25 |     await page.locator('nav button').nth(3).click();
  26 |     await page.waitForTimeout(500);
  27 |     await page.screenshot({ path: 'screenshots/settings.png' });
  28 |     await page.locator('nav button').nth(0).click();
  29 |   });
  30 | 
  31 |   test('theme toggle works', async ({ page }) => {
  32 |     const btn = page.locator('button:has-text("Modo")');
  33 |     if (await btn.count() > 0) {
  34 |       await btn.click();
  35 |       await page.waitForTimeout(300);
  36 |       const isDark = await page.evaluate(() => document.documentElement.classList.contains('dark'));
  37 |       expect(typeof isDark).toBe('boolean');
  38 |     }
  39 |   });
  40 | });
  41 | 
```