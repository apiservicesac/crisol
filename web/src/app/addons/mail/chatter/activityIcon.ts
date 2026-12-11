import type { IconName } from '../../../design/icon/iconSet';

export class ActivityIcon {
  private static readonly iconsByFontAwesome: Readonly<Record<string, IconName>> = {
    'fa-envelope': 'mail',
    'fa-phone': 'phone',
    'fa-users': 'users',
    'fa-check': 'check',
    'fa-upload': 'upload',
    'fa-warning': 'warning',
    'fa-calendar': 'calendar',
  };

  static activityIcon(fontAwesome: string | false): IconName {
    return (fontAwesome && ActivityIcon.iconsByFontAwesome[fontAwesome]) || 'activity';
  }
}
