import { ScreenSwitch } from './screenSwitch';
import type { StackScreen } from './stackScreen';

describe('ScreenSwitch', () => {
  const list: StackScreen = { key: 'contacts', kind: 'collection', trail: [] };
  const record: StackScreen = { key: 'contacts/5', kind: 'form', trail: [] };
  const next: StackScreen = { key: 'contacts/6', kind: 'form', trail: [] };

  function showing(screen: StackScreen): ScreenSwitch {
    const screens = new ScreenSwitch();
    screens.request(screen);
    screens.ready(screen.key);
    return screens;
  }

  it('keeps the shown screen until the next one is ready, then shows only the next one', () => {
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
});
