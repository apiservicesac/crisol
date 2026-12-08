import { expect, test } from '@playwright/test';
import { CatalogStates } from './catalogStates';
import { CrisolSession } from './crisolSession';

/**
 * Visual regression of the design catalog: each section drawn on sample data, with its pointer and focus states
 * forced, against the baselines of `designCatalog.spec.ts-snapshots` (update them with `make web-e2e
 * ARGS="--update-snapshots designCatalog"`). The shell section shows the database's menus and stays out.
 */
test.describe('design catalog', () => {
  const sections = ['buttons', 'controls', 'fields', 'forms', 'collections', 'settings', 'overlays', 'skeletons'];

  test.beforeEach(async ({ page }) => {
    await new CrisolSession(page).signIn();
    await page.evaluate(() => {
      localStorage.setItem('crisol.developerMode', 'true');
    });
    await page.goto('/crisol/design-catalog');
    await expect(page.locator('[data-catalog-screen=kanbanGrouped]')).toContainText('S00046');
    // The whole catalog in one viewport, so no section is clipped by its scrolling container.
    const height = await page.locator('[data-catalog-scroll]').evaluate((element) => element.scrollHeight);
    await page.setViewportSize({ width: 1440, height: height + 100 });
    await CatalogStates.force(page);
    await page.mouse.move(0, 0);
  });

  for (const section of sections) {
    test(`draws the ${section} section`, async ({ page }) => {
      await expect(page.locator(`[data-catalog-section=${section}]`)).toHaveScreenshot(`${section}.png`, {
        animations: 'disabled',
        // Activity deadlines and message days read relative to today.
        mask: [page.locator('crisol-chatter-panel')],
        maxDiffPixelRatio: 0.002,
      });
    });
  }
});
