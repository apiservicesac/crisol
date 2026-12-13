import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { TranslocoService } from '@jsverse/transloco';
import { QueryClient, provideTanStackQuery } from '@tanstack/angular-query';
import type { MenuItem, WindowAction } from '../api/types/menuItem';
import { MenuStore } from './menuStore';

function action(id: number, path: string, model: string): WindowAction {
  return {
    id,
    xml_id: false,
    path,
    name: path,
    model,
    view_modes: ['list', 'form'],
    domain: [],
    context: {},
    target: 'current',
    binding_model: false,
    help: false,
  };
}

function menu(id: number, name: string, children: MenuItem[], opens: WindowAction | null = null): MenuItem {
  return { id, name, sequence: id, action: opens, children };
}

describe('MenuStore', () => {
  beforeEach(() => {
    vi.stubGlobal('fetch', () => Promise.resolve(new Response('{"actions":[],"menus":[]}', { status: 200 })));
    TestBed.configureTestingModule({
      providers: [
        provideRouter([]),
        provideTanStackQuery(() => new QueryClient()),
        { provide: TranslocoService, useValue: { translate: (key: string) => key } },
      ],
    });
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('shows the menus the server sends in their order, technical ones included, without adding any', () => {
    const settings = menu(1, 'Settings', [
      menu(8, 'General Settings', [], action(13, 'settings', 'res.config.settings')),
      menu(2, 'Users & Companies', [menu(3, 'Users', [], action(10, 'users', 'res.users'))]),
      menu(4, 'Technical', [
        menu(5, 'Database Structure', [menu(6, 'Attachments', [], action(11, 'attachments', 'ir.attachment'))]),
        menu(7, 'Sequences', [], action(12, 'sequences', 'ir.sequence')),
      ]),
    ]);
    const entries = TestBed.inject(MenuStore).navigation(settings);
    expect(entries.map((entry) => entry.label)).toEqual(['General Settings', 'Users & Companies', 'Technical']);
    const technical = entries[2];
    expect(technical?.kind === 'dropdown' ? technical.sections : []).toEqual([
      { heading: 'Database Structure', links: [{ label: 'Attachments', url: '/crisol/attachments' }] },
      { heading: null, links: [{ label: 'Sequences', url: '/crisol/sequences' }] },
    ]);
  });
});
