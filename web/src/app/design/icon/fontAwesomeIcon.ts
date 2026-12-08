import type { IconName } from './iconSet';

/** The Font Awesome icons Odoo's archs name (`icon="fa-truck"`, `class="fa fa-globe"`) and the Lucide icon drawn. */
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

  /** The Lucide icon of the first Font Awesome name among `names` that has one; null when none has. */
  static of(names: readonly string[]): IconName | null {
    return names.map((name) => FontAwesomeIcon.icons[name]).find((icon) => icon !== undefined) ?? null;
  }
}
