import { TestBed, type ComponentFixture } from '@angular/core/testing';
import { TranslocoTestingModule } from '@jsverse/transloco';
import { ApiError } from '../../core/api/apiError';
import { SessionApi } from '../../core/api/sessionApi';
import { SessionStore } from '../../core/session/sessionStore';
import { SecondFactorForm } from './secondFactorForm';

describe('SecondFactorForm', () => {
  const verified: { code: string; remember: boolean }[] = [];
  let resent = 0;

  async function create(kind: 'totp' | 'totp_mail', accepted: boolean): Promise<ComponentFixture<SecondFactorForm>> {
    verified.length = 0;
    resent = 0;
    const sessionStore: Pick<SessionStore, 'verifySecondFactor'> = {
      verifySecondFactor: (code: string, remember: boolean): Promise<void> => {
        verified.push({ code, remember });
        return accepted
          ? Promise.resolve()
          : Promise.reject(
              new ApiError(422, 'validation', 'Verification failed, please double-check the 6-digit code'),
            );
      },
    };
    const sessionApi: Pick<SessionApi, 'resendSecondFactor' | 'logout'> = {
      resendSecondFactor: (): Promise<void> => {
        resent += 1;
        return Promise.resolve();
      },
      logout: (): Promise<void> => Promise.resolve(),
    };
    TestBed.configureTestingModule({
      imports: [TranslocoTestingModule.forRoot({ langs: { es: {} }, translocoConfig: { defaultLang: 'es' } })],
      providers: [
        { provide: SessionStore, useValue: sessionStore },
        { provide: SessionApi, useValue: sessionApi },
      ],
    });
    const fixture = TestBed.createComponent(SecondFactorForm);
    fixture.componentRef.setInput('kind', kind);
    await fixture.whenStable();
    return fixture;
  }

  function element(fixture: ComponentFixture<SecondFactorForm>): HTMLElement {
    const native: unknown = fixture.nativeElement;
    if (!(native instanceof HTMLElement)) {
      throw new Error('no element');
    }
    return native;
  }

  /** Checks Trust this device, then types the code into the first box, which spreads it and verifies once full. */
  async function type(fixture: ComponentFixture<SecondFactorForm>, code: string, remember: boolean): Promise<void> {
    const root = element(fixture);
    const firstBox = root.querySelector('crisol-code-input input');
    const checkbox = root.querySelector('input[type=checkbox]');
    if (!(firstBox instanceof HTMLInputElement) || !(checkbox instanceof HTMLInputElement)) {
      throw new Error('no inputs');
    }
    checkbox.checked = remember;
    checkbox.dispatchEvent(new Event('change'));
    await fixture.whenStable();
    firstBox.value = code;
    firstBox.dispatchEvent(new Event('input'));
    await fixture.whenStable();
  }

  it('sends the code and whether to trust the browser, then says it is verified', async () => {
    const fixture = await create('totp', true);
    let done = false;
    fixture.componentInstance.verified.subscribe(() => (done = true));
    await type(fixture, ' 123 456 ', true);
    expect(verified).toEqual([{ code: '123456', remember: true }]);
    expect(done).toBe(true);
    expect(element(fixture).textContent).not.toContain('login.secondFactor.resend');
  });

  it('shows why the email could not be sent when the login asked for it', async () => {
    const fixture = await create('totp_mail', true);
    fixture.componentRef.setInput('initialError', 'No outgoing mail server is configured.');
    await fixture.whenStable();
    expect(element(fixture).querySelector('[role=alert]')?.textContent).toContain('No outgoing mail server');
  });

  it('shows why a code is refused and resends the email of totp_mail', async () => {
    const fixture = await create('totp_mail', false);
    await type(fixture, '000000', false);
    expect(element(fixture).querySelector('[role=alert]')?.textContent).toContain('double-check');
    const resend = Array.from(element(fixture).querySelectorAll('button')).find((button) =>
      button.textContent.includes('login.secondFactor.resend'),
    );
    resend?.click();
    await fixture.whenStable();
    expect(resent).toBe(1);
  });
});
