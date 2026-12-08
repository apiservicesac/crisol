import type { IconName } from '../../../design/icon/iconSet';

/** The Lucide icon of an activity type's Font Awesome icon (`fa-phone`), Odoo's activity data. */
const iconsByFontAwesome: Readonly<Record<string, IconName>> = {
  'fa-envelope': 'mail',
  'fa-phone': 'phone',
  'fa-users': 'users',
  'fa-check': 'check',
  'fa-upload': 'upload',
  'fa-warning': 'warning',
  'fa-calendar': 'calendar',
};

export function activityIcon(fontAwesome: string | false): IconName {
  return (fontAwesome && iconsByFontAwesome[fontAwesome]) || 'activity';
}
