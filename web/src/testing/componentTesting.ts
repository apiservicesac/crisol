import type { EnvironmentProviders, Provider, Type } from '@angular/core';
import { TestBed, type ComponentFixture } from '@angular/core/testing';
import { provideRouter, type Routes } from '@angular/router';
import { TranslocoTestingModule } from '@jsverse/transloco';
import { QueryClient, provideTanStackQuery } from '@tanstack/angular-query';
import { AddonPreloader } from '../app/core/registry/addonPreloader';
import { provideViews } from '../app/views/provideViews';

/** The test bed of a component or service that talks to the (fake) server, and what a component renders. */
export class ComponentTesting<Component> {
  constructor(readonly fixture: ComponentFixture<Component>) {}

  get component(): Component {
    return this.fixture.componentInstance;
  }

  static create<Component>(type: Type<Component>, inputs: Record<string, unknown> = {}): ComponentTesting<Component> {
    const fixture = TestBed.createComponent(type);
    for (const [name, value] of Object.entries(inputs)) {
      fixture.componentRef.setInput(name, value);
    }
    return new ComponentTesting(fixture);
  }

  /** Translations answer their keys, the router has `routes`, queries do not retry and no code preloads behind the test. */
  static configure(providers: (Provider | EnvironmentProviders)[] = [], routes: Routes = []): void {
    ComponentTesting.useDesktop();
    TestBed.configureTestingModule({
      imports: [TranslocoTestingModule.forRoot({ langs: { es: {} }, translocoConfig: { defaultLang: 'es' } })],
      providers: [
        provideRouter(routes),
        provideTanStackQuery(() => new QueryClient({ defaultOptions: { queries: { retry: false } } })),
        provideViews(),
        { provide: AddonPreloader, useValue: { preloadWhenIdle: () => undefined } },
        ...providers,
      ],
    });
  }

  /** jsdom has no media queries: every screen is a desktop one. */
  private static useDesktop(): void {
    vi.stubGlobal('matchMedia', (query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => undefined,
      removeEventListener: () => undefined,
    }));
  }

  /** Waits for the fake server's answers and the renders they cause. */
  async settle(): Promise<void> {
    for (let round = 0; round < 6; round++) {
      await this.fixture.whenStable();
      await new Promise((resolve) => setTimeout(resolve));
    }
    await this.fixture.whenStable();
  }

  text(): string {
    const element: unknown = this.fixture.nativeElement;
    return element instanceof HTMLElement ? element.textContent.replace(/\s+/g, ' ') : '';
  }

  query(selector: string): HTMLElement | null {
    const element: unknown = this.fixture.nativeElement;
    const found = element instanceof HTMLElement ? element.querySelector(selector) : null;
    return found instanceof HTMLElement ? found : null;
  }

  queryAll(selector: string): HTMLElement[] {
    const element: unknown = this.fixture.nativeElement;
    return element instanceof HTMLElement
      ? [...element.querySelectorAll(selector)].filter((found) => found instanceof HTMLElement)
      : [];
  }

  /** The first button whose text contains `label`. */
  button(label: string): HTMLButtonElement | null {
    const found = this.queryAll('button').find(
      (button) => button.textContent.includes(label) || (button.getAttribute('aria-label') ?? '').endsWith(label),
    );
    return found instanceof HTMLButtonElement ? found : null;
  }

  /** Types into an input as the user does. */
  async type(input: HTMLElement | null, value: string): Promise<void> {
    if (!(input instanceof HTMLInputElement || input instanceof HTMLTextAreaElement)) {
      throw new Error('not a text input');
    }
    input.value = value;
    input.dispatchEvent(new Event('input'));
    input.dispatchEvent(new Event('change'));
    await this.settle();
  }

  async click(element: HTMLElement | null): Promise<void> {
    if (!element) {
      throw new Error('nothing to click');
    }
    element.click();
    await this.settle();
  }
}
