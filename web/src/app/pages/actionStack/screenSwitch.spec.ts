import { TestBed } from '@angular/core/testing';
import { ScreenSwitch } from './screenSwitch';
import type { StackScreen } from './stackScreen';

describe('ScreenSwitch', () => {
  const list: StackScreen = { key: 'contacts', kind: 'collection', trail: [] };
  const record: StackScreen = { key: 'contacts/5', kind: 'form', trail: [] };
  const next: StackScreen = { key: 'contacts/6', kind: 'form', trail: [] };

  afterEach(() => {
    vi.useRealTimers();
  });

  function showing(screen: StackScreen): ScreenSwitch {
    TestBed.configureTestingModule({ providers: [ScreenSwitch] });
    const screens = TestBed.inject(ScreenSwitch);
    screens.request(screen);
    screens.ready(screen.key);
    return screens;
  }

  it('keeps the shown screen of the same app until the next one is ready, then shows only the next one', () => {
    const screens = showing(list);
    screens.request(record);
    expect(screens.shown()).toBe(list);
    expect(screens.screens()).toEqual([list, record]);
    screens.ready(record.key);
    expect(screens.shown()).toBe(record);
    expect(screens.screens()).toEqual([record]);
  });

  it('forgets a screen the URL no longer asks for', () => {
    const screens = showing(list);
    screens.request(record);
    screens.request(next);
    screens.ready(record.key);
    expect(screens.shown()).toBe(list);
    expect(screens.screens()).toEqual([list, next]);
    screens.request(list);
    expect(screens.screens()).toEqual([list]);
  });

  it('shows the apps and the not found page at once', () => {
    const screens = showing(list);
    const home: StackScreen = { key: '', kind: 'home', trail: [] };
    screens.request(home);
    expect(screens.screens()).toEqual([home]);
  });

  it('shows a screen of another app at once, still loading', () => {
    const screens = showing(list);
    screens.request(record, 0);
    expect(screens.screens()).toEqual([record]);
    expect(screens.isReady(record.key)).toBe(false);
    screens.ready(record.key);
    expect(screens.isReady(record.key)).toBe(true);
  });

  it('shows the next screen of the same app, still loading, once it is late', () => {
    vi.useFakeTimers();
    const screens = showing(list);
    screens.request(record);
    vi.advanceTimersByTime(ScreenSwitch.patienceMilliseconds - 1);
    expect(screens.shown()).toBe(list);
    vi.advanceTimersByTime(1);
    expect(screens.screens()).toEqual([record]);
    expect(screens.isReady(record.key)).toBe(false);
  });
});
