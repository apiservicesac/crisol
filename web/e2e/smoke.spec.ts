import { expect, test } from '@playwright/test';
import { CrisolSession } from './crisolSession';

test.describe('smoke', () => {
  let session: CrisolSession;

  test.beforeEach(async ({ page }) => {
    session = new CrisolSession(page);
    await session.signIn();
  });

  test.afterEach(async () => {
    await session.cleanUp();
  });

  test('opens a contact from the list, edits and saves it', async ({ page }) => {
    const name = `Smoke ${Date.now().toString()}`;
    await session.createContact(name);
    await page.goto('/crisol/contacts');
    await expect(page).toHaveTitle('Contacts - Crisol');
    await page.getByRole('row', { name: new RegExp(name) }).click();
    await expect(page).toHaveURL(/\/crisol\/contacts\/\d+$/);
    await expect(page).toHaveTitle(`${name} - Crisol`);
    await page.locator('#field-email').fill('smoke@crisol.dev');
    await page.getByRole('button', { name: 'Save (Ctrl+S)' }).click();
    await expect(page.getByText('Changes saved.')).toBeVisible();
    await page.reload();
    await expect(page.locator('#field-email')).toHaveValue('smoke@crisol.dev');
  });

  test('creates a contact from the list', async ({ page }) => {
    await page.goto('/crisol/contacts');
    await page.getByRole('button', { name: 'New', exact: true }).click();
    await expect(page).toHaveURL(/\/crisol\/contacts\/new$/);
    await page.locator('#field-name').fill('Smoke Created');
    await page.keyboard.press('Control+s');
    await expect(page).toHaveURL(/\/crisol\/contacts\/\d+$/);
    session.remember('res.partner', session.shownRecordId());
  });

  test('searches, filters and groups the contacts', async ({ page }) => {
    const stamp = Date.now().toString();
    await session.createContact(`Searched Person ${stamp}`);
    await session.createContact(`Searched Company ${stamp}`, { is_company: true });
    await page.goto('/crisol/contacts');
    await page.getByRole('combobox', { name: 'Search' }).fill(stamp);
    await page.keyboard.press('Enter');
    await expect(page.getByRole('row', { name: /Searched/ })).toHaveCount(2);
    await page.getByRole('combobox', { name: 'Search' }).click();
    await page.getByRole('region', { name: 'Filters' }).getByRole('button', { name: 'Companies' }).click();
    await expect(page.getByRole('row', { name: /Searched/ })).toHaveCount(1);
    await page.getByRole('region', { name: 'Group by' }).getByRole('button', { name: 'Country' }).click();
    await expect(page.getByRole('row', { name: /\(1\)/ })).toHaveCount(1);
  });

  test('opens a wizard in a dialog and closes it', async ({ page }) => {
    await page.goto('/crisol/settings');
    await page.getByRole('button', { name: 'Configure Document Layout' }).click();
    const dialog = page.getByRole('dialog', { name: 'Configure your document layout' });
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole('radiogroup', { name: 'Layout' })).toBeVisible();
    await dialog.getByRole('button', { name: 'Discard' }).click();
    await expect(dialog).toBeHidden();
  });

  test('saves a setting', async ({ page }) => {
    await page.goto('/crisol/settings');
    await page.locator('#field-sms_provider').click();
    await page.getByRole('option', { name: 'HTTP gateway' }).click();
    const url = `https://sms.example.com/${Date.now().toString()}`;
    await page.locator('#field-sms_http_url').fill(url);
    await page.getByRole('button', { name: 'Save', exact: true }).click();
    await expect(page.getByText('Changes saved.')).toBeVisible();
    await page.reload();
    await expect(page.locator('#field-sms_http_url')).toHaveValue(url);
  });

  test('prints a contact as HTML', async ({ page, context }) => {
    await session.createLetterheadReport();
    const id = await session.createContact('Printed Contact');
    await page.goto(`/crisol/contacts/${id.toString()}`);
    await page.getByRole('button', { name: 'Actions' }).click();
    const printed = context.waitForEvent('page');
    await page.getByRole('menuitem', { name: 'Letterhead' }).first().click();
    const report = await printed;
    await expect(report.locator('body')).toContainText('My Company');
  });

  test('runs a server action from the Actions menu of the list', async ({ page }) => {
    const stamp = Date.now().toString();
    await session.createCityAction(`Move to Cusco ${stamp}`, 'Cusco');
    const id = await session.createContact(`Server Action ${stamp}`);
    await page.goto('/crisol/contacts');
    await page.getByRole('combobox', { name: 'Search' }).fill(stamp);
    await page.keyboard.press('Enter');
    await page
      .getByRole('row', { name: new RegExp(stamp) })
      .getByRole('checkbox')
      .check();
    await page.getByRole('button', { name: 'Actions' }).click();
    const ran = page.waitForResponse((response) => response.url().endsWith('/call/run'));
    await page.getByRole('menuitem', { name: `Move to Cusco ${stamp}` }).click();
    expect((await ran).ok()).toBe(true);
    await page.goto(`/crisol/contacts/${id.toString()}`);
    await expect(page.locator('#field-city')).toHaveValue('Cusco');
  });

  test('pivots and charts the activities, and opens the records behind a cell', async ({ page }) => {
    const stamp = Date.now().toString();
    const id = await session.createContact(`Pivot ${stamp}`);
    await session.create('mail.activity', { res_model: 'res.partner', res_id: id, summary: `Pivot ${stamp}` });
    await page.goto('/crisol/activity-overview');
    await page.getByRole('button', { name: 'Pivot' }).click();
    const table = page.getByRole('table');
    await expect(table.getByRole('button', { name: 'Total' }).first()).toBeVisible();
    await page.getByRole('button', { name: 'Flip axes' }).click();
    await page.getByRole('button', { name: 'Graph' }).click();
    await expect(page.getByRole('img')).toBeVisible();
    await page.locator('svg[role=img] rect').first().click();
    await expect(page.getByRole('row', { name: new RegExp(`Pivot ${stamp}`) })).toBeVisible();
  });

  test('composes an email from the chatter', async ({ page }) => {
    const stamp = Date.now().toString();
    const id = await session.createContact(`Composer ${stamp}`, { email: 'composer@example.com' });
    await page.goto(`/crisol/contacts/${id.toString()}`);
    await page.getByRole('button', { name: 'Send message' }).click();
    await page.getByRole('button', { name: 'Compose email' }).click();
    const dialog = page.getByRole('dialog', { name: 'Compose email' });
    await dialog.getByLabel('Subject').fill(`Proposal ${stamp}`);
    await dialog.getByLabel('Message').fill(`Hello from the composer ${stamp}`);
    await dialog.getByRole('button', { name: 'Send', exact: true }).click();
    await expect(dialog).toBeHidden();
    await expect(page.getByText(`Hello from the composer ${stamp}`)).toBeVisible();
  });

  test('shows activities on the calendar and in the activity view of contacts', async ({ page }) => {
    const stamp = Date.now().toString();
    const id = await session.createContact(`Calendar ${stamp}`);
    const today = new Date().toISOString().slice(0, 10);
    await session.create('mail.activity', {
      res_model: 'res.partner',
      res_id: id,
      summary: `Call ${stamp}`,
      date_deadline: today,
      activity_type_id: await session.firstId('mail.activity.type', []),
    });
    await page.goto('/crisol/activity-overview');
    await page.getByRole('button', { name: 'Calendar' }).click();
    await expect(page.getByRole('button', { name: `Call ${stamp}` })).toBeVisible();
    await page.getByRole('radio', { name: 'Week' }).click();
    await expect(page.getByRole('button', { name: `Call ${stamp}` })).toBeVisible();
    await page.goto('/crisol/contacts');
    await page.getByRole('button', { name: 'Activity' }).click();
    const row = page.getByRole('row', { name: new RegExp(`Calendar ${stamp}`) });
    await expect(row.getByRole('button', { name: 'Today' })).toBeVisible();
  });

  test('shows the mail addon: the chatter of a contact and the inbox', async ({ page }) => {
    const id = await session.createContact('Chatter Contact');
    await page.goto(`/crisol/contacts/${id.toString()}`);
    await expect(page.getByRole('button', { name: 'Log note' })).toBeVisible();
    await page.getByRole('button', { name: /^Inbox/ }).click();
    await page.getByRole('link', { name: 'Open Inbox' }).click();
    await expect(page).toHaveURL(/\/crisol\/inbox$/);
  });
});
