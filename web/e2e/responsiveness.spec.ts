import { expect, test } from '@playwright/test';
import { CrisolSession } from './crisolSession';
import { NetworkDelay } from './networkDelay';

/** Round trips one after the other that each screen may take on a distant connection. */
const roundTripBudget = {
  signIn: 3,
  firstVisit: 2,
  revisit: 0,
  afterReload: 1,
  settings: 2,
  record: 1,
} as const;

test.describe('responsiveness', () => {
  let delay: NetworkDelay;

  test.beforeEach(({ page }) => {
    delay = new NetworkDelay(page);
  });

  test('signs in and shows the apps within the budget', async ({ page }) => {
    await page.goto('/login');
    await page.locator('#login').fill(CrisolSession.login);
    await page.locator('#password').fill(CrisolSession.password);
    await delay.install();
    const trips = await delay.roundTrips(async () => {
      await page.locator('button[type=submit]').click();
    }, 'crisol-home-page nav a');
    expect(trips).toBeLessThanOrEqual(roundTripBudget.signIn);
  });

  test('opens an app, opens it again and opens it after a reload within the budget', async ({ page }) => {
    await new CrisolSession(page).signIn();
    await delay.install();
    const openContacts = async () => {
      await page.locator('crisol-home-page nav a', { hasText: 'Contacts' }).click();
    };
    expect(await delay.roundTrips(openContacts, 'crisol-action-page')).toBeLessThanOrEqual(roundTripBudget.firstVisit);

    await page.goBack();
    await expect(page.locator('[data-screen="shown"] crisol-home-page nav a').first()).toBeVisible();
    expect(await delay.roundTrips(openContacts, 'crisol-action-page')).toBeLessThanOrEqual(roundTripBudget.revisit);

    await page.waitForLoadState('networkidle');
    await delay.remove();
    await page.goto('/crisol');
    await expect(page.locator('[data-screen="shown"] crisol-home-page nav a').first()).toBeVisible();
    await delay.install();
    expect(await delay.roundTrips(openContacts, 'crisol-action-page')).toBeLessThanOrEqual(roundTripBudget.afterReload);
  });

  test('opens the settings and a record within the budget, once the background loads are done', async ({ page }) => {
    await new CrisolSession(page).signIn();
    await page.waitForLoadState('networkidle');
    await delay.install();
    const openSettings = async () => {
      await page.locator('crisol-home-page nav a', { hasText: 'Settings' }).click();
    };
    expect(await delay.roundTrips(openSettings, 'crisol-settings-form-view')).toBeLessThanOrEqual(
      roundTripBudget.settings,
    );

    await delay.remove();
    await page.goto('/crisol/contacts');
    await expect(page.locator('[data-screen="shown"][aria-busy="false"] tr[crisol-list-row]').first()).toBeVisible();
    await page.waitForLoadState('networkidle');
    await delay.install();
    const openRecord = async () => {
      await page.locator('[data-screen="shown"] tr[crisol-list-row]').first().click();
    };
    expect(await delay.roundTrips(openRecord, 'crisol-form-view')).toBeLessThanOrEqual(roundTripBudget.record);
  });

  test('shows an app at once, with its skeleton, while the server has not answered', async ({ page }) => {
    await new CrisolSession(page).signIn();
    const release = await delay.hold();
    await page.locator('crisol-home-page nav a', { hasText: 'Contacts' }).click();
    const shown = page.locator('[data-screen="shown"][aria-busy="true"]');
    await expect(shown.locator('crisol-app-toggle')).toContainText('Contacts', { timeout: 300 });
    await expect(shown.locator('crisol-skeleton').first()).toBeVisible({ timeout: 300 });
    release();
    await expect(page.locator('[data-screen="shown"][aria-busy="false"] crisol-action-page')).toBeVisible();
  });
});
