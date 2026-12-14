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

  test('merges duplicate contacts from the Actions menu of the list', async ({ page }) => {
    const stamp = Date.now().toString();
    await session.createContact(`Andina ${stamp}`, { email: `andina${stamp}@example.com` });
    await session.createContact(`ANDINA ${stamp}`, { city: 'Arequipa' });
    await page.goto('/crisol/contacts');
    await page.getByRole('combobox', { name: 'Search' }).fill(stamp);
    await page.keyboard.press('Enter');
    await expect(page.getByRole('row', { name: new RegExp(stamp) })).toHaveCount(2);
    for (const row of await page.getByRole('row', { name: new RegExp(stamp) }).all()) {
      await row.getByRole('checkbox').check();
    }
    await page.getByRole('button', { name: 'Actions' }).click();
    await page.getByRole('menuitem', { name: 'Merge Contacts' }).click();
    const dialog = page.getByRole('dialog', { name: 'Merge Contacts' });
    await expect(dialog.getByRole('radio')).toHaveCount(2);
    await dialog.getByRole('button', { name: 'Merge Contacts' }).click();
    await expect(dialog).toBeHidden();
    await expect(page.getByRole('row', { name: new RegExp(stamp) })).toHaveCount(1);
  });

  test('keeps additional identifiers of a contact', async ({ page }) => {
    const id = await session.createContact(`Identifiers ${Date.now().toString()}`);
    await page.goto(`/crisol/contacts/${id.toString()}`);
    await page.getByRole('tab', { name: 'Sales & Purchase' }).click();
    await page.getByRole('button', { name: 'Add identifier' }).click();
    await page.getByLabel('GLN (Global Location Number)').fill('7750123000014');
    await page.getByRole('button', { name: 'Save (Ctrl+S)' }).click();
    await expect(page.getByText('Changes saved.')).toBeVisible();
    await page.reload();
    await page.getByRole('tab', { name: 'Sales & Purchase' }).click();
    await expect(page.getByLabel('GLN (Global Location Number)')).toHaveValue('7750123000014');
  });

  test('changes the password of another user from the users list', async ({ page }) => {
    const stamp = Date.now().toString();
    await session.create('res.users', { name: `Ana ${stamp}`, login: `ana${stamp}` });
    await page.goto('/crisol/users');
    await page.getByRole('combobox', { name: 'Search' }).fill(stamp);
    await page.keyboard.press('Enter');
    await page
      .getByRole('row', { name: new RegExp(stamp) })
      .getByRole('checkbox')
      .check();
    await page.getByRole('button', { name: 'Actions' }).click();
    await page.getByRole('menuitem', { name: 'Change Password' }).click();
    const dialog = page.getByRole('dialog', { name: 'Change Password' });
    await dialog.getByLabel(`New password of Ana ${stamp}`).fill(`ana-secret-${stamp}`);
    await dialog.getByRole('button', { name: 'Change Password' }).click();
    const identity = page.getByRole('dialog').filter({ has: page.getByRole('button', { name: 'Confirm Password' }) });
    await identity.getByPlaceholder('Enter your password').fill(CrisolSession.password);
    await identity.getByRole('button', { name: 'Confirm Password' }).click();
    await expect(dialog).toBeHidden();
    await expect(identity).toBeHidden();
  });

  test('switches to a branch from the navbar', async ({ page }) => {
    const stamp = Date.now().toString();
    const main = await session.firstId('res.company', []);
    const branch = await session.create('res.company', { name: `Sucursal ${stamp}`, parent_id: main });
    const admin = await session.firstId('res.users', [['login', '=', CrisolSession.login]]);
    if (admin === false || main === false) {
      throw new Error('the e2e database has no administrator or company');
    }
    await session.write('res.users', [admin], { company_ids: [main, branch] });
    await page.goto('/crisol');
    await page.getByRole('button', { name: 'Switch company' }).click();
    const switcher = page.getByRole('dialog', { name: 'Companies and branches' });
    await switcher.getByRole('button', { name: `Sucursal ${stamp}` }).click();
    await expect(page.getByRole('button', { name: 'Switch company' })).toHaveText(`Sucursal ${stamp}`);
    await session.write('res.users', [admin], { company_ids: [main] });
  });

  test('resets the document colors to those of the logo', async ({ page }) => {
    const company = await session.firstId('res.company', []);
    if (company === false) {
      throw new Error('the e2e database has no company');
    }
    await session.write('res.company', [company], {
      logo: 'iVBORw0KGgoAAAANSUhEUgAAABQAAAAKCAIAAAA7N+mxAAAAGklEQVR4nGOQz48hiD6tZMCKGEY1j2ompBkAElLuIchEZ6IAAAAASUVORK5CYII=',
      primary_color: '#000000',
      secondary_color: '#000000',
    });
    await page.goto('/crisol/document-layout');
    const dialog = page.getByRole('dialog', { name: 'Configure your document layout' });
    await dialog.getByRole('button', { name: 'Reset to logo colors' }).click();
    await expect(dialog.getByRole('button', { name: 'Reset to logo colors' })).toBeHidden();
    await dialog.getByRole('button', { name: 'Continue' }).click();
    await expect(dialog).toBeHidden();
    await session.write('res.company', [company], { logo: false, primary_color: false, secondary_color: false });
  });

  test('takes a contact off the email blacklist with a reason', async ({ page }) => {
    const stamp = Date.now().toString();
    const email = `blocked${stamp}@example.com`;
    const id = await session.createContact(`Blacklisted ${stamp}`, { email });
    await session.create('mail.blacklist', { email });
    await page.goto(`/crisol/contacts/${id.toString()}`);
    await page.getByRole('button', { name: 'Blacklisted' }).click();
    const dialog = page.getByRole('dialog', { name: 'Unblacklist Email Address' });
    await dialog.getByLabel('Reason').fill('Asked to hear from us again');
    await dialog.getByRole('button', { name: 'Confirm' }).click();
    await expect(dialog).toBeHidden();
    await page.reload();
    await expect(page.getByRole('button', { name: 'Blacklisted' })).toBeHidden();
  });

  test('sends a scheduled message from the chatter right away', async ({ page }) => {
    const stamp = Date.now().toString();
    const id = await session.createContact(`Scheduled ${stamp}`);
    const later = new Date(Date.now() + 3 * 3600 * 1000).toISOString();
    await session.create('mail.scheduled.message', {
      model: 'res.partner',
      res_id: id,
      body: `<p>Later ${stamp}</p>`,
      is_note: true,
      scheduled_date: later,
    });
    await page.goto(`/crisol/contacts/${id.toString()}`);
    const scheduled = page.getByRole('region', { name: 'Scheduled messages' });
    await expect(scheduled).toContainText(`Later ${stamp}`);
    await scheduled.getByRole('button', { name: 'Send now' }).click();
    await expect(scheduled).toBeHidden();
    await expect(page.getByText(`Later ${stamp}`)).toBeVisible();
  });

  test('shows a message posted elsewhere without reloading the chatter', async ({ page }) => {
    const stamp = Date.now().toString();
    const id = await session.createContact(`Live ${stamp}`);
    await page.goto(`/crisol/contacts/${id.toString()}`);
    await expect(page.getByRole('button', { name: 'Log note' })).toBeVisible();
    await session.post(`/models/res.partner/call/message_post`, {
      ids: [id],
      arguments: { body: `<p>Live note ${stamp}</p>`, subtype_xmlid: 'mail.mt_note' },
    });
    await expect(page.getByText(`Live note ${stamp}`)).toBeVisible({ timeout: 10_000 });
  });

  test('imports contacts from a CSV file in the gear menu of the list', async ({ page }) => {
    const stamp = Date.now().toString();
    await page.goto('/crisol/contacts');
    await page.getByRole('button', { name: 'Actions' }).first().click();
    await page.getByRole('menuitem', { name: 'Import records' }).click();
    const dialog = page.getByRole('dialog', { name: 'Import a file' });
    await dialog.locator('input[type=file]').setInputFiles({
      name: 'contacts.csv',
      mimeType: 'text/csv',
      buffer: Buffer.from(`Name,Email,City\nImported ${stamp},imported${stamp}@example.com,Cusco\n`),
    });
    await expect(dialog.getByText('1 rows to import')).toBeVisible();
    await dialog.getByRole('button', { name: 'Test' }).click();
    await expect(dialog.getByRole('status')).toContainText('Everything is fine');
    await dialog.getByRole('button', { name: 'Import', exact: true }).click();
    await expect(dialog).toBeHidden();
    const id = await session.firstId('res.partner', [['name', '=', `Imported ${stamp}`]]);
    expect(id).not.toBe(false);
    if (id !== false) {
      session.remember('res.partner', id);
    }
  });

  test('splits an analytic distribution between two accounts', async ({ page }) => {
    const stamp = Date.now().toString();
    const plan = await session.create('account.analytic.plan', { name: `Plan ${stamp}` });
    await session.create('account.analytic.account', { name: `North ${stamp}`, plan_id: plan });
    await session.create('account.analytic.account', { name: `South ${stamp}`, plan_id: plan });
    await page.goto('/crisol/analytic-distribution-models');
    await page.getByRole('button', { name: 'New', exact: true }).click();
    const pickAccount = async (position: number, name: string): Promise<void> => {
      await page.getByRole('button', { name: 'Add a line' }).click();
      const account = page.getByRole('combobox', { name: 'Analytic account' }).nth(position);
      await account.fill(name);
      await page.getByRole('option', { name }).click();
    };
    await pickAccount(0, `North ${stamp}`);
    const firstShare = page.getByRole('spinbutton', { name: 'Percentage' }).first();
    await firstShare.fill('60');
    await firstShare.blur();
    await pickAccount(1, `South ${stamp}`);
    await expect(page.getByRole('spinbutton', { name: 'Percentage' }).nth(1)).toHaveValue('40');
    await expect(page.getByText('Total: 100%')).toBeVisible();
    await page.keyboard.press('Control+s');
    await expect(page).toHaveURL(/\/crisol\/analytic-distribution-models\/\d+$/);
    const id = session.shownRecordId();
    session.remember('account.analytic.distribution.model', id);
    await page.goto('/crisol/analytic-distribution-models');
    await page.goto(`/crisol/analytic-distribution-models/${id.toString()}`);
    const accounts = page.getByRole('combobox', { name: 'Analytic account' });
    await expect(accounts.first()).toHaveValue(`North ${stamp}`);
    await expect(accounts.nth(1)).toHaveValue(`South ${stamp}`);
    await expect(page.getByRole('spinbutton', { name: 'Percentage' }).first()).toHaveValue('60');
  });

  test('signs up as a customer and keeps the details in My account', async ({ page, browser }) => {
    const stamp = Date.now().toString();
    const scopeKey = 'auth_signup.invitation_scope';
    const scope = await session.firstId('ir.config_parameter', [['key', '=', scopeKey]]);
    if (scope === false) {
      await session.create('ir.config_parameter', { key: scopeKey, value: 'b2c' });
    } else {
      await session.write('ir.config_parameter', [scope], { value: 'b2c' });
    }
    const origin = new URL(page.url()).origin;
    const visitorContext = await browser.newContext();
    const visitor = await visitorContext.newPage();
    try {
      await visitor.goto(`${origin}/signup`);
      await visitor.locator('#name').fill(`Customer ${stamp}`);
      await visitor.locator('#email').fill(`customer${stamp}@example.com`);
      await visitor.locator('#password').fill('portal-pass-123');
      await visitor.locator('#password').press('Enter');
      await expect(visitor).toHaveURL(/\/my$/);
      await expect(visitor.locator('#portal-name')).toHaveValue(`Customer ${stamp}`);
      await visitor.locator('#portal-city').fill('Arequipa');
      await visitor.locator('#portal-city').press('Enter');
      await expect(visitor.locator('form [role=status]')).toBeVisible();
      await visitor.goto(`${origin}/crisol`);
      await expect(visitor).toHaveURL(/\/my$/);
      await expect(visitor.locator('#portal-city')).toHaveValue('Arequipa');
    } finally {
      await visitorContext.close();
      const user = await session.firstId('res.users', [['login', '=', `customer${stamp}@example.com`]]);
      if (user !== false) {
        await session.write('res.users', [user], { active: false });
      }
    }
  });

  test('reorders rows by dragging their handle', async ({ page }) => {
    const stamp = Date.now().toString();
    await session.create('account.analytic.plan', { name: `First ${stamp}`, sequence: 1 });
    await session.create('account.analytic.plan', { name: `Second ${stamp}`, sequence: 2 });
    await page.goto('/crisol/analytic-plans');
    await expect(page.getByRole('row').filter({ hasText: `Second ${stamp}` })).toBeVisible();
    const first = page.getByRole('row').filter({ hasText: `First ${stamp}` });
    const second = page.getByRole('row').filter({ hasText: `Second ${stamp}` });
    const from = await second.locator('crisol-row-handle').boundingBox();
    const to = await first.locator('crisol-row-handle').boundingBox();
    if (from === null || to === null) {
      throw new Error('the rows show no handle');
    }
    await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
    await page.mouse.down();
    for (let step = 1; step <= 10; step++) {
      await page.mouse.move(from.x + from.width / 2, from.y + ((to.y - from.y) * step) / 10 - 4);
    }
    await page.mouse.up();
    await expect(page.getByRole('row').filter({ hasText: stamp }).first()).toContainText(`Second ${stamp}`);
    await page.waitForLoadState('networkidle');
    await page.reload();
    await expect(page.getByRole('row').filter({ hasText: stamp }).first()).toContainText(`Second ${stamp}`);
  });
});
