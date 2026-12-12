import { afterAll, beforeAll, expect, test } from 'bun:test';
import { chromium } from '@playwright/test';

const origin = process.env.DOCS_TEST_URL || 'http://127.0.0.1:18479';
let browser;
beforeAll(async () => { browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH }); });
afterAll(async () => { await browser?.close(); });

test('article tools, copy outcomes and persistent code language', async () => {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    page.setDefaultTimeout(7500);
    await page.addInitScript(() => {
        Object.defineProperty(navigator, 'clipboard', { value: {
            async writeText(text) {
                if (!window.allowCopy) throw new Error('Denied');
                window.copiedText = text;
            }
        } });
    });
    try {
        await page.goto(origin + '/docs/guides/basic-usage');
        await page.waitForFunction(() => window.__dkSearchHotkey);
        const link = page.locator('#code-groups .dk-permalink');
        expect(await link.getAttribute('href')).toBe('#code-groups');
        await link.click();
        await page.waitForURL('**/basic-usage#code-groups');
        await page.locator('[data-toc-link="code-groups"][aria-current="location"]').waitFor();
        expect(await page.locator('.dk-edit-page').getAttribute('href')).toEndWith('/docs/guides/basic-usage.mdx');
        await page.getByRole('button', { name: 'Python', exact: true }).click();
        await page.locator('.dk-code-group-block button').first().click();
        await page.locator('.dk-code-group-block button[aria-label="Copy failed"]').waitFor();
        await page.locator('.dk-copy-page').click();
        await page.locator('.dk-copy-page[aria-label="Copy failed"]').waitFor();
        await page.reload();
        await page.locator('button[aria-pressed=true]').filter({ hasText: 'Python' }).waitFor();
        await page.evaluate(() => { window.allowCopy = true; });
        await page.locator('.dk-code-group-block button').first().click();
        await page.locator('.dk-code-group-block button[aria-label="Copied"]').waitFor();
        expect(await page.evaluate(() => window.copiedText)).toContain('def greet');
        await page.locator('.dk-copy-page').click();
        await page.locator('.dk-copy-page[aria-label="Copied"]').waitFor();
        expect(await page.evaluate(() => window.copiedText)).toContain('## Code Groups');
        await page.locator('.dk-sidebar a[href="/docs/guides/site"]').click();
        await page.getByRole('button', { name: 'Clicks 0' }).click();
        await page.getByRole('button', { name: 'Clicks 1' }).waitFor();
    } finally {
        await page.close();
    }
}, 45000);

test('mobile navigation contains focus, closes on Escape and restores focus', async () => {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
    page.setDefaultTimeout(7500);
    try {
        for (const path of ['/docs/guides/site', '/blog', '/skills']) {
            await page.goto(origin + path);
            await page.waitForFunction(() => window.__dkSearchHotkey);
            const trigger = page.getByRole('button', { name: 'Open navigation' });
            await trigger.click();
            await page.locator('.dk-drawer:modal button:focus').waitFor();
            await page.keyboard.press('Tab');
            expect(await page.evaluate(() => Boolean(document.activeElement.closest('.dk-drawer')))).toBe(true);
            await page.keyboard.press('Escape');
            await page.locator('.dk-drawer').waitFor({ state: 'hidden' });
            expect(await trigger.evaluate(el => document.activeElement === el)).toBe(true);
        }
    } finally {
        await page.close();
    }
}, 45000);
