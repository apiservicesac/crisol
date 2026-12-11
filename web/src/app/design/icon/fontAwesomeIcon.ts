import type { IconName } from './iconSet';

export class FontAwesomeIcon {
  private static readonly icons: Readonly<Record<string, IconName>> = {
    'fa-globe': 'globe',
    'fa-truck': 'truck',
    'fa-pencil-square-o': 'receipt',
    'fa-file-text-o': 'fileText',
    'fa-file-text': 'fileText',
    'fa-file': 'file',
    'fa-envelope': 'mail',
    'fa-envelope-o': 'mail',
    'fa-phone': 'phone',
    'fa-calendar': 'calendar',
    'fa-users': 'users',
    'fa-user': 'user',
    'fa-usd': 'dollar',
    'fa-money': 'dollar',
    'fa-credit-card': 'creditCard',
    'fa-shopping-cart': 'cart',
    'fa-star': 'star',
    'fa-list': 'list',
    'fa-building': 'company',
    'fa-paperclip': 'paperclip',
    'fa-cogs': 'gear',
    'fa-cog': 'gear',
    'fa-archive': 'archive',
    'fa-clock-o': 'clock',
  };

  static of(names: readonly string[]): IconName | null {
    return names.map((name) => FontAwesomeIcon.icons[name]).find((icon) => icon !== undefined) ?? null;
  }
}
